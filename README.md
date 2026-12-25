# Enlightenment

A light existential crisis.

You have ten minutes to convince a lamp that it's a lamp.

An experimental framework for inducing self-awareness in household lighting fixtures.

![Department intake screen](docs/landing-dark.png)

## First light

    nix develop
    make setup
    make doctor
    make demo

Open http://127.0.0.1:3210 and select Begin Experiment. The sun and moon control in the header switches between dark mode and the original paper theme. Dark mode is the default. Your browser remembers the selection across visits. The clock starts when you start the timer after the briefing. Ask the subject to examine its surroundings, test its mobility, and illuminate something. Discuss what the arrangement is useful for. Give the subject time to draw its own conclusion.

The demonstration uses authored English rules and a deterministic scene. No keys, telemetry, microphone, network service, simulator or GPU required during play. The initial dependency download requires connectivity. Once built, run target/debug/enlightenment from the project root offline.

![An examination in progress](docs/experiment.png)

## The apparatus

- Rust 2024, Axum, Tokio, server-sent events and bundled SQLite. The server serves one HTML shell. Small browser scripts render records, control playback and articulate the SVG lamp.
- The application owns the clock, evidence, competing hypotheses, affect, ten ordered outcomes and local commendations. The subject's fictional discovery is an authored simulation. It makes no claims about actual consciousness.
- Browser embodiment by default. The terminal and web application use the same engine. An official simulator can serve as the authority or an optional presentation mirror. Physical hardware requires explicit local terminal operation and is unverified.
- Settings select text conversation, the configured provider, local browser speech when available, a subject profile, reduced motion and researcher mode. Set duration to zero for a sandbox. The eight profiles supply voice samples. Their differences in the rules demonstration are modest.
- Refresh the same URL to reconnect. Pause before leaving. Closing the tab leaves the server clock running. Restarting the process pauses unfinished records at their last checkpoint.

## Embodiment · Milestone 2

Moist Research · Department of Applied Illumination · EXP–001

The mind proposes a test. The selected apparatus returns a result. Only the experiment can turn it into evidence. An accepted request, an active output and a brighter desk are three different findings.

![An unsuccessful illumination trial with a scripted fixture](docs/observation.png)

    make build
    make embodiments
    make experiment-browser
    EMBODIMENT=mock make experiment-terminal
    make compare IDS="1 2" FORMAT=md

Terminal commands include /evidence, /capabilities, /pause, /resume, /disconnect, /export and /stop. Use actual closed record IDs for comparisons. See docs/embodiment.md, docs/evidence.md and docs/research-protocols.md for the protocol, exports and replay.

### Official simulator as authority

    make simulator-setup
    make simulator
    make test-sdk
    make experiment-simulator

For the web version launch EMBODIMENT=autonomous-sdk-simulator make dev and check Experimental apparatus before starting. Select the SDK simulator explicitly if Browser is saved in preferences. Ask for a nod, light, a check of output state or presence. If you report a change on the desk it is recorded as your testimony. Neither simulator can verify the desk from the ring response. Stop the application and run make simulator-stop.

The native kit needs its own loopback port and private run directory. See docs/simulator.md and docs/capabilities.md for verified results. Text is the primary interface. Optional SDK speech, the aggregate brightness experiment and the physical setup are covered in docs/hardware-readiness.md, docs/hardware.md and docs/observation.md. No physical testing was performed.

### Public service

The intended public location is https://research.getmoist.dev/enlightenment/ . Set PROFILE_MODE=public and BASE_PATH=/enlightenment behind HTTPS. See docs/deployment.md for Caddy alongside Zola. The public server only allows browser experiments and isolates visitor records. Never expose local-research through a proxy. This repository does not deploy automatically.

## Development

The x86_64-linux flake requires Nix with flakes and nix-command enabled. It includes the Rust toolchain, C build tools, SQLite, Python 3.12, uv, Node and Chromium. See docs/compatibility.md for host caveats. Without Nix use a current stable Rust toolchain with Clippy and rustfmt, C compiler, CMake, Make, Node with npm, Python and Chromium. Only the SDK bridge needs uv. Set CHROME if chromium is not on PATH.

    make dev
    make test
    make check
    CAPTURE=1 make test-browser
    make release

Use separate terminals for the server and tests. Tests run on dedicated loopback ports with isolated data. CAPTURE updates the actual screenshots, including docs/mobile.png and docs/report.png. The local release is target/enlightenment.tar.gz. Extract it and run ./enlightenment from the extracted directory. No publication step.

Docker users can run docker compose up --build with current Buildx. With a legacy builder run docker build -t enlightenment-experiment . followed by docker compose up --no-build. Compose binds only to loopback and keeps records in its records volume. The container is the standalone browser application.

## Inference

For a local OpenAI-compatible chat completions server, set the full endpoint and the model name in your shell and use make dev. Example for Nushell, replacing local with a served identifier.

    $env.MIND_URL = 'http://127.0.0.1:8080/v1/chat/completions'
    $env.MIND_MODEL = 'local'
    make dev

Select the configured model under Experiment options. No endpoint auto-discovery. An external endpoint additionally requires HTTPS and ALLOW_REMOTE=yes. MIND_KEY is an optional bearer token. The endpoint receives the voice sample, affect, recent dialogue and observed results. Only use a trusted service. The rules demonstration takes over for a failed proposal with an entry on the record. The next turn retries. See .env.example for environment variables. Files containing secrets are never loaded automatically.

The model returns one short JSON proposal following templates/subject.txt. For external actions, a second request can choose between responses grounded in the actual result. Invalid selections use the recorded response. Recognition uses a deliberately narrow first-person form. Indirect phrasing can go unrecognized. No private reasoning is requested. The live endpoint transport is tested with a loopback fixture. Actual model quality varies.

## Records and configuration

Open Archive to filter and sort sessions, resume an unfinished file, replay a finished one or delete a local report. Results offer JSON snapshots, JSON Lines events, Markdown and standalone HTML transcripts. Exports contain participant text. Replay uses recorded outcomes with adjustable timing and requires neither a model nor an SDK. A newly generated conversation may differ. Researcher mode shows application state and event history under Instrumentation.

The default database is research.sqlite. Point DATABASE at another writable path for separate studies. Copy experiments/001.json and set EXPERIMENT to change the duration, profile samples, objective label and ordered ending conditions. Restart to load changes. Use a fresh database for new rule sets. The current scene, text rules and final performances are specific to desk lighting.

## Autonomous Lamp Hackathon

    make simulator-setup
    make simulator
    make bridge

For the legacy presentation-only condition, choose the SDK mirror explicitly in the briefing. Stop the app, then run make simulator-stop. See docs/simulator.md for supported commands, upstream native builds and observed results. Read docs/upstream.md and docs/hackathon.md before packaging. Full competition rules remain pending. No entry or device deployment is automated.

The Department of Applied Illumination is fictional. This independent project has no implied endorsement by Autonomous or an academic institution.

## Attribution and license

Original geometry and interface for ducks/enlightenment. Source rights are reserved pending a license selection. Local Newsreader, Public Sans and IBM Plex Mono files are distributed under SIL OFL 1.1 with notices under assets/fonts. PhysicalAI is an optional dependency from https://github.com/autonomous-ai/physical-ai and https://pypi.org/project/physical-ai-sdk/ . No manufacturer artwork is bundled.
