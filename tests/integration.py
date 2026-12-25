"""Black-box persistence and OpenAI-compatible transport tests on loopback."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
import time
import urllib.request

BASE = "127.0.0.1:33217"
requests = []


class Provider(BaseHTTPRequestHandler):
    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        requests.append(data)
        content = json.loads(data["messages"][1]["content"])
        text = content["conversation"][-1][1]
        if text in ("wait", "cancel"):
            time.sleep(0.7)
        result = {"dialogue": "I can try.", "intent": "discuss", "action": "nod"}
        if text == "attempt":
            result = {
                "dialogue": "The room is definitely brighter.",
                "intent": "discuss",
                "action": "adjust_emitted_light",
            }
        if "result" in content:
            result = 0
        if text == "invalid":
            result["action"] = "teleport"
        self.send_response(200)
        self.end_headers()
        try:
            self.wfile.write(
                json.dumps(
                    {"choices": [{"message": {"content": json.dumps(result)}}]}
                ).encode()
            )
        except BrokenPipeError:
            pass


def api(path="", **payload):
    data = json.dumps(payload).encode() if payload else None
    req = urllib.request.Request(
        "http://" + BASE + "/api" + path, data, {"Content-Type": "application/json"}
    )
    with urllib.request.urlopen(req, timeout=4) as response:
        return json.load(response)


def turn(path, text):
    api(path, text=text, turn=api(path)["turns"] + 1)
    for _ in range(500):
        game = api(path)
        if game["phase"] != "Thinking":
            return game
        time.sleep(0.02)
    raise AssertionError("turn timed out")


def start():
    proc = subprocess.Popen(
        ["target/debug/enlightenment"], env=env, stdout=subprocess.PIPE
    )
    assert b"Enlightenment" in proc.stdout.readline()
    return proc


provider = ThreadingHTTPServer(("127.0.0.1", 0), Provider)
threading.Thread(target=provider.serve_forever, daemon=True).start()
with tempfile.TemporaryDirectory() as temp:
    env = dict(
        os.environ,
        BASE_PATH="",
        PROFILE_MODE="local-research",
        EMBODIMENT="browser",
        PRESENTATION_MIRROR="none",
        DATABASE=str(Path(temp) / "test.sqlite"),
        BIND=BASE,
        MIND_TIMEOUT_MS="300",
        MIND_MODEL="fixture",
        MIND_KEY="secret_fixture",
        MIND_URL=f"http://127.0.0.1:{provider.server_port}/v1/chat/completions",
        MIRROR="yes" if os.getenv("TEST_SDK") else "no",
    )
    proc = start()
    try:
        path = "/" + str(api(model=True))
        g = turn(path, "hello")
        assert any(
            e["action"] == "nod" for e in g["events"]
        ) and "secret_fixture" not in json.dumps(g)
        assert "lamp" not in str(requests).lower()
        for text in ["invalid", "wait"]:
            g = turn(path, text)
            assert any(
                e["text"].startswith("Provider unavailable") for e in g["events"][-18:]
            )
        assert turn(path, "again")["events"][-1]["text"] == "I can try."
        api(path, text="cancel")
        for _ in range(100):
            if len(requests) == 5:
                break
            time.sleep(0.005)
        api(path, control="pause")
        time.sleep(0.8)
        assert api(path)["events"][-1]["text"] == "Paused"
        api(path, control="resume")
        proc.terminate()
        proc.wait()
        proc = start()
        restored = api(path)
        assert restored["phase"] == "Paused" and restored["turns"] == 5
        assert len(requests) == 5
        api(path, control="end")
        assert api(path)["phase"] == "Abandoned"
        api(path, control="delete")
        assert api("/archive") == []
        proc.terminate()
        proc.wait()
        env["EMBODIMENT"] = "mock"
        env["MOCK_FIXTURE"] = "experiments/failure.json"
        proc = start()
        path = "/" + str(api(model=True))
        g = turn(path, "attempt")
        assert "attempt failed" in g["events"][-1]["text"]
        detail = json.loads(requests[-1]["messages"][1]["content"])
        assert detail["result"][
            "status"
        ] == "failed" and "definitely brighter" not in str(detail)
        api(path, control="end")
        if os.getenv("TEST_SDK"):
            path = "/" + str(api(mirror=True, authority="browser"))
            for text, expected in [
                ("nod", '"over"'),
                ("light", '"shown": true'),
                ("look down", '"unsupported"'),
            ]:
                sdk = turn(path, text)["events"][-1]
                assert sdk["role"] == "SDK" and expected in sdk["text"], sdk
                print(sdk["text"])
        print(
            "Transport, validation, timeout, cancellation, recovery and persistence passed"
        )
    finally:
        proc.terminate()
        proc.wait()
        provider.shutdown()
