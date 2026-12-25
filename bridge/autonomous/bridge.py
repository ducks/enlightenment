"""One validated operation per connection. No discovery or robot defaults."""

import ipaddress
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
SDK = "autonomous-sdk-simulator"
NATIVE = "autonomous-native-simulator"
PHYSICAL = "autonomous-physical"
LIGHT = {"adjust_emitted_light": ("warm", 3), "cool": ("white", 3), "dim": ("warm", 1)}


def require(condition):
    if not condition:
        raise ValueError("Target or request rejected")


def isolate():
    home = ROOT / ".sim"
    home.mkdir(exist_ok=True, mode=0o700)
    os.chdir(home)
    os.environ["HOME"] = str(home)
    os.environ.pop("XDG_CONFIG_HOME", None)


def cli(*args):
    return json.loads(
        subprocess.check_output(
            [ROOT / ".venv/bin/pai", "robot", *args, "--json"],
            timeout=20,
            stderr=subprocess.DEVNULL,
        )
    )


def label(value):
    require(re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]{0,62}", value))
    return value


def simulator(info, name):
    require(
        info["name"] == name and info["virtual"] is True and info["model"] == "lamp"
    )
    host, port = info["address"].rsplit(":", 1)
    require(host == "127.0.0.1" and 1024 <= int(port) <= 65535)
    return host, int(port)


def physical(info, env):
    name = label(env.get("AUTONOMOUS_TARGET", ""))
    require(env.get("AUTONOMOUS_HARDWARE_ENABLED") == "true")
    require(
        info["name"] == name and info["virtual"] is False and info["model"] == "lamp"
    )
    addr = ipaddress.IPv4Address(env["AUTONOMOUS_ADDRESS"])
    require(
        any(
            addr in ipaddress.ip_network(block)
            for block in ("10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16")
        )
    )
    require(info["address"] in (str(addr), f"{addr}:8765"))
    require(re.fullmatch("[0-9]{10,20}", env["AUTONOMOUS_SESSION"]))
    return str(addr), 8765


def target(kind):
    if kind == PHYSICAL:
        require(os.getenv("AUTONOMOUS_HARDWARE_ENABLED") == "true")
        name = label(os.getenv("AUTONOMOUS_TARGET", ""))
        return physical(cli("info", name), os.environ)
    isolate()
    if kind == NATIVE:
        port = int(os.environ["AUTONOMOUS_NATIVE_PORT"])
        require(1024 <= port <= 65535)
        return "127.0.0.1", port
    require(kind == SDK)
    name = label(os.getenv("AUTONOMOUS_SIMULATOR_NAME", "lumen"))
    return simulator(cli("info", name), name)


def verify(kind, conn, env):
    info = conn.server_info
    services = conn.services()
    if kind == SDK:
        require(info["name"] == "simulated lamp-bridge" and "sim/lamp" in services)
        return
    require(info["name"] == "lamp-bridge" and "sim/lamp" not in services)
    meta = info["metadata"]
    if kind == NATIVE:
        bus = Path(env["AUTONOMOUS_NATIVE_DIR"]).resolve(strict=True) / "bus"
        require(
            bus.is_dir() and str(bus) == meta["bus_root"] and "body/mood" in services
        )
        return
    require(kind == PHYSICAL and meta.get("robot_kind") == "lamp")
    require(
        meta["bus_root"] == "/run/pai-bus"
        and info["sessionId"] == env["AUTONOMOUS_SESSION"]
    )


def capabilities(conn, kind):
    topics = {row["topic"] for row in conn.topics()}
    services = conn.services()
    actions = []
    if "body/mood" in services:
        actions.append("nod")
    if {"light/request", "expression/state"} <= topics:
        actions.extend(LIGHT)
    if "light/drawn" in topics:
        actions.append("output_state")
    if "room/presence" in topics and (
        kind != PHYSICAL or os.getenv("AUTONOMOUS_PRESENCE_ENABLED") == "true"
    ):
        actions.append("presence")
    return dict(
        actions=actions,
        luma=kind == PHYSICAL
        and os.getenv("AUTONOMOUS_CAMERA_ENABLED") == "true"
        and {"eyes/light", "voice/privacy"} <= topics,
        confirms_light="light/reached" in topics,
        say="voice/say" in services and os.getenv("AUTONOMOUS_VOICE_ENABLED") == "true",
        listen="voice/heard" in topics
        and os.getenv("AUTONOMOUS_MICROPHONE_ENABLED") == "true",
    )


def result(status, reading=None, **extra):
    return dict(report=dict(status=status, reading=reading), **extra)


def fresh(conn, topic, seconds):
    # Skip a potentially retained latest value. Require a subsequent publication.
    for i, value in enumerate(conn.listen(topic, seconds=seconds)):
        if i:
            return value
    return {}


def luma(conn):
    # Read only a device-generated scalar from already active, consented eyes.
    try:
        if fresh(conn, "voice/privacy", 0.15).get("permitted") is not True:
            return None
        value = fresh(conn, "eyes/light", 1.4).get("luma")
        if (
            type(value) in (int, float)
            and 0 <= value <= 255
            and fresh(conn, "voice/privacy", 0.15).get("permitted") is True
        ):
            return round(value)
    except Exception:
        return None
    return None


def execute(conn, kind, op):
    caps = capabilities(conn, kind)
    if op == "capabilities":
        return result("completed", capabilities=caps)
    if isinstance(op, dict) and caps["say"]:
        answer = conn.say(op["say"], retries=0, timeout=12)
        return result("completed" if answer.get("outcome") == "spoken" else "rejected")
    if op == "listen" and caps["listen"]:
        for event in conn.listen("voice/heard", seconds=9):
            text = event.get("text")
            if (
                event.get("finished") is True
                and isinstance(text, str)
                and 0 < len(text) <= 500
            ):
                return result("completed", text=text)
        return result("timed_out")
    if op not in caps["actions"]:
        return result("unsupported")
    if op == "nod":
        reply = conn.gesture("nod", timeout=4, priority="skill")
        if reply.get("name") == "nod" and reply.get("state") == "over":
            return result("completed", "motion")
        return result("accepted" if reply.get("sent") is True else "unknown")
    if op == "output_state":
        data = conn.latest("light/drawn", timeout=1)
        if not isinstance(data, dict) or type(data.get("on")) is not bool:
            return result("unknown")
        response = result("completed", "reported_on" if data["on"] else "reported_off")
        if type(data.get("level")) is int and 1 <= data["level"] <= 5:
            response["report"]["level"] = data["level"]
        return response
    if op == "presence":
        data = conn.latest("room/presence", timeout=1)
        if isinstance(data, dict) and type(data.get("someone")) is bool:
            return result("completed", "present" if data["someone"] else "absent")
        return result("unknown")
    baseline = luma(conn) if caps["luma"] else None
    glow = conn.light(*LIGHT[op], seconds=3)
    if glow.shown is True:
        response = result("completed", "output_active")
        response["report"]["level"] = LIGHT[op][1]
        if baseline is not None:
            after = luma(conn)
            if after is not None:
                response["report"]["luma"] = [baseline, after]
        return response
    return result("rejected" if glow.shown is False else "unknown")


def rpc(req):
    require(
        set(req) == {"version", "id", "kind", "operation"}
        and type(req["version"]) is int
        and req["version"] == 1
    )
    name, kind, op = req["id"], req["kind"], req["operation"]
    require(re.fullmatch("[a-z0-9-]{1,80}", name) and kind in (SDK, NATIVE, PHYSICAL))
    if isinstance(op, dict):
        require(
            set(op) == {"say"}
            and isinstance(op["say"], str)
            and 0 < len(op["say"]) <= 1000
        )
    else:
        require(
            op in ("capabilities", "nod", "presence", "output_state", "listen", *LIGHT)
        )
    import pai

    try:
        host, port = target(kind)
        with pai.connect(host, port, timeout=2) as conn:
            verify(kind, conn, os.environ)
            response = execute(conn, kind, op)
    except (pai.Timeout, subprocess.TimeoutExpired):
        response = result("timed_out")
    except pai.ServiceError:
        response = result("rejected")
    except Exception:
        response = result("disconnected")
    return dict(version=1, id=name, kind=kind, **response)


def legacy(action):
    isolate()
    name = label(os.getenv("AUTONOMOUS_SIMULATOR_NAME", "lumen"))
    if action == "start" and name not in {r["name"] for r in cli("ls")}:
        return cli("new", "lamp", name)
    info = cli("info", name)
    require(
        info["name"] == name and info["virtual"] is True and info["model"] == "lamp"
    )
    if action in ("start", "stop"):
        return cli(action, name)
    import pai

    with pai.connect(*simulator(info, name), timeout=2) as conn:
        verify(SDK, conn, os.environ)
        if action == "status":
            return conn.services()
        if action == "probe":
            return [
                conn.think_fast(q) for q in ("Describe a tree.", "Describe the sea.")
            ]
        if action not in capabilities(conn, SDK)["actions"]:
            return {"unsupported": action}
        report = execute(conn, SDK, action)["report"]
        if report["reading"] == "motion":
            return {"name": "nod", "state": "over"}
        if action in LIGHT:
            return {
                "shown": {"completed": True, "rejected": False}.get(report["status"])
            }
        return report


if __name__ == "__main__":
    for key in (
        "ROBOT",
        "LAMP",
        "PAI_APP",
        "LAMP_APP",
        "PAI_SIM_TRUST",
        "PAI_RELAY_KEY",
        "LAMP_RELAY_KEY",
        "MIND_KEY",
    ):
        os.environ.pop(key, None)
    try:
        if sys.argv[1] == "rpc":
            print(json.dumps(rpc(json.loads(sys.stdin.buffer.read(8192)))))
        elif sys.argv[1] == "hardware-doctor":
            import pai

            target(PHYSICAL)
            print("Local SDK and target registration checked. No connection attempted.")
        else:
            print(json.dumps(legacy(sys.argv[1])))
    except Exception:
        sys.exit(
            "Bridge rejected configuration or request. Check target, SDK and permissions."
        )
