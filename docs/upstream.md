# PhysicalAI field notes

Reviewed 25 December 2026. Reference tree at https://github.com/autonomous-ai/physical-ai/tree/6db92402014eda5c0d35b8a047b1baf1cab3188d
and published package at https://pypi.org/project/physical-ai-sdk/0.1.113rc15/ . Recheck on kit release.

| Classification | Finding |
|---|---|
| Verified locally | CPython 3.12, physical-ai-sdk 0.1.113rc15, Linux x86_64. Created lumen with pai robot new lamp lumen. Robot info returned a virtual Lamp on a dynamically assigned loopback port. No selected robot was needed. |
| Verified locally | Service discovery included sim/lamp, sim/scene, sim/sense, body/mood, voice/say, think/fast, think/slow, memory/call, skills/list and apps/deploy. Discovery says nothing about fidelity or successful execution of those services. |
| Verified locally | A nod completed. The ring acknowledged warm level 3 with shown true. room/presence returned someone true, nobody_s 0 and by face. This describes simulated presence. |
| Verified locally | With no relay key, two unrelated think_fast calls returned the same answer explaining that there was no model. No live language inference was performed. |
| Documented upstream | sdk/python/src/pai/sim_relay.py routes fast and slow requests to the relay when configured. sim_scenes.py can substitute scene responses. The default result above is specific to the unconfigured virtual robot. |
| Documented upstream | sdk/examples/hello-nod uses room/presence, a limited warm light claim and a skill-priority nod. sdk/python/src/pai/client.py defines named gestures, move with joint frames and a step interval, light, say, latest, listen, services and the arbitration results. |
| Documented upstream | The ring supports named colours including warm, white, red, green and blue at integer levels 1–5. Claims can be outranked, expire or be released. Acknowledgement and a request are separate. |
| Unavailable | No continuous Kelvin control in the inspected light method. White is the mirror approximation for cool. No desk lux sensor is assumed. |
| Documented upstream | sdk/guide/models.md runs arbitrary local inference beside a Python SDK client. sdk/guide/ship.md and sdk/guide/cli.md cover deployment. Deployed Python programs have a restricted dependency environment. A Rust web server does not fit that format directly. |
| Documented upstream | agents/README.md describes task delegation and agent credentials. sdk/guide/environments.md separates local tests and replay from signed-in official runs scored out of 100. Community environments have a separate approval process. |
| Inferred | The supported external client pattern allows an original application character to select a small set of gestures. The built-in personality, safety policy, identity and memory are untouched. |
| Unknown | Whether a competition entry may use a sidecar process, any restrictions on models, and whether the environment leaderboard is relevant. No official score was requested. |

Useful source paths under the pinned tree include sdk/reference/topics.md, sdk/reference/services.md, sdk/guide/simulator-scenes.md, sdk/examples/new_gesture.py, os/crates/sim/README.md and os/docs/simulator-lamp.md. Prefer the crate README for implemented behavior. The design document includes proposals.

## Second review · 25 December 2026

Checked upstream HEAD 6db92402014eda5c0d35b8a047b1baf1cab3188d, installed Python 3.12 SDK 0.1.113rc15, and the official native rc4 Linux x64 bundle at 449ff9460e029c4ffeb8ffcdf91cce18e6594c44. Verified the archive against its release SHA-256. Bundle and sources stayed outside the repository.

- Documented upstream in sdk/guide/README.md and sdk/guide/cli.md. After initial setup the app's Connect SDK switch controls a trusted-LAN WebSocket bridge. No pairing challenge on that SDK path. A person on the LAN may control or deploy to it. The separate paired control API has different permissions. No access to that route is required. Selection can nod the robot.
- sdk/bridge/src/{version,wire,lib}.rs exposes name, run-specific sessionId, bus_root and sometimes robot_kind. Session ID is derived from startup time. It is neither a serial number nor authenticated identity. The SDK can infer a Lamp on older bridges. Our physical gate requires the actual field. The product service uses /run/pai-bus. Verify these assumptions on delivered firmware.
- sdk/python/src/pai/client.py, sdk/reference/topics.md and sdk/reference/services.md define services(), topics(), server_info, latest(), listen(), gesture(), light() and say(). A gesture over event is stronger than sent. The SDK matches a ring claim against light/reached or light/outranked. The light/drawn topic describes current composite output and light/state describes the base setting. Neither is a calibrated environmental reading. body/limits and movement arbitration remain under platform control.
- Documented upstream. voice/heard carries finalized or partial speech events. voice/say returns an outcome that can include refusal or mute. No exclusive assistant handoff or guaranteed hardware halt was established for this client. This application uses neither raw microphone streams nor a replacement assistant. eyes/light is optional mean image luma. The bridge never requests camera/jpeg.
- Verified locally. Native kit service discovery showed body/mood, body/gaze, skills/list, voice/say, memory/call, actions/call and eyes/who, without sim/lamp. The native kit and Python simulator gave different light acknowledgements. Service names alone establish no permission, executable skill, lasting memory, real inference or deployment ability. See docs/capabilities.md for test scope.

References

https://github.com/autonomous-ai/physical-ai/blob/6db92402014eda5c0d35b8a047b1baf1cab3188d/sdk/guide/README.md

https://github.com/autonomous-ai/physical-ai/blob/6db92402014eda5c0d35b8a047b1baf1cab3188d/sdk/reference/topics.md

https://github.com/autonomous-ai/physical-ai/blob/6db92402014eda5c0d35b8a047b1baf1cab3188d/sdk/python/src/pai/client.py
