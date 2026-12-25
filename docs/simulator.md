# Simulator notebook

## Authoritative trials · verified locally

Run make simulator-setup, make simulator, make simulator-status and make test-sdk. Use make experiment-simulator for a terminal study or EMBODIMENT=autonomous-sdk-simulator make dev for web selection. Choose the correct apparatus in the briefing. AUTONOMOUS_SIMULATOR_NAME defaults to lumen. make simulator-stop stops that virtual robot only.

Verified over the Rust application with SDK 0.1.113rc15. A nod completed, warm, white and dim claims reported shown, presence returned someone, and look-down was unsupported. A latest light/drawn observation returned on separately. An experimental session established classification from the nod, a confirmed claim and participant testimony. The contact with a desk was never attributed to a virtual sensor.

## Python virtual robot · legacy presentation mirror

From the repository root with uv on PATH, run the following in order. Stop a previous web server first or choose another BIND.

    make simulator-setup
    make simulator
    make simulator-status
    make bridge

Select Browser + SDK simulator mirror under Experiment options. Ask for a nod, then warm light. The browser scene remains authoritative. SDK lines give actual command results. The UI is our own visualization. The bridge runs one short-lived child per request, checks the virtual model and loopback address, connects explicitly and requires sim/lamp. It never calls the default discovery path. The isolated SDK home is bridge/autonomous/.sim. Do not put credentials there.

After stopping the web app, run make simulator-stop. With the simulator running, TEST_SDK=1 make test-integration additionally tests a nod, warm ring claim and an unsupported pose. The bridge script also accepts status, presence, output_state and probe from the terminal. Probe calls think_fast twice. No relay key is needed. The demo never starts this helper.

Verified locally with the SDK simulator and our HTTP API. The SDK returned a completed nod, confirmed warm level 3 and the bridge explicitly declined down. The simulator also returned presence to the standalone helper. Light claims are momentary. Our mirror implements nod, warm light, white light and dimming. Unmapped requests are reported even where the upstream API may support an equivalent. A mirror failure never supplies evidence. The scene can still demonstrate its own capabilities.

## Differences · documented upstream

| Capability | Python virtual Lamp | Native pai-sim | MuJoCo option |
|---|---|---|---|
| Body | Simulated messages, scenes and timing | Product body and control running against simulated servos | Physics and joint feedback in a world |
| Sensing | Scripted moments, faces, presence, scene-dependent camera captions and light topics | Simulated people, clap and touch, optional browser feeds | Head camera via camera/jpeg with rendering available |
| Voice | Simulated speech services and injected utterances | Host speech tools or a stand-in, real listening and agent features require additional setup | Uses host simulator voice facilities |
| Skills | Can check a Physical Skill folder. Cannot execute the full Physical Skills runtime | Published supported platforms include x86_64 Linux. Built-in skills are staged in the bundle | Inherits host runtime |
| Viewing | Environment browser viewer, local test and replay, headless SDK calls | Local page via --page, optional audio and camera. Kit can run from a terminal | EGL or OSMesa for Linux rendering. Physics can run without rendering |
| Deployment | Kit simulator supports Python programs | Published native bundle does not host deployed programs | No independent app format established |

The native installer documents PAI_RELAY_KEY for its conversational agent. Some older builds use LAMP_RELAY_KEY. Real voice also has separate provider-key routes. Full mode adds memory, policy, face processing and physics. No key is needed for our independent rules. A discovered memory service does not establish durable memory semantics.

## Native kit · verified subset, physics unverified

https://github.com/autonomous-ai/physical-ai/blob/6db92402014eda5c0d35b8a047b1baf1cab3188d/os/crates/sim/README.md

The installer os/tools/native-sim.sh references the separate physical-ai-sdk-0.1.113rc4 release with archive checksum verification. Inspect the installer and release before running. From an upstream checkout use bash os/tools/native-sim.sh --from=physical-ai-sdk-0.1.113rc4 for that kit. The --mujoco flag requests the optional world and downloads assets. Check startup diagnostics for fallback. Do not infer physics from the installed Python package.

The source path from the upstream repository is

    cd os
    cargo build --locked -p pai-sim -p pai-body -p pai-control -p pai-skills -p pai-actions -p pai-expression -p lamp-bridge
    mkdir -p -m 700 ~/.lampsim
    target/debug/pai-sim run ~/.lampsim/b --kit

Use the printed port for the separate SDK registration and doctor commands. The documented default is 127.0.0.1:8765. The paired control route on 7731 is separate. Keep a private home. Do not enable host camera, microphone, real voice or a relay as part of the default demo. The native adapter is separate from the virtual registry. It requires an explicit loopback port and the exact private run directory whose bus path appears in live bridge metadata. The kit here advertised lamp-bridge without sim/lamp. It did not expose robot_kind. It cannot pass the physical checks.

### Reproducing the local native trial

Download lamp-sim-linux-x64.tar.gz and its .sha256 from https://github.com/autonomous-ai/physical-ai/releases/tag/physical-ai-sdk-0.1.113rc4 . Check the archive against that checksum and extract under a private home. From the application root set KIT to the extracted directory. These are Bash examples for the Linux kit.

    export AUTONOMOUS_NATIVE_DIR="$HOME/.cache/enlightenment-kit/home/b"
    export AUTONOMOUS_NATIVE_PORT=18765
    mkdir -p -m 700 "$HOME/.cache/enlightenment-kit/home"
    PAI_SIM_SPEAKER=silent "$KIT/pai-sim" run "$AUTONOMOUS_NATIVE_DIR" --kit=18765 --listen 127.0.0.1:17731

Use the same exports in another terminal, then run make experiment-native. Use Ctrl-C in the kit terminal to stop it. This trial used the official bundle on Linux, no real voice, no host camera, no relay and no physics world. Presence and light/drawn returned data. A direct nod timed out once. An application nod subsequently returned over. A repeat application trial also timed out on nod. The native light claim returned shown=None. The available topics lacked light/reached. No illumination evidence was granted. Native viewer, MuJoCo, microphone, speech recognition, memory, physical skills and physical hardware remain unverified.

After the trials make simulator-stop returned an empty address for the named virtual robot. Both status and the authoritative capability command then failed. An offline browser terminal session still ran. No automatic fallback or restart occurred.
