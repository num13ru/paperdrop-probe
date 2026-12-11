# Milestone 0.5 — Monitor Mode Feasibility

## Objective

Determine whether the stock Kindle PW6 Wi-Fi driver supports temporary monitor interfaces despite not advertising monitor mode through nl80211.

## Scope

- Primary research scope: built-in Wi-Fi hardware, driver capabilities, and AWDL feasibility.
- Deployment: existing `mtp-rs` tooling.
- Execution: existing KUAL integration.
- Evidence collection: MTP readback.
- Implementation: Rust, using the existing project toolchain.

## Experiment

Extend the existing `paperdrop-probe` with an explicitly invoked active monitor-mode test.

1. Record baseline network state.
2. Attempt to create a temporary monitor interface.
3. Record exact kernel and driver responses.
4. If successful, activate the interface and attempt bounded raw frame reception.
5. Inspect Radiotap and timing metadata.
6. Remove the temporary interface.
7. Verify restoration of the original network state.
8. Persist the experiment report locally for MTP retrieval.

## Safety and Reliability

- Do not depend on Wi-Fi for deployment, execution, or report retrieval.
- Implement bounded execution and best-effort cleanup on errors.
- Assess recovery limitations if the process or driver becomes unresponsive.
- Preserve the existing managed interface.
- Do not perform persistent network configuration changes.
- Require explicit approval before running the active experiment.
- Stop on unexpected driver behavior.

## Out of Scope

- USBNetwork.
- USB configuration changes.
- SSH infrastructure.
- Additional jailbreak extensions.
- External wireless adapters.
- Kernel or firmware modifications.
- Frame injection.
- Alternative file transfer protocols.
- AirDrop application-layer implementation.

## Deliverables

- Extended diagnostic probe.
- KUAL experiment launcher using the existing deployment workflow.
- Sanitized experiment report.
- Updated capability matrix.
- Updated feasibility decision.

If monitor interface creation fails, record the exact error and investigate the stock driver implementation.

Do not expand the infrastructure scope or begin Milestone 1.
