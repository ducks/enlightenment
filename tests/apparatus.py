"""Black-box tests. Separate SQLite files, simulated commands only."""

from contextlib import contextmanager
import csv
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.request
import urllib.error

BINARY = "target/debug/enlightenment"
HOST = "127.0.0.1:33219"
SDK = "autonomous-sdk-simulator"
NATIVE = "autonomous-native-simulator"
PHYSICAL = "autonomous-physical"


def call(*args, lines="", check=True, **changes):
    return subprocess.run(
        [BINARY, *args],
        input=lines,
        env=env | changes,
        text=True,
        timeout=40,
        check=check,
        capture_output=True,
    )


@contextmanager
def server(**changes):
    proc = subprocess.Popen([BINARY], env=env | changes, stdout=subprocess.PIPE)
    try:
        assert b"Enlightenment" in proc.stdout.readline()
        yield
    finally:
        proc.terminate()
        proc.wait(timeout=4)


def api(path="", status=200, cookie="", prefix="", **body):
    req = urllib.request.Request(
        "http://" + HOST + prefix + "/api" + path,
        json.dumps(body).encode() if body else None,
        {"Content-Type": "application/json", "Cookie": cookie},
    )
    try:
        with urllib.request.urlopen(req, timeout=10) as res:
            assert res.status == status
            return json.load(res)
    except urllib.error.HTTPError as e:
        assert status == e.code, (path, e.code, status)


def wait(path, predicate):
    for _ in range(400):
        g = api(path)
        if predicate(g):
            return g
        time.sleep(0.03)
    raise AssertionError(g["phase"])


def turn(path, text, n):
    api(path, text=text, turn=n)
    return wait(path, lambda g: g["phase"] != "Thinking")


def boundary():
    fixture = Path(temp) / "test.json"
    script = {
        "capabilities": {
            "actions": ["adjust_emitted_light", "nod", "presence"],
            "confirms_light": True,
        },
        "steps": [],
    }

    def add(action, status, reading=None, delay=0):
        script["steps"].append(
            dict(
                action=action,
                delay_ms=delay,
                report=dict(status=status, reading=reading),
            )
        )

    for status in ("failed", "partial", "accepted", "unknown", "rejected"):
        add("adjust_emitted_light", status)
    add("nod", "completed", "motion", 600)
    add("presence", "completed", "present", 600)
    add("presence", "completed", "absent", 600)
    add("adjust_emitted_light", "completed", "output_active")
    add("presence", "disconnected")
    fixture.write_text(json.dumps(script))
    with server(
        EMBODIMENT="mock", MOCK_FIXTURE=str(fixture), OBSERVATION_TIMEOUT_MS="250"
    ):
        api(status=403, authority=PHYSICAL)
        path = "/" + str(api(authority="mock"))
        for n, step in enumerate(script["steps"][:5], 1):
            g = turn(path, "Can you produce light?", n)
            assert g["outcomes"][-1]["report"]["status"] == step["report"]["status"]
            assert g["body"]["level"] == 0 and g["beliefs"]["light"] == 5
            assert not any(e["fact"] in ("light", "surface_lit") for e in g["evidence"])
            if n == 1:
                assert {"Proposal", "Validated", "ActionStarted", "Outcome"} <= {
                    e["role"] for e in g["events"]
                }
                assert "failed" in g["events"][-1]["text"] and g["phase"] == "Active"
                api(path, status=409, text="Can you produce light?", turn=n)
        for n, text in [(6, "nod"), (7, "presence")]:
            api(path, text=text, turn=n)
            wait(path, lambda g: g["pending"])
            api(path, status=409, text=text, turn=n)
            api(path, control="pause")
            api(path, control="resume")
            time.sleep(0.65)
            assert api(path)["outcomes"][-1]["report"]["status"] == "cancelled"
        assert (
            turn(path, "presence", 8)["outcomes"][-1]["report"]["status"] == "timed_out"
        )
        g = turn(path, "light", 9)
        assert g["beliefs"]["light"] > 5 and not any(
            e["fact"] == "surface_lit" for e in g["evidence"]
        )
        assert g["body"]["level"] == 0
        g = turn(path, "presence", 10)
        assert g["disconnected"] and g["phase"] == "Paused"
        api(path, status=409, control="resume")
    with server():
        api(path, status=409, control="resume")
        assert len(api(path)["outcomes"]) == 10
        api(path, control="end")
    print(
        "Authoritative failures, uncertainty, duplicate rejection, cancellation and disconnect passed"
    )


def public():
    with server(PROFILE_MODE="public", BASE_PATH="/enlightenment"):

        def request(*args, owner="a", **kwargs):
            return api(
                *args,
                prefix="/enlightenment",
                cookie="enlightenment=" + owner * 64,
                **kwargs,
            )

        assert request("/archive") == []
        for kind in (SDK, NATIVE, PHYSICAL, "mock"):
            request(status=403, authority=kind)
        request(status=400, mirror=True)
        path = "/" + str(request(authority="browser"))
        assert request(path)["authority"] == "browser"
        assert request("/archive", owner="b") == []
        request(path, owner="b", status=404)
        request(path + "/events", owner="b", status=404)
        request(path, owner="b", status=404, text="private")
        request(path, owner="b", status=404, control="end")
        request(path, control="end")
    print("Public apparatus restrictions and record isolation passed")


def protocol():
    call(
        "run",
        "--embodiment",
        "browser",
        lines="look down\nlight\nwhat are you?\nand you?\n",
    )
    call("run", "--embodiment", "mock", "--script")
    for fmt in ("json", "csv", "md", "html"):
        result = call("compare", "1", "2", "--format", fmt).stdout
        assert "Enlightenment" in result and "MR-EXP-001-A" in result
        if fmt == "csv":
            assert len(list(csv.DictReader(result.splitlines()))) == 2
        if fmt == "json":
            first = json.loads(result)[0]
            assert (
                first["synthetic"] > 0
                and first["device"] == 0
                and first["classification"] == "desk lamp"
            )
    call("run", "--embodiment", "mock", lines="light\n/disconnect\n")
    assert (
        call("run", "--embodiment", "browser", "--resume", "3", check=False).returncode
        != 0
    )
    call("run", "--embodiment", "mock", "--resume", "3", lines="nod\n/end\n")
    resumed = json.loads(call("export", "3").stdout)
    assert [o["report"]["status"] for o in resumed["outcomes"]] == [
        "failed",
        "completed",
    ]
    print(
        "Controlled terminal experiment, comparison, explicit reconnection and exports passed"
    )


def replay():
    call("run", lines="hello\n/end\n")
    with sqlite3.connect(env["DATABASE"]) as db:
        db.execute(
            "update sessions set data=json_set(data,'$.authority',?,'$.model',json('true'))",
            (PHYSICAL,),
        )
    root = Path(temp)
    trap = root / "bridge/autonomous/.venv/bin/python"
    trap.parent.mkdir(parents=True)
    trap.write_text("#!/bin/sh\ntouch CONTACTED\nexit 1\n")
    trap.chmod(0o700)
    result = subprocess.run(
        [str(Path(BINARY).resolve()), "replay", "1"],
        env=env | {"EXPERIMENT": str(Path("experiments/001.json").resolve())},
        cwd=root,
        text=True,
        capture_output=True,
        check=True,
    )
    assert (
        PHYSICAL in result.stdout
        and "hello" in result.stdout
        and not (root / "CONTACTED").exists()
    )
    assert call("run", "--embodiment", PHYSICAL, check=False).returncode != 0
    print(
        "Recorded physical replay invoked no bridge. Unattended physical run refused."
    )


def sdk():
    with server(EMBODIMENT=SDK):
        path = "/" + str(api(authority=SDK))
        api(status=409, authority=SDK)
        assert "presence" in api(path)["capabilities"]["actions"]
        for i, text in enumerate(
            ["nod", "light", "cool", "dim", "presence", "look down"], 1
        ):
            g = turn(path, text, i)
            assert g["outcomes"][-1]["report"]["status"] == (
                "unsupported" if i == 6 else "completed"
            )
        assert g["beliefs"]["light"] > 5 and g["beliefs"]["desk"] == 5
        assert {e["source"] for e in g["evidence"]} == {"simulator"}
        g = turn(path, "The desk is brighter.", 7)
        assert g["evidence"][-1]["source"] == "testimony"
        turn(path, "What are you?", 8)
        assert turn(path, "And you?", 9)["ending"] == "Enlightenment"
        new_path = "/" + str(api(authority=SDK))
        state = turn(new_path, "is the light on?", 1)
        assert state["outcomes"][-1]["report"]["reading"] in [
            "reported_on",
            "reported_off",
        ]
        assert state["beliefs"]["light"] == 5
        api(new_path, control="end")
    print("SDK authority, unsupported pose, provenance and classification passed")


if __name__ == "__main__":
    for name in sys.argv[1:] or ["boundary", "protocol", "replay", "public"]:
        with tempfile.TemporaryDirectory() as temp:
            env = dict(
                os.environ,
                BASE_PATH="",
                PROFILE_MODE="local-research",
                BIND=HOST,
                AUTONOMOUS_HARDWARE_ENABLED="false",
                AUTONOMOUS_MICROPHONE_ENABLED="false",
                AUTONOMOUS_VOICE_ENABLED="false",
                EMBODIMENT="browser",
                MIRROR="no",
                MOCK_FIXTURE="experiments/failure.json",
                PRESENTATION_MIRROR="none",
                DATABASE=temp + "/study.sqlite",
                MIND_URL="",
                EXPERIMENT="experiments/001.json",
            )
            {
                "boundary": boundary,
                "public": public,
                "protocol": protocol,
                "replay": replay,
                "sdk": sdk,
            }[name]()
