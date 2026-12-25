# Apparatus register · EXP–001

One authority per record. Browser is the default. Set EMBODIMENT to mock, autonomous-sdk-simulator or autonomous-native-simulator to offer that condition alongside Browser on the local briefing. The operator prepares the appropriate target first. Connection and capability checks happen on start. An unavailable apparatus leaves the briefing open. Changing apparatus requires a new record. Physical control lives exclusively in an interactive terminal.

    make embodiments
    make capabilities
    make experiment-browser
    EMBODIMENT=mock make experiment-terminal
    EMBODIMENT=autonomous-sdk-simulator make dev

Terminal commands start with a slash. Use /pause, /resume, /evidence, /capabilities, /export, /listen, /end or /stop. /disconnect saves a paused record. Run target/debug/enlightenment run --embodiment mock --resume 12 with the matching condition to reconnect. Never open the same active study in two processes. Use separate DATABASE paths for web and CLI writers.

## Boundary

- src/body.rs owns the synthetic scene and fixed presets. src/embodiment.rs binds the condition to a registry and resolves a typed request. Presence, scene and output-state queries have independent observation types and time budgets. A fixture supplies ordered reports and optional delays. See experiments/failure.json. Unmapped operations return unsupported. A missing fixture step yields unknown.
- src/main.rs orchestrates the shared CLI and HTTP turn. It persists the participant and pending action, releases the lock before inference or bridge I/O, checks the live turn again and commits the result. Only active time advances. Ending or pausing aborts pending work. Cancelling a child cannot retract a command already delivered. HTTP submissions from the interface carry the expected next turn number. That field is required for external and mirrored turns.
- src/game.rs accepts only matching reports. No browser body changes on external calls. The legacy body field in an external record is a scene placeholder. Use outcomes for actual reported state. Final poses are browser-only. A configured model can select a grounded response after an external outcome. Only context, a neutral result and candidate lines are supplied. No second call for ordinary dialogue.
- bridge/autonomous/bridge.py accepts one versioned JSON request over standard input. It validates target, hardware mode, name, model and operation for every short-lived connection. One matching typed reply, then close. No network listener, arbitrary topic or shell API. The bridge uses manufacturer arbitration and fixed gestures. No retries after uncertain movement.
- MIRROR=yes or PRESENTATION_MIRROR=autonomous-sdk-simulator offers an optional presentation-only mirror on Browser. SDK lines have no evidence authority. A simulator selected directly in the apparatus field has authority. The mirror cannot add an observation to the ledger.
- The local researcher view under Instrumentation exposes the decision timeline, expandable outcomes and underlying record. Wall stamps include waiting. Active time freezes during Thinking. Replay uses saved snapshots and text-only reported observations for non-browser records. It never reissues operations or starts speech.

Defaults are listed in .env.example. Timeout settings are milliseconds bounded to 50–30000. Give the bridge time to verify the target and receive the manufacturer's response. On loss the study pauses. Reconnect in a matching simulator server or explicitly resume from the terminal. No background reconnect.
