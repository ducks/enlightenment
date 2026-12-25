# Physical apparatus · operator procedure

**Implemented against the Python SDK, unverified on hardware.** See docs/hardware-readiness.md before any connection. Never attach a real target for ordinary development, CI or public operation.

Use an isolated, trusted network and the manufacturer's initial setup. The official guide warns that anyone on the network can control and deploy to a device with Connect SDK active. Use the app's Connect SDK setting only with owner permission. The SDK connection on 8765 is unpaired. Paired control on 7731 is a different interface. Do not forward either. The manufacturer notes a nod on selection. Keep the head clear before starting. Follow the delivered device's instructions.

## Deliberate registration

The following Bash examples are **future manual operations**. Use a reserved private IPv4 address independently checked against the actual device and its label. Use the SDK installed by make simulator-setup. Registration and reading server_info make live connections. Never use a simulator address.

    export AUTONOMOUS_TARGET=fixture01
    export AUTONOMOUS_ADDRESS=192.168.1.50
    bridge/autonomous/.venv/bin/pai robot add "$AUTONOMOUS_TARGET" "$AUTONOMOUS_ADDRESS"
    bridge/autonomous/.venv/bin/python -c 'import os,pai; c=pai.connect(os.environ["AUTONOMOUS_ADDRESS"],8765,timeout=2); print(c.server_info["name"], c.server_info["metadata"].get("robot_kind"), c.server_info["sessionId"]); c.close()'

Verify lamp-bridge, lamp and the current session against the apparatus under your control. Set AUTONOMOUS_SESSION to that decimal session ID privately in this shell. The adapter requires the same registered non-virtual name, exact IP, port 8765, model lamp, live robot_kind lamp, bus root /run/pai-bus, matching session and absence of sim/lamp **on every operation**. Unknown or changed values fail closed. A bridge restart requires rechecking the target. No fallback to a selected robot. Device ID is an operational pin for a trusted LAN. The SDK session is a startup timestamp, forgeable by a hostile peer. No cryptographic hardware attestation or stable serial API was established.

    export AUTONOMOUS_HARDWARE_ENABLED=true
    make hardware-doctor
    target/debug/enlightenment capabilities --embodiment autonomous-physical
    make experiment-hardware

Doctor checks local registration and SDK availability without connecting. The capability command and experiment explicitly connect. Use an interactive terminal, one trusted user and one controlling workstation. An advisory lock under the operator home excludes another Enlightenment physical session on that account. There is no distributed lease. Do not run another control process. No auto discovery, deployment, joint frames, posture overrides, increased priority or arbitrary skills. Firmware arbitration stays in force.

## Observation and voice

Start text-only with all optional flags disabled. Presence needs AUTONOMOUS_PRESENCE_ENABLED=true and permission to use the room topic. The optional aggregate procedure is in docs/observation.md. Acknowledge uncertainty. Do not report a brighter desk unless you actually observe it.

For a separate consented session, AUTONOMOUS_VOICE_ENABLED=true allows voice/say when advertised. AUTONOMOUS_MICROPHONE_ENABLED=true enables /listen for a single finished voice/heard event over nine seconds. The application never turns on the device microphone. The platform must already supply that topic. Inspect the proposed text and use /send to confirm. Output and listening are serialized and recent exact echoes are dropped. Nothing continuously subscribes. No exclusive control of the manufacturer's assistant is assumed. If both would respond, stay in text mode or use independent local dictation into the text field. Never disable privacy or safety controls.

## Interruption

Use Ctrl-C or /stop to abandon, /disconnect to pause and exit. Ctrl-C also interrupts a voice wait. The app cancels its own tasks and closes or terminates its short-lived bridge. **No confirmed physical emergency stop.** A delivered gesture may finish and a light claim can persist until expiry. Use manufacturer controls for physical interruption. Confirm the apparatus is safe before resuming. Recheck identity and run target/debug/enlightenment run --embodiment autonomous-physical --resume ID explicitly. Interrupted actions are never replayed. Disable Connect SDK when finished and clear the private shell variables.
