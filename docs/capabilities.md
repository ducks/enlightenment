# Capability register · 25 December 2026

Verified means executed locally against that column. Fixture means scripted data or a mocked SDK transport only. Implemented means a guarded adapter path exists. All physical operations remain unverified. Unsupported describes this application. A dash means no implementation in that condition.

| Operation | Browser | Mock | SDK rc15 | Native rc4 kit | Physical |
|---|---|---|---|---|---|
| Connection and registry | Synthetic | Fixture | Verified | Verified | Fixture gates only |
| Nod | Synthetic | Fixture | Verified over | Verified over, also saw timeout | Implemented, fixture |
| Down, turn, tilt, reach, rest | Synthetic | Scriptable | Unsupported | Unsupported | Unsupported |
| Warm output | Synthetic | Fixture | Verified shown | Request verified, effect unknown | Implemented, fixture |
| White as cool and warm dim | Synthetic | Scriptable | Verified shown | Implemented, confirmation unknown | Implemented, fixture |
| Off | Synthetic | Scriptable | Unsupported | Unsupported | Unsupported |
| Latest light/drawn | — | Scriptable | Verified on | Verified off | Implemented |
| Presence | — | Fixture | Verified | Verified | Permission gated, unverified |
| Desk and visible light effect | Synthetic | Scriptable | Unsupported | Unsupported | Unsupported |
| Aggregate eyes/light comparison | — | Fixture | Disabled | Disabled | Fixture only, optional |
| SDK say and voice/heard | — | — | Service dependent | Service dependent | Fixture only, optional |
| Raw camera, joint trajectories, generic skills | — | — | Unsupported | Unsupported | Unsupported |
| Confirmed device stop | — | — | Unknown | Unknown | Unknown |

Run target/debug/enlightenment capabilities --embodiment autonomous-sdk-simulator with the simulator running. This checks actual services and topics. The registry reports policy-enabled presets, confirmation channels and observation quality. Missing mappings are disabled. Registry presence never establishes execution. The ring uses skill priority, warm or white, three seconds at level 3 or warm level 1. The application never claims exclusive ownership. Browser local speech synthesis remains separate from SDK voice.
