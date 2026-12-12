# Milestone 0.8.1 — Preflight Hardening & First Vendor Monitor RX Experiment

## Background

Continue from commit:

`eb5f998a964bf7fb3ca8b1f6e0cb58a7ab14383a`

The vendor monitor activation ABI has been statically reconstructed.

The Rust implementation, ARMv7 deployment, KUAL integration, and read-only preflight have been completed.

The first active vendor monitor experiment has not yet been executed.

The previous preflight identified incompatible wireless configurations between the Kindle PW6 and the MacBook.

## Objective

Perform the first controlled activation of the existing vendor monitor implementation on Kindle PW6 and determine whether it provides actual raw 802.11 reception with Radiotap metadata.

Do not expand the project beyond this objective.

## Scope

- Built-in PW6 Wi-Fi hardware.
- Stock `wlan_drv_gen4m` driver.
- Recovered WEXT private command ABI.
- Existing Rust diagnostic implementation.
- Existing Nix development environment.
- Existing `mtp-rs` deployment and retrieval workflow.
- Existing KUAL launcher.
- Existing local root terminal.

## Phase 1 — Review Existing Implementation

Inspect the current repository, implementation, research documents, and experiment artifacts.

Reuse completed work.

Review the following potential weaknesses:

### Channel width validation

Investigate whether `safe_for()` accepts an unknown channel width.

An unknown width must not be silently treated as a verified 20 MHz configuration.

Determine whether the actual target channel width can be obtained through existing read-only interfaces.

If it cannot be established, report the limitation explicitly.

### Error classification

Review `rejected_before_change` and all associated errno classifications.

Determine whether an error can be returned after:

- Changing the host monitor flag.
- Scheduling monitor interface registration.
- Submitting the firmware command.
- Partially modifying driver state.

Do not assume that `ENOMEM`, `EINVAL`, or another errno guarantees that no state change occurred.

Classify uncertain outcomes as potentially state-changing.

### Driver identity

Strengthen the existing driver identity guard.

Where technically practical, verify:

- Kindle firmware version.
- Kernel version.
- Module `srcversion`.
- SHA-256 of the installed driver binary.

Compare the installed driver against the exact binary used during ABI reconstruction.

Do not rely exclusively on a matching module name.

### Deferred interface registration

Review the existing three-second monitor interface discovery window.

Determine whether the driver's asynchronous workqueue behavior justifies a different bounded observation window.

Record timestamps for:

- IOCTL invocation.
- IOCTL completion.
- First monitor netdev appearance.
- Monitor netdev readiness.
- Deactivation.
- Monitor netdev removal.

Do not introduce unlimited waiting or automatic repeated activation.

### Recovery marker

Review persistent recovery marker behavior for:

- Successful completion.
- Rejected activation.
- Partial activation.
- Child process timeout.
- Unkillable IOCTL process.
- Probe interruption.
- Unexpected process termination.
- Device restart.
- Failed deactivation.

An unresolved recovery marker must prevent subsequent activation attempts.

Do not clear it automatically without sufficient evidence of restored state.

## Phase 2 — Target ABI Verification

Verify that the existing ARMv7 executable runs correctly on PW6.

Perform read-only validation of:

- Target architecture.
- Pointer width.
- IOCTL request structure layout.
- Driver fingerprint.
- Target interface identity.
- Recovered command serialization.
- Runtime privileges.
- Available packet socket interfaces.

Execute the existing dry-run functionality on the actual Kindle if this has not already been verified.

Confirm that dry-run execution does not issue active wireless commands.

Use the existing MTP/KUAL workflow.

## Phase 3 — Wireless Test Environment

Determine the current wireless configuration of both owned test devices:

- Kindle PW6.
- MacBook.

Collect:

- Primary channel.
- Frequency.
- Channel width.
- Regulatory domain.
- Association state.
- Relevant interface information.

The first experiment must use a known, regulatory-permitted 20 MHz channel shared by both devices.

Prefer channel 36 if it is permitted and available.

Alternatively, select another supported channel based on the actual environment.

Do not assume that being connected to the same LAN implies matching radio parameters.

Do not introduce new deployment infrastructure.

Do not modify router configuration automatically.

If manual router configuration is necessary, provide the exact required configuration and stop at the preparation boundary.

Do not extend the probe to support wider channels merely to accommodate the current network configuration.

## Phase 4 — Establish Baseline

Before monitor activation, collect:

- Network interfaces.
- Interface hardware types.
- IPv4 and IPv6 addresses.
- Routing tables.
- Regulatory information.
- Association status.
- Current channel information.
- Existing driver-related kernel messages.
- Managed Wi-Fi connectivity.
- Existing monitor interfaces.
- Recovery marker state.

Verify that no experimental monitor interface is already present.

Verify that the local recovery terminal remains available independently of Wi-Fi connectivity.

Record the baseline using the existing sanitized evidence format.

## Phase 5 — Experiment Readiness Report

Before any active operation, produce a concise readiness report containing:

- Exact target driver identity.
- Exact proposed activation and deactivation requests.
- Current wireless configuration.
- ABI validation results.
- Known driver lifecycle risks.
- Recovery procedure.
- Expected interface changes.
- Remaining uncertainties.
- Explicit GO or BLOCKED readiness decision.

Require explicit user approval before executing the active experiment.

Static analysis cannot guarantee recovery from firmware failures or kernel crashes. Report this residual risk rather than claiming guaranteed safety.

## Phase 6 — Single Activation Experiment

Execute only after explicit approval and successful preflight.

Perform exactly one vendor monitor activation attempt.

Do not automatically retry.

Record:

- Activation request.
- Invocation timestamp.
- IOCTL return value.
- Exact errno, if present.
- Returned response data.
- Elapsed execution time.
- Observed interface changes.
- Relevant driver messages.

Observe whether a monitor network device appears.

Discover the actual interface name dynamically.

Do not assume `radiotap0`.

Verify its hardware type and relationship to the existing driver.

Treat IOCTL success, netdev registration, and radio functionality as separate observations.

If activation times out or leaves an uncertain state, follow the existing recovery procedure.

Do not submit additional speculative commands.

## Phase 7 — Bounded Passive RX Verification

Proceed only if the expected monitor interface becomes available.

Open an appropriate packet socket against the discovered interface.

Use a bounded capture window.

Observe traffic generated by owned test equipment.

Collect metadata only:

- Frame count.
- 802.11 frame type and subtype.
- Radiotap header presence.
- Radiotap header validity.
- Channel information.
- Signal strength, if present.
- TSFT presence.
- TSFT progression.
- Frame length.
- Whether frames match the owned test transmitter.

Do not persist frame payloads.

Do not capture unrelated network traffic beyond what is necessary to identify and discard it.

Where possible, generate ordinary traffic from the owned MacBook to distinguish actual radio reception from interface registration alone.

Verify management and data frame reception independently.

Do not perform:

- Frame injection.
- Channel hopping.
- Active AWDL discovery.
- Firmware command experiments.
- AirDrop protocol exchanges.

A registered monitor interface without received frames is not sufficient evidence of working monitor RX.

## Phase 8 — Deactivation and Recovery

Execute the recovered deactivation operation according to the existing recovery procedure.

Record:

- Deactivation request.
- Return value.
- Exact errno, if present.
- Completion time.
- Monitor interface disappearance.
- Driver messages.
- Final interface state.
- Managed Wi-Fi association.
- Network connectivity.

Compare final state against the baseline.

Account for expected changes such as normal address lifetime progression.

Verify actual network functionality rather than relying exclusively on matching interface snapshots.

If recovery cannot be confirmed:

- Preserve the recovery marker.
- Stop further experiments.
- Preserve all available evidence.
- Report the remaining recovery requirements.

Do not claim full restoration if only interface removal was observed.

## Phase 9 — Evidence Retrieval

Use the existing `mtp-rs` tooling to retrieve experiment artifacts.

Verify binary and report integrity using established repository conventions.

Preserve:

- Structured experiment report.
- Sanitized before and after snapshots.
- IOCTL results.
- Monitor interface observations.
- Frame metadata summary.
- Timing measurements.
- Relevant sanitized kernel messages.
- Recovery outcome.

Do not commit proprietary driver binaries, sensitive identifiers, or raw packet payloads.

## Phase 10 — Update Research Documents

Update the existing feasibility report and capability matrix.

Create or update:

`docs/research/pw6-vendor-monitor-rx-results.md`

Use separate classifications for:

| Capability | Result | Evidence |
| --- | --- | --- |
| Vendor activation ABI | | |
| IOCTL acceptance | | |
| Monitor netdev registration | | |
| Radiotap interface type | | |
| Raw management RX | | |
| Raw data RX | | |
| Valid Radiotap metadata | | |
| TSFT presence | | |
| TSFT progression | | |
| Vendor deactivation | | |
| Monitor netdev removal | | |
| Managed Wi-Fi restoration | | |
| Recovery marker resolution | | |

Distinguish between static evidence, runtime observation, and independently verified functionality.

## Decision Gates

### VENDOR_MONITOR_RX_VERIFIED

Use when:

- The recovered activation request succeeds.
- A monitor interface appears.
- Actual raw 802.11 frames are received.
- Valid Radiotap metadata is observed.
- Management and data reception are demonstrated.
- Deactivation succeeds.
- Original managed Wi-Fi functionality is restored.

Proceed to planning Milestone 0.9.

### VENDOR_MONITOR_PARTIALLY_VERIFIED

Use when monitor activation or raw reception works, but one or more required capabilities remain unverified.

Examples:

- Monitor interface exists but no matching frames are received.
- Management frames are received but data frames are absent.
- Radiotap metadata is incomplete.
- TSFT is missing or unresolved.
- Recovery cannot be fully confirmed.

Identify the smallest justified follow-up experiment.

### VENDOR_ACTIVATION_REJECTED

Use when the recovered invocation is rejected and evidence establishes that the expected activation did not occur.

Document the exact rejection condition.

Do not infer that the physical radio lacks monitor functionality.

### DRIVER_STATE_UNCERTAIN

Use when:

- The IOCTL times out.
- Activation appears partial.
- Driver state cannot be established.
- Deactivation fails.
- Managed connectivity cannot be restored.

Stop active experimentation.

### BLOCKED_BY_TEST_ENVIRONMENT

Use when a required precondition cannot be established, including:

- Unknown channel width.
- Incompatible wireless configuration.
- Driver fingerprint mismatch.
- Missing privileges.
- Unresolved recovery marker.
- Missing explicit approval.

Do not misclassify environmental limitations as unsupported hardware.

## Out of Scope

- Raw frame transmission.
- AWDL implementation.
- Channel hopping.
- AirDrop application-layer implementation.
- Kernel modifications.
- Additional kernel modules.
- Wi-Fi firmware modifications.
- Driver replacement.
- USBNetwork.
- USB configuration changes.
- SSH infrastructure.
- External wireless adapters.
- Alternative file transfer protocols.

## Definition of Done

Milestone 0.8.1 is complete when:

- Existing implementation weaknesses have been reviewed.
- Necessary preflight corrections have been implemented and tested.
- Target ABI validation has been completed.
- The wireless test environment has been verified.
- One explicitly approved activation experiment has produced observable results, or a specific blocker has been documented.
- Recovery status has been established.
- Experiment evidence has been retrieved and documented.
- The feasibility decision reflects actual PW6 runtime behavior.

## Execution Strategy

Begin with implementation review and read-only validation.

Avoid unnecessary refactoring.

Do not repeat completed reverse-engineering work.

Stop at the active experiment approval boundary.

Do not begin Milestone 0.9 automatically.

The primary research objective remains native Apple AirDrop interoperability using the built-in PW6 wireless hardware.
