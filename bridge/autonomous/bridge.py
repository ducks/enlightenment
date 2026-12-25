"""One allowlisted command per process. Never use the user's current robot."""
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parent
home = root / ".sim"
home.mkdir(exist_ok=True, mode=0o700)
os.chdir(home)
os.environ["HOME"] = str(home)
for key in ("ROBOT", "PAI_RELAY_KEY", "LAMP_RELAY_KEY", "MIND_KEY"):
    os.environ.pop(key, None)


def cli(*args):
    return json.loads(subprocess.check_output(
        [root / ".venv/bin/pai", "robot", *args, "--json"], timeout=20
    ))


def run(action):
    if action == "start":
        names = {r["name"]: r for r in cli("ls")}
        if "lumen" not in names:
            return cli("new", "lamp", "lumen")
    info = cli("info", "lumen")
    if info.get("virtual") is not True or info.get("model") != "lamp":
        raise RuntimeError("Expected a virtual Lamp")
    if action in ("start", "stop"):
        return cli(action, "lumen")
    host, port = info["address"].rsplit(":", 1)
    if host != "127.0.0.1":
        raise RuntimeError("Expected simulator on loopback")
    import pai
    pai.connect(host, int(port), timeout=2)
    services = pai.services()
    if "sim/lamp" not in services:
        raise RuntimeError("Simulator service missing")
    if action == "status":
        return services
    if action == "nod" and "body/mood" in services:
        return pai.gesture("nod", timeout=4)
    if action in ("adjust_emitted_light", "dim", "cool"):
        colour = "white" if action == "cool" else "warm"
        level = 1 if action == "dim" else 3
        glow = pai.light(colour, level, seconds=3)
        return {"colour": colour, "level": level, "shown": glow.shown}
    if action == "presence":
        return pai.latest("room/presence")
    if action == "probe":
        return [pai.think_fast(q) for q in ("Describe a tree.", "Describe the sea.")]
    return {"unsupported": action}


if __name__ == "__main__":
    print(json.dumps(run(sys.argv[1])))
