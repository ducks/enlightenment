# Receiving a Lamp · EXP–001

**Ready now.** Run nix develop, make setup, make simulator-setup, make build, make check. Python 3.12 with physical-ai-sdk 0.1.113rc15 is pinned. The tested workstation is x86_64 Linux with a Nix development shell. Native bundle tests used Linux x64. NixOS itself, macOS and Windows have no hardware verification here. No cloud account or model is required for the rules character.

**Implemented but unverified.** Local-only terminal adapter, registered target and live profile checks, one-user lock, named nod, momentary illumination, aggregate state queries, optional output and one-utterance speech input. Fixtures cover identity rejection and command semantics. No physical experiment has been performed.

**Requires physical hardware.** Complete these steps under operator supervision using docs/hardware.md.

1. Confirm compatible Lamp firmware, manufacturer power and clearance requirements, physical controls and privacy state. Finish initial setup in the official app. Prepare a trusted isolated network, a private workstation and a reserved device address.
2. Check the delivered owner instructions for developer access. Enable Connect SDK with permission. Verify the actual label, register a unique alias by IP, inspect bridge metadata and pin the session. Stop if the strict model or session checks fail.
3. Run hardware-doctor locally. Deliberately request capabilities and check body/mood, expression/state, light/request and available feedback. Check light/reached before expecting command confirmation. Establish whether a connection itself causes movement.
4. Start one terminal text experiment. Request a nod, observe it yourself and check the returned status. Request light and compare what was visible with what was recorded. Report actual desk changes separately as testimony. Confirm the report does not credit unsupported observations.
5. Rehearse interruption, connection loss, safe recovery and orderly exit. Application stop is never a guaranteed hardware stop. Verify release of short claims and no reissue after restart. Disable SDK access when done.
6. Only after text trials, evaluate permitted presence, luma or voice separately. Check for duplicate native replies and self-transcription. Use /listen then /send only with consent. Compare completed records manually. No repeated physical scripts.

**Requires upstream clarification.** Which shipping models expose robot_kind=lamp and a stable authenticated identity? Is there a supported exclusive conversation lease, a scoped abort for movement or speech, or a per-client permission mechanism? Are the ring acknowledgement and privacy/luma topics available on shipping firmware? Which kit version is required for judging?

**Optional external services.** A configured inference server may require credentials. The official native agent and real voice can require separate provider or relay credentials. Keep them outside the project. Text operation needs neither.
