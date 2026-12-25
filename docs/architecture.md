# Experiment 001 · system boundaries

One Rust package separates the engine, embodiment, inference and server into modules. Browser code renders synthetic scenes or the selected apparatus record. The character has no device access.

1. GET /experiment/new loads the briefing. It creates no session. POST /api creates an active record after options are confirmed. Duration is measured in seconds with zero reserved for an untimed session.
2. The server ticks sessions using Instant. Game::tick consumes elapsed milliseconds, allowing deterministic tests. Only Active advances. A submitted message enters Thinking. Pause, resume and abandon are explicit transitions. A response belongs to one sequence position and cannot overwrite a later pause or termination. A request already sent may continue until its timeout.
3. A provider produces dialogue, an optional typed action and an intent. The selected apparatus validates the preset and returns a structured report. The engine grants evidence before the response. The optional Python bridge has distinct authoritative and presentation-only paths. See docs/embodiment.md.
4. Terminal conditions run in definition order. The engine freezes the clock immediately. The client presents the final sequence before navigating to the report. A new event or pause supersedes pending presentation. The transcript keeps all observed dialogue.
5. SQLite stores a version of the session with its ordered events after each transition and at five-second checkpoints. A restart pauses unfinished studies. The composite session id and event sequence identify events. Each stores wall time, active milliseconds, pose, light and belief snapshots. JSON Lines contains events. Full JSON additionally contains evidence, hypotheses and awards. Playback steps through state snapshots with minimum display intervals. It approximates performance timing and never reissues commands.

## Interfaces

GET /api lists available configuration. GET /api/archive lists local files. GET /api/{id} reads a snapshot. POST to the same path accepts text and the next turn number, or control with pause, resume, reconnect, end or delete. Delete applies to finished records. GET /api/{id}/events opens SSE with state on change and active time updates. The local profile assumes a trusted operator. Public mode filters records by cookie digest. Researcher mode controls visibility in the interface. It is not an authorization layer.

## Limits

The server keeps active sessions in memory and rewrites snapshots synchronously under a lock. This suits short local studies. Unbounded sandbox histories and concurrent use need a different storage strategy. Database errors can terminate a request. Keep backups. New JSON fields have legacy defaults. The owners table keeps public cookie digests separate. No recording, raw provider payloads or provider credentials are required for replay.
