# Milestone 0.7 — Vendor Monitor Activation ABI

## Background

Milestone 0.5 established that the standard nl80211 monitor-interface creation path is unsupported on Kindle PW6.

Milestone 0.6 identified compiled vendor monitor functionality in the installed `wlan_drv_gen4m` driver, including:

- Private driver command handling.
- Monitor configuration handlers.
- Monitor RX processing.
- Radiotap generation.
- RX descriptor timestamp processing.
- Firmware command submission.
- Monitor network device implementation.

The current candidate invocation chain is:

```text
Userspace
    |
    v
wlanDoIOCTL
    |
    v
priv_support_driver_cmd
    |
    v
priv_driver_cmds
    |
    v
priv_driver_set_monitor
    |
    v
wlanoidSetMonitor
    |
    v
wlanSendSetQueryCmd
    |
    v
Radio firmware
```

The existence of this chain is promising but does not establish runtime functionality.

## Objective

Recover and validate the userspace-facing ABI required to activate, configure, and deactivate the existing vendor monitor implementation on Kindle PW6.

Produce a target-specific invocation contract suitable for a subsequent controlled hardware experiment.

Vendor documentation is not a prerequisite. A reverse-engineered interface is acceptable when supported by sufficient target-specific evidence.

## Target Environment

- Kindle PW6.
- Firmware 5.17.1.0.4.
- Installed `wlan_drv_gen4m`.
- Existing managed `wlan0`.
- Static ARMv7 Rust executable.
- Existing Nix development environment.
- Existing `mtp-rs` deployment and retrieval workflow.
- Existing KUAL launcher.
- Existing local root terminal.

The exact wireless chipset remains subject to verification.

## Existing Evidence

Review all previous research documents and artifacts, particularly:

- `docs/research/pw6-hardware-inventory.md`
- `docs/research/pw6-installed-wireless-driver.md`
- `docs/research/pw6-vendor-wireless-capabilities.md`
- `docs/research/pw6-vendor-wireless-references.md`
- Milestone 0.5 experiment results.
- Milestone 0.6 binary analysis results.
- Previously collected module binaries and kernel symbols.

Reuse existing evidence rather than repeating completed investigations.

## Constraints

- Primary scope: built-in PW6 Wi-Fi hardware and driver.
- Preserve the installed kernel and wireless firmware.
- Do not replace or reload the wireless driver.
- Do not modify the Kindle root filesystem.
- Do not modify persistent wireless configuration.
- Do not introduce additional deployment infrastructure.
- Do not load experimental kernel modules.
- Do not invoke firmware commands directly.
- Do not perform speculative IOCTL calls.
- Do not perform command fuzzing on the live Kindle.
- Do not activate monitor mode during this milestone.
- Do not perform frame injection.
- Do not assume ABI compatibility with other MediaTek devices.
- Require explicit approval for subsequent active experiments.

Offline reverse engineering of the installed driver is within scope.

## Phase 0.7.1 — Evidence and Binary Provenance

Identify the exact driver binary used in previous analysis.

Record:

- SHA-256 checksum.
- ELF architecture.
- Endianness.
- ARM instruction set and Thumb usage.
- Kernel module metadata.
- Available symbols.
- Relocation information.
- Compiler metadata, where available.
- Correspondence between collected kernel symbols and the analyzed binary.

Determine whether the available source trees correspond to the installed implementation.

Classify reference sources by confidence:

- Exact target source.
- Closely related implementation.
- Structurally similar implementation.
- Unverified reference.

Do not infer exact ABI layouts from related source trees alone.

## Phase 0.7.2 — IOCTL Entry Point Reconstruction

Analyze the installed implementation of:

- `wlanDoIOCTL`
- `priv_support_driver_cmd`
- `priv_driver_cmds`
- Relevant network device operations.

Recover:

- Supported IOCTL request identifiers.
- Dispatch conditions.
- Expected network interface.
- Required privileges.
- Interface state requirements.
- Expected userspace request structure.
- Buffer pointer handling.
- Input and output buffer lengths.
- Kernel-to-userspace copy behavior.
- Userspace-to-kernel copy behavior.
- Alignment and padding.
- Error handling.
- Return value semantics.

Determine whether the driver uses:

- Wireless Extensions private IOCTL.
- Android private driver command conventions.
- `SIOCDEVPRIVATE`-based commands.
- Another vendor-specific mechanism.

These are candidate mechanisms, not assumptions.

Pay particular attention to the distinction between the 32-bit target userspace ABI and the development host ABI.

### Deliverable

A verified or explicitly qualified IOCTL entry-point description.

## Phase 0.7.3 — Private Command Parser Reconstruction

Analyze the command dispatch logic inside `priv_driver_cmds`.

Determine:

- Exact monitor-related command identifiers.
- Command matching behavior.
- Case sensitivity.
- Tokenization rules.
- Argument separators.
- Number of accepted arguments.
- Numeric argument parsing.
- Accepted numeric bases.
- Default values.
- Range validation.
- Missing argument handling.
- Unknown command handling.
- Response format.
- Error propagation.

Identify the exact relationship between the command parser and `priv_driver_set_monitor`.

Do not copy command syntax from another MediaTek device without verifying it against the installed PW6 binary.

### Deliverable

A target-specific command grammar with supporting disassembly and cross-references.

## Phase 0.7.4 — Monitor Configuration Structure

Analyze:

- `priv_driver_set_monitor`
- `wlanoidSetMonitor`
- Their callers and callees.
- Relevant configuration structures.
- Firmware command construction.

Recover the monitor configuration fields where evidence permits.

Potential fields include:

- Enable or disable state.
- Primary channel.
- Frequency band.
- Channel width.
- Secondary channel offset.
- Center frequency or center channel.
- Receive filtering.
- Reserved fields.

For every field, record:

- Offset.
- Width.
- Signedness.
- Accepted values.
- Default value.
- Validation rules.
- Source of evidence.
- Confidence level.

Distinguish between:

- Userspace command arguments.
- Driver-internal configuration structures.
- Firmware-facing command payloads.

Do not assume these structures have identical layouts.

Investigate firmware command submission and completion behavior through static analysis only.

### Deliverable

A reconstructed monitor configuration contract with unresolved fields explicitly identified.

## Phase 0.7.5 — Monitor Interface Lifecycle

Analyze how the driver creates, registers, configures, and removes its monitor network device.

Determine:

- Whether monitor activation creates a separate netdev.
- Expected interface naming.
- Network device hardware type.
- RX delivery mechanism.
- Network device operations.
- Interface registration conditions.
- Relationship to the existing `wlan0`.
- Whether managed connectivity is expected to remain available.
- Activation failure behavior.
- Duplicate activation behavior.
- Deactivation behavior.
- Resource cleanup behavior.

Trace the relationship between the monitor configuration handler and the monitor RX path.

Do not assume that PW6 creates `radiotap0` merely because another Gen4m device does.

Identify whether the monitor interface is registered synchronously or through deferred processing.

### Deliverable

A monitor lifecycle description and state transition diagram.

## Phase 0.7.6 — Deactivation and Recovery Contract

Recover the reverse operation before proposing activation.

Determine:

- Exact deactivation command.
- Required arguments.
- Expected response.
- Monitor interface removal behavior.
- Whether firmware state is explicitly restored.
- Whether the original channel configuration is restored.
- Whether activation and deactivation are idempotent.
- Potential partially initialized states.
- Behavior when firmware command submission fails.
- Behavior when command completion times out.

Identify failure conditions in which userspace cannot guarantee recovery.

Document whether a normal device restart is expected to clear temporary monitor state, while distinguishing verified behavior from assumptions.

A successful activation mechanism without an understood deactivation mechanism is insufficient for the next milestone.

## Phase 0.7.7 — Cross-Reference Validation

Compare the recovered PW6 ABI against related MediaTek implementations.

Use the reference implementations already identified during Milestone 0.6.

For each relevant function or structure, compare:

- Function signatures.
- Dispatch logic.
- Constants.
- Argument parsing.
- Structure layout.
- Firmware command construction.
- Monitor interface lifecycle.
- Error handling.

Record meaningful similarities and differences.

Do not require identical function names.

Do not treat matching function names as proof of matching behavior.

Resolve contradictions in favor of evidence from the installed PW6 binary.

## Phase 0.7.8 — Rust ABI Representation

Extend the existing `paperdrop-probe` codebase with an offline representation of the recovered ABI.

Follow existing project conventions.

The implementation should provide:

- Target-specific constants.
- Explicit request structure layouts.
- Monitor configuration types.
- Argument validation.
- Request serialization.
- Response parsing.
- Error classification.
- Human-readable descriptions of intended operations.

Use `#[repr(C)]` where required by the recovered C ABI.

Add compile-time or test-time assertions for:

- Structure sizes.
- Field offsets.
- Alignment.
- Pointer width.
- Integer widths.

Account explicitly for ARMv7 and 32-bit pointer representation.

The implementation must not submit active monitor commands to the Kindle during this milestone.

Prefer separating request construction from request execution so that the ABI implementation can be tested independently.

Provide a dry-run diagnostic mode that displays the intended operation without invoking the driver.

Do not expose a generic arbitrary IOCTL or firmware command execution interface.

## Phase 0.7.9 — Offline Validation

Add tests covering:

- Valid request construction.
- Invalid arguments.
- Buffer size constraints.
- Structure layout.
- Boundary values.
- Integer conversions.
- Response decoding.
- Error handling.
- Activation request construction.
- Deactivation request construction.

Where practical, use fixtures derived from verified source code or target disassembly.

Perform host-side testing and ARMv7 cross-compilation.

Verify the produced binary using the existing deployment and integrity-checking conventions.

Target-side execution, if required, must remain limited to read-only diagnostics and dry-run request generation.

## Phase 0.7.10 — ABI Evidence Matrix

Create:

`docs/research/pw6-vendor-monitor-abi.md`

Include an evidence matrix:

| ABI element | Recovered value | Evidence | Confidence | Runtime verified |
| --- | --- | --- | --- | --- |
| IOCTL request identifier | | | | |
| Request structure | | | | |
| Buffer layout | | | | |
| Target interface | | | | |
| Command identifier | | | | |
| Activation arguments | | | | |
| Deactivation arguments | | | | |
| Channel encoding | | | | |
| Bandwidth encoding | | | | |
| Driver configuration layout | | | | |
| Firmware command identifier | | | | |
| Monitor netdev lifecycle | | | | |
| Firmware completion semantics | | | | |
| Error propagation | | | | |
| Recovery behavior | | | | |

Use the following evidence classifications:

- `TARGET_STATIC_CONFIRMED`
- `TARGET_STATIC_INFERRED`
- `REFERENCE_CORROBORATED`
- `REFERENCE_ONLY`
- `UNRESOLVED`
- `CONTRADICTED`
- `RUNTIME_VERIFIED`

Do not classify static analysis results as runtime verification.

Every confirmed ABI element must be traceable to target-specific evidence.

## Phase 0.7.11 — Controlled Experiment Proposal

Prepare, but do not execute, the next milestone:

**Milestone 0.8 — Vendor Monitor RX Verification**

The proposed experiment must specify:

- Required preconditions.
- Exact recovered activation request.
- Exact recovered deactivation request.
- Regulatory-permitted channel selection.
- Expected driver response.
- Expected network interface changes.
- Expected firmware completion behavior.
- Bounded capture duration.
- Owned transmitter requirements.
- Radiotap verification criteria.
- Network state comparison.
- Cleanup procedure.
- Failure handling.
- Recovery limitations.

Use the existing Rust probe, KUAL launcher, local terminal, and MTP retrieval workflow.

The experiment should attempt only the minimum operation necessary to verify the reconstructed ABI and monitor RX functionality.

Do not combine monitor activation with channel hopping, frame injection, or AWDL implementation.

## Decision Gates

### ABI_READY_FOR_CONTROLLED_TEST

Use this classification when:

- The userspace entry point is identified.
- The request identifier and structure are recovered.
- The command syntax is recovered.
- Required activation arguments are understood.
- A corresponding deactivation operation is identified.
- Important side effects and failure conditions are documented.
- Offline ABI validation passes.
- No unresolved field prevents constructing a justified activation request.

Proceed only to an explicit approval boundary for Milestone 0.8.

### ABI_PARTIALLY_RECOVERED

Use this classification when a plausible invocation path exists but essential arguments, structure layouts, lifecycle behavior, or deactivation semantics remain unresolved.

Continue targeted static analysis.

Do not perform speculative runtime experiments.

### ABI_PATH_UNAVAILABLE

Use this classification when target-specific evidence establishes that the discovered monitor implementation cannot be reached through the investigated stock userspace entry points.

Document the exact limiting condition.

This is not a hardware-level NO-GO for native AirDrop.

### INCONCLUSIVE

Use this classification when available binaries, symbols, or reference sources are insufficient to recover the ABI.

Document the missing evidence and possible acquisition methods.

## Deliverables

- Exact driver binary provenance.
- IOCTL entry-point reconstruction.
- Private command grammar.
- Monitor configuration structure reconstruction.
- Monitor interface lifecycle diagram.
- Activation and deactivation contract.
- Target-specific ABI evidence matrix.
- Offline Rust ABI implementation.
- ABI validation tests.
- Dry-run diagnostic functionality.
- Proposed Milestone 0.8 experiment.
- Updated feasibility report.

## Out of Scope

- Live monitor activation.
- Wireless packet capture experiments.
- Frame injection.
- Channel hopping experiments.
- Driver replacement.
- Kernel module development.
- Firmware modification.
- USBNetwork.
- USB configuration changes.
- SSH infrastructure.
- External wireless adapters.
- Alternative file transfer protocols.
- AirDrop bridges.
- AWDL protocol implementation.
- AirDrop application-layer implementation.

## Definition of Done

Milestone 0.7 is complete when the available evidence supports a defensible decision about whether the stock PW6 vendor monitor implementation can be invoked through a reconstructed userspace ABI.

A successful milestone produces a justified activation and deactivation contract, not merely a list of promising driver functions.

The project remains focused on native Apple AirDrop interoperability using the built-in PW6 wireless hardware.

Do not begin Milestone 0.8 without explicit approval.
