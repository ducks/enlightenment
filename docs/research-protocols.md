# MR-EXP-001-A · Comparative Embodiment Study

Moist Research / Department of Applied Illumination

experiments/protocols/MR-EXP-001-A.json declares the standard profile, duration, revision, optional prompts and conditions A browser, B SDK, C native, D physical. Mock is a calibration fixture outside the four conditions. No raw audio or images are part of this protocol.

    make build
    target/debug/enlightenment run --embodiment browser --script
    target/debug/enlightenment run --embodiment mock --script
    target/debug/enlightenment run --embodiment autonomous-sdk-simulator --script
    target/debug/enlightenment compare 1 2 --format json
    make compare IDS="1 2" FORMAT=csv
    make compare IDS="1 2" FORMAT=md
    make compare IDS="1 2" FORMAT=html > comparison.html
    make export ID=1
    target/debug/enlightenment replay 1

Use actual IDs from your own database. Scripts end open records as Abandoned when input runs out. They do not guarantee recognition. Use the same instructions manually for physical sessions. The runner refuses scripted and piped physical operation. Leave MIND_URL unset for deterministic runs. Otherwise hold model deployment, sampling defaults and version fixed outside the app. Exact provider temperature and model weights cannot be verified. Check provider fallback events and capability differences before interpreting aggregates.

Compare only closed records. Metrics use milliseconds of active time for milestones, wall duration for latency totals, and null for unobserved milestones. The initial greeting and final statements count as subject lines. Action totals include observation requests and synthetic performance beats. Observations count completed reports with readings. Evidence counters count distinct attributed facts. Alternative hypotheses exclude compatible robot membership. The first illumination hypothesis is approximated by first relevant testimony or light evidence. A hypothesis is distinct from a subsequent classification and recognition. Legacy records lack some telemetry. Zero recorded outcomes there means missing instrumentation.

These are exploratory descriptions of an authored performance. They measure neither subjective awareness nor model belief. Exports can contain participant text. Review before sharing.
