# Milestone 0.8.2 — RX Coverage & Filtering Investigation

## Background

Continue from commit:

`b255fff62d0956bea5a4d862e06105246257ac1e`

Milestone 0.8.1 demonstrated successful vendor monitor activation on Kindle PW6 using the stock `wlan_drv_gen4m` driver.

The first active experiment established:

- Successful vendor monitor activation.
- Dynamic registration of `radiotap0`.
- Actual raw 802.11 frame reception.
- Valid Radiotap headers.
- Observed TSFT progression.
- Successful vendor monitor deactivation.
- Restoration of managed Wi-Fi functionality.

The experiment received 152 data-type frames during a 20.028-second capture window.

The retained detailed samples contained Null Data frames. The complete subtype distribution remains unknown.

Management frame reception and payload-bearing data frame reception remain inconclusive.

Do not interpret the limited sample set as evidence that the hardware supports only Null Data reception.

## Objective

Determine the actual RX coverage of the stock PW6 vendor monitor implementation.

Identify whether missing frame categories result from:

1. Test traffic characteristics.
2. Userspace collector filtering.
3. Incorrect frame parsing or classification.
4. Linux driver RX filtering.
5. Radio firmware filtering.
6. Hardware limitations.

Establish whether the existing vendor monitor implementation can receive the frame categories required by AWDL.

## Research Environment

### Target

- Kindle PW6.
- Firmware 5.17.1.0.4.
- Stock `wlan_drv_gen4m`.
- Reconstructed and runtime-tested WEXT monitor activation ABI.
- Existing ARMv7 Rust probe.
- Existing KUAL launcher.
- Existing `mtp-rs` deployment and retrieval workflow.

### Host

- Apple Silicon MacBook.
- Existing Rust and Nix development environment.
- Wi-Fi interface connected to PaperDrop-Lab.

### Laboratory Access Point

- Xiaomi Mi Router 4C.
- OpenWrt.
- Dedicated SSID: `PaperDrop-Lab`.
- LAN: `192.168.50.0/24`.
- Gateway: `192.168.50.1`.
- Channel 6.
- Frequency: 2437 MHz.
- Channel width: HT20.
- WPA2-PSK with CCMP, subject to current configuration verification.

Treat the OpenWrt router as controlled test equipment, not merely network infrastructure.

## Constraints

- Preserve the successful vendor monitor activation and deactivation implementation.
- Reuse existing safety guards and recovery procedures.
- Do not repeat completed ABI reconstruction.
- Do not modify the Kindle kernel.
- Do not replace or reload the Kindle wireless driver.
- Do not modify radio firmware.
- Do not invoke undocumented firmware commands.
- Do not perform raw frame injection.
- Do not perform disruptive wireless operations.
- Restrict experiments to owned equipment and controlled traffic.
- Do not persist unrelated wireless traffic or packet payloads.
- Do not introduce USBNetwork or additional Kindle deployment infrastructure.
- Require explicit approval for each active monitor session.
- Do not automatically retry failed activation.
- Do not begin AWDL implementation.

## Phase 0.8.2.1 — Previous Experiment Audit

Inspect the complete Milestone 0.8.1 implementation and available artifacts.

Determine:

- Which packet socket configuration was used.
- Which frame categories reached the collector.
- At which stage transmitter filtering occurred.
- How the transmitter address was extracted.
- Whether frame type and subtype were decoded correctly.
- Whether truncated or malformed frames were discarded.
- Whether control frames were supported by the parser.
- Whether Radiotap parsing failures caused frame rejection.
- Whether only the first eight samples were retained.
- Whether the remaining frames can be classified from existing artifacts.

Do not infer unavailable subtype information.

Identify limitations in the previous measurement methodology separately from limitations in the wireless driver.

### Deliverable

A concise audit of the first experiment and its measurement limitations.

## Phase 0.8.2.2 — IEEE 802.11 Frame Classification

Review and extend the existing Rust frame parser.

Support correct classification of:

### Management frames

- Beacon.
- Probe Request.
- Probe Response.
- Authentication.
- Association Request.
- Association Response.
- Action.
- Other management subtypes.

### Data frames

- Data.
- Null Data.
- QoS Data.
- QoS Null.
- Other data subtypes.

### Control frames

- ACK.
- RTS.
- CTS.
- Block ACK.
- Block ACK Request.
- Other supported control subtypes.

Account for:

- Variable header lengths.
- To DS and From DS flags.
- Three-address and four-address layouts.
- QoS Control fields.
- Protected frame flag.
- Truncated headers.
- Control frames without a transmitter address.
- Unsupported or malformed frames.

Distinguish transmitter, receiver, source, destination, and BSSID addresses.

Do not assume that every frame category uses the same address layout.

Identify payload-bearing data subtypes without attempting to decrypt protected traffic.

Distinguish a payload-capable subtype from independently verified payload presence.

### Validation

Add unit tests using synthetic headers and existing legally obtained fixtures.

Cover valid, truncated, malformed, protected, and unsupported frames.

Avoid replacing the existing parser if targeted improvements are sufficient.

## Phase 0.8.2.3 — Complete RX Accounting

Replace sample-based conclusions with complete capture statistics.

Maintain counters for every observed packet.

Collect:

- Total packets received from the monitor socket.
- Valid Radiotap headers.
- Invalid Radiotap headers.
- Valid 802.11 headers.
- Unsupported frame formats.
- Truncated frames.
- Frame type histogram.
- Frame subtype histogram.
- Address-matched frames.
- Address-unmatched frames.
- Frames without a usable transmitter address.
- Protected frame count.
- Payload-bearing subtype count.
- TSFT presence.
- RSSI presence.
- Channel metadata presence.

Distinguish packets received by userspace from packets accepted by the experiment filter.

Do not silently discard frames before incrementing the relevant counters.

Retain a bounded number of representative metadata samples per observed subtype instead of retaining only the first N frames globally.

Persist detailed metadata only for owned-device traffic.

Aggregate non-matching traffic without retaining identifiers, addresses, or payloads.

### Example output structure

```json
{
  "rx": {
    "socket_packets": null,
    "valid_radiotap": null,
    "valid_dot11": null,
    "malformed": null,
    "ownership_matched": null,
    "ownership_unmatched": null
  },
  "frame_types": {},
  "frame_subtypes": {},
  "owned_transmitters": [],
  "representative_samples": [],
  "metadata": {
    "tsft_present": null,
    "rssi_present": null,
    "channel_present": null
  }
}
```

The example is illustrative. Adapt the schema to existing project conventions.

Do not fabricate measurements or populate unobserved values as successful results.

## Phase 0.8.2.4 — Multiple Owned Transmitters

Extend the experiment configuration to support multiple explicitly identified owned transmitters.

Initial candidates:

- MacBook Wi-Fi interface.
- OpenWrt access point BSSID.
- Kindle managed interface, where relevant to received-frame classification.

Determine the current addresses immediately before the experiment.

Account for macOS Private Wi-Fi Address behavior.

Use the actual OpenWrt wireless BSSID rather than assuming it matches the Ethernet interface address.

Maintain separate frame statistics for each owned transmitter.

Support:

- Per-transmitter frame type distribution.
- Per-transmitter subtype distribution.
- Per-transmitter metadata coverage.
- Frames that cannot be attributed reliably.

Preserve aggregate counters before applying ownership filters.

Do not introduce a general-purpose unrestricted packet capture application.

## Phase 0.8.2.5 — Controlled Traffic Workloads

Prepare deterministic traffic workloads using the existing PaperDrop-Lab network.

### Workload A — Access Point Beacons

Use the existing OpenWrt access point as a predictable management-frame source.

Record:

- BSSID.
- Channel.
- Channel width.
- Configured beacon interval, where available.
- Capture duration.

Determine whether PW6 receives Beacon frames from its own access point.

Do not modify the beacon interval unless justified by subsequent evidence.

### Workload B — Idle MacBook

Observe normal traffic from the associated MacBook during a bounded capture interval.

Measure:

- Null Data.
- QoS Null.
- Other naturally occurring frame categories.

Use this workload as a baseline for comparison with the previous experiment.

### Workload C — ICMP Traffic

Generate ordinary ICMP traffic between the MacBook and the OpenWrt gateway.

Confirm that the route uses the Wi-Fi interface rather than Ethernet.

Record:

- Packets transmitted.
- Packets received.
- Traffic duration.
- Observed frame subtype distribution on Kindle.

### Workload D — Payload-Bearing Traffic

Generate ordinary application traffic using an owned endpoint reachable through PaperDrop-Lab.

Prefer an existing local HTTP, TCP, or UDP endpoint.

Use a bounded, modest traffic volume.

Record:

- Workload type.
- Transfer direction.
- Bytes transferred.
- Successful application-level completion.
- Start and end timestamps.

Determine whether the Kindle observes payload-bearing 802.11 Data or QoS Data subtypes.

Do not require internet access.

Do not assume that a successful TCP or UDP transfer proves that every corresponding over-the-air frame was visible to Kindle.

### Workload E — Natural Management Traffic

If Beacon observations are insufficient, prepare a separate controlled experiment that observes normal association or reconnection traffic from the owned MacBook.

This workload requires separate approval.

Do not transmit crafted management frames or force another device to disconnect.

Do not combine this workload with the initial experiment unless the additional state changes are justified and explicitly approved.

## Phase 0.8.2.6 — OpenWrt Reference Observer Feasibility

Investigate whether the Mi Router 4C can act as an independent reference observer while maintaining its access point functionality.

Start with read-only inspection.

Determine:

- Wireless chipset.
- Loaded driver.
- Kernel version.
- Advertised monitor mode support.
- Supported interface combinations.
- AP-plus-monitor concurrency.
- Radiotap support.
- Available packet capture tools.
- Available storage and memory.

Relevant read-only commands may include:

```sh
ubus call system board
iw dev
iw list
iw phy
iw reg get
lsmod
wifi status
```

Do not install additional packages automatically.

Do not create a monitor interface on OpenWrt without approval.

Do not interrupt the existing PaperDrop-Lab access point.

If concurrent AP and monitor operation is supported, prepare a separate bounded reference capture procedure.

Determine whether the router can independently observe:

- Transmissions from the MacBook.
- Management frames.
- Payload-bearing data frames.
- Relevant subtype distributions.

Account for the possibility that a monitor interface on the same physical radio may not observe every locally transmitted frame.

Do not classify locally reported TX counters as independent over-the-air evidence.

If OpenWrt cannot act as a reliable reference observer, retain that limitation and continue using controlled traffic workloads.

Reference capture is desirable but must not block all further RX research.

## Phase 0.8.2.7 — Driver RX Filtering Analysis

Review the previously analyzed `wlan_drv_gen4m` binary.

Trace the relevant path from radio RX descriptors to monitor netdev delivery.

Investigate:

- Frame type filtering.
- Management frame filtering.
- Data frame filtering.
- Control frame filtering.
- BSSID filtering.
- Destination address filtering.
- Unicast and multicast handling.
- Protected frame handling.
- Hardware RX descriptor status.
- Radiotap construction.
- Frame truncation.
- Packet delivery into the Linux networking stack.

Identify any conditional branches that could explain missing frame categories.

Determine whether filtering appears to occur:

- Before host RX processing.
- Inside the host driver.
- During monitor frame construction.
- During packet delivery.
- Inside the userspace collector.

Distinguish confirmed filtering from plausible hypotheses.

Do not attempt to modify RX filter registers, firmware configuration, or driver state.

Correlate findings with actual experimental results.

Avoid another unrestricted driver reverse-engineering investigation.

## Phase 0.8.2.8 — Preflight and Operator Instructions

Reuse the existing preflight implementation.

Verify:

- Exact target driver identity.
- Firmware identity.
- Recovery marker absence.
- Shared channel 6.
- Confirmed HT20 configuration.
- Regulatory constraints.
- Local root terminal availability.
- Physical restart access.
- MacBook and OpenWrt transmitter identities.
- Wi-Fi routing.
- Working traffic generator.
- Sufficient artifact storage.

Before the experiment, provide an explicit operator runbook.

Every manual instruction must identify:

- The device on which the operation is performed.
- The exact command or UI action.
- The expected result.
- Whether the operator must wait for another action.
- What to do if the result differs.

Clearly separate responsibilities:

### Codex

- Prepare and verify the build.
- Deploy through the existing MTP workflow.
- Start and verify the host traffic workload.
- Provide the exact Kindle command.
- Confirm that the traffic workload is active.
- Retrieve and analyze artifacts after the experiment.

### Operator

- Prepare the Kindle local root terminal.
- Approve one active monitor session.
- Execute the exact Kindle command when instructed.
- Observe completion or report unexpected behavior.
- Reconnect USB for evidence retrieval.

Do not use ambiguous instructions such as "run the test when ready".

Keep host traffic running for the required experiment window.

Do not require the operator to coordinate multiple unsynchronized commands manually.

## Phase 0.8.2.9 — Controlled RX Coverage Experiment

Execute only after explicit user approval.

Use one bounded vendor monitor activation session for the initial experiment.

Prefer observing the access point and MacBook simultaneously while ordinary payload-bearing traffic is generated.

Choose a capture duration justified by the expected beacon interval, traffic workload, and previously verified monitor behavior.

Reuse the existing 20-second capture window if sufficient.

Do not extend the active window without justification.

Record:

- Exact activation request.
- Activation result.
- Monitor netdev identity.
- Capture start and end timestamps.
- Traffic workload timestamps.
- Total socket packet count.
- Complete frame subtype histogram.
- Per-transmitter frame subtype histograms.
- Filtering statistics.
- Radiotap metadata coverage.
- Deactivation result.
- Final network state.
- Managed Wi-Fi restoration.

Do not perform automatic activation retries.

Stop if the recovery state becomes uncertain.

## Phase 0.8.2.10 — Evidence Correlation

Correlate three evidence sources:

1. Controlled traffic generation results.
2. Kindle monitor RX observations.
3. Independent OpenWrt reference observations, if available.

For every expected frame category, determine:

- Whether the workload was suitable for generating it.
- Whether its presence was independently observed.
- Whether it reached the Kindle collector.
- Whether the collector accepted or rejected it.
- Whether the parser classified it correctly.
- Whether a plausible driver filtering condition exists.

Do not classify missing frames as hardware-unsupported without adequate evidence.

Distinguish the following cases:

### Traffic not established

The workload does not establish that the expected frame category was transmitted.

### Collector filtering

Frames reached userspace but were excluded by experiment filters.

### Parser limitation

Frames reached userspace but could not be correctly classified.

### RX coverage limitation

Expected frames were independently observed but did not reach the Kindle collector.

### Driver or firmware filtering candidate

Experimental results and static analysis identify a plausible filtering mechanism.

### Unresolved

Available evidence cannot identify where frames were lost.

## Phase 0.8.2.11 — Updated Capability Matrix

Create:

`docs/research/pw6-monitor-rx-coverage.md`

Include:

| Capability | Expected | Observed on reference | Observed on PW6 | Evidence |
| --- | --- | --- | --- | --- |
| Beacon RX | | | | |
| Probe Request RX | | | | |
| Probe Response RX | | | | |
| Association RX | | | | |
| Authentication RX | | | | |
| Action frame RX | | | | |
| Data RX | | | | |
| QoS Data RX | | | | |
| Null Data RX | | | | |
| QoS Null RX | | | | |
| Control frame RX | | | | |
| Protected data RX | | | | |
| Multiple transmitter RX | | | | |
| Radiotap validity | | | | |
| TSFT availability | | | | |
| RSSI availability | | | | |
| Managed Wi-Fi recovery | | | | |

Use evidence classifications consistent with the existing research documents.

Add an AWDL requirement mapping that distinguishes:

- Generic management RX.
- Generic action frame RX.
- AWDL-specific action frame RX.
- Payload-bearing data RX.
- AWDL-specific data RX.
- Timing metadata.
- Channel control.

Generic 802.11 reception does not establish AWDL-specific reception.

## Decision Gates

### RX_COVERAGE_BASELINE_VERIFIED

Use when:

- The collector accounts for all received packets.
- Frame subtype parsing is validated.
- At least one owned management-frame source is observed.
- Payload-bearing Data or QoS Data reception is demonstrated.
- Monitor deactivation succeeds.
- Managed Wi-Fi functionality is restored.

Proceed to planning AWDL-specific passive RX verification and timing investigation.

Do not classify this outcome as complete AWDL compatibility.

### RX_COVERAGE_PARTIALLY_VERIFIED

Use when additional frame categories are observed but essential coverage remains unresolved.

Identify the smallest justified follow-up experiment.

### COLLECTOR_LIMITATION_IDENTIFIED

Use when the primary missing evidence is explained by userspace filtering or parsing.

Correct the identified issue and prepare a separately approved verification experiment.

### RX_FILTERING_CANDIDATE_IDENTIFIED

Use when independently established traffic is absent from the Kindle collector and available evidence suggests driver or firmware filtering.

Document the suspected filtering boundary.

Prepare a targeted research proposal.

Do not modify driver or firmware state automatically.

### RX_COVERAGE_INCONCLUSIVE

Use when insufficient traffic evidence, unavailable reference observations, or other measurement limitations prevent a reliable conclusion.

Do not interpret this outcome as a hardware-level NO-GO.

### DRIVER_STATE_UNCERTAIN

Use when activation, deactivation, or restoration cannot be confirmed.

Preserve evidence and the recovery marker.

Stop further active experiments.

## Deliverables

- Previous experiment audit.
- Improved IEEE 802.11 frame classification.
- Complete RX accounting.
- Per-subtype representative metadata samples.
- Multiple owned transmitter support.
- Deterministic local traffic workloads.
- OpenWrt reference observer feasibility assessment.
- Targeted driver filtering analysis.
- Explicit operator runbook.
- Controlled experiment results.
- Updated RX capability matrix.
- Updated overall feasibility report.

## Out of Scope

- Raw frame injection.
- AWDL TX.
- Active AWDL synchronization.
- AirDrop discovery.
- AirDrop file transfer.
- Channel hopping.
- Additional kernel modules.
- Kernel modifications.
- Driver replacement.
- Firmware modifications.
- Direct hardware register manipulation.
- General-purpose packet capture tooling.
- USBNetwork.
- Alternative file transfer protocols.

## Definition of Done

Milestone 0.8.2 is complete when:

- The limitations of the previous experiment are understood.
- All received frame categories can be accounted for.
- Ownership filtering is separated from RX statistics.
- Controlled management and payload-bearing traffic workloads are prepared and evaluated.
- One explicitly approved RX coverage experiment is completed, or a specific blocker is documented.
- Results are correlated with available reference evidence.
- Missing frame categories are classified without unsupported conclusions.
- Recovery is verified.
- The next research milestone is justified by evidence.

## Execution Strategy

Begin with Phases 0.8.2.1–0.8.2.7.

Reuse existing implementation and artifacts.

Avoid unnecessary refactoring or expansion of the diagnostic framework.

Prepare the operator runbook and stop at the active experiment approval boundary.

Do not begin Milestone 0.9 automatically.

The primary project objective remains native Apple AirDrop interoperability using the built-in Kindle PW6 wireless hardware.
