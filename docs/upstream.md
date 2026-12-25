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
