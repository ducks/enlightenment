# Field instructions

Use make setup and make doctor inside nix develop. Start with make demo for the offline experience or make dev for configured integrations. Run make format and make check. Use CAPTURE=1 make test-browser for visual changes and inspect the resulting files in docs. Keep tests independent of credentials. Use git merge --no-ff for merges.

- src/game.rs owns time, phases, provenance, hypotheses and endings. Test with injected elapsed milliseconds in src/tests.rs. The model never decides success. Keep all authoritative state out of prompts.
- src/body.rs owns presets and the synthetic scene. src/embodiment.rs dispatches typed reports from one immutable authority. For a new embodiment provide capability checks and typed outcomes. Keep device transport outside the engine. Test rejection, interruption and missing capabilities. Never infer successful physical observations from rendered motion.
- src/mind.rs defines Mind. Add a provider behind propose, trim context to public dialogue and observations, validate proposals, bound request size and time, and test failure and recovery in tests/integration.py. No hidden reasoning, keys, event labels or answer metadata in context.
- src/main.rs owns HTTP, SSE, session clocks and SQLite. Replay must consume stored events with no fresh inference or device calls.
- Add an ending to experiments/001.json in priority order. Use existing fact identifiers where possible. Test collisions, impossible shortcuts, timeout and the actual final line. Keep secret endings out of player navigation.
- Start a new experiment by copying the definition, selecting it with EXPERIMENT and isolating its DATABASE. Provide a new demo vocabulary and scene if the physical premise changes. Do not pass the definition to a model.
- templates and assets use paper, institutional green, restrained typography, simple controls and deliberate motion. Verify keyboard access and reduced motion. The subject is earnest, curious and precise. Give it short, defensible statements. Let a change in posture carry a pause.
- bridge/autonomous is optional. Pin changes with uv, review the upstream release, run make simulator-setup, make simulator and TEST_SDK=1 make test-integration, then make simulator-stop. Record versions and separate measured results from documented possibilities. Preserve upstream identity, limits, grants and arbitration. Physical access is interactive terminal only with explicit enablement and identity pinning. Never discover devices, connect automatically, deploy or submit. Never put real credentials, addresses or sessions in tests.


- Use make check for Rust, provider, fixture, bridge, replay, root and public-prefix browser tests. Use make test-sdk only with the isolated simulator running. Keep the optional native port and bus directory separate. Update docs/capabilities.md and docs/hardware-readiness.md with measured results.
- Keep the public profile browser-only and scope all archive, read, SSE, write and delete paths by owner. Never serve local-research through the public reverse proxy.
- src/terminal.rs shares submit and the engine with HTTP. src/study.rs is read-only. A replay or comparison must never instantiate an apparatus. Keep physical scripts disabled and never treat process cancellation as confirmed device stop.
