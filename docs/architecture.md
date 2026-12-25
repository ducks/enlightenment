# Experiment 001 · system boundaries

One Rust package separates the engine, embodiment, inference and server into modules. Browser code renders the authoritative scene. The character has no device access.

1. GET /experiment/new loads the briefing. It creates no session. POST /api creates an active record after options are confirmed. Duration is measured in seconds with zero reserved for an untimed session.
2. The server ticks sessions using Instant. Game::tick consumes elapsed milliseconds, allowing deterministic tests. Only Active advances. A submitted message enters Thinking. Pause, resume and abandon are explicit transitions. A response belongs to one sequence position and cannot overwrite a later pause or termination. A request already sent may continue until its timeout.
3. A provider produces dialogue, an optional typed action and an intent. The scene validates the action, applies it and records the result. Only the application derives evidence. Browser state is a simulated observation. The optional Python process is a best-effort mirror and records its own results.
4. Terminal conditions run in definition order. The engine freezes the clock immediately. The client presents the final sequence before navigating to the report. A new event or pause supersedes pending presentation. The transcript keeps all observed dialogue.
5. SQLite stores a version of the session with its ordered events after each transition and at five-second checkpoints. A restart pauses unfinished studies. The composite session id and event sequence identify events. Each stores wall time, active milliseconds, pose, light and belief snapshots. JSON Lines contains events. Full JSON additionally contains evidence, hypotheses and awards. Playback steps through state snapshots with minimum display intervals. It approximates performance timing and never reissues commands.

## Interfaces

GET /api lists available configuration. GET /api/archive lists local files. GET /api/{id} reads a snapshot. POST to the same path accepts a text field or control field with pause, resume, end or delete. Delete applies to finished records. GET /api/{id}/events opens SSE with state on change and active time updates. The server assumes one trusted operator. Researcher mode controls visibility in the interface. It is not an authorization layer.

## Limits

The server keeps active sessions in memory and rewrites snapshots synchronously under a lock. This suits short local studies. Unbounded sandbox histories and concurrent use need a different storage strategy. Database errors can terminate a request. Keep backups. No schema upgrade from experimental builds is promised. No recording, raw provider payloads or provider credentials are required for replay.
