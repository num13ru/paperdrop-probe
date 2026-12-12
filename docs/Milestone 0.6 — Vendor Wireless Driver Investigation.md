# Milestone 0.6 — Vendor Wireless Driver Investigation

## Background

Milestone 0.5 established that the standard nl80211 monitor-interface creation path fails on Kindle PW6 firmware 5.17.1.0.4 with `wlan_drv_gen4m`.

The result is a NO-GO for the tested standard monitor-based AWDL path, not a hardware-level NO-GO for native AirDrop.

The remaining investigation must determine whether the installed MediaTek driver exposes alternative wireless capabilities.

## Objective

Identify whether the stock PW6 wireless driver and radio firmware contain usable capabilities required for a native AWDL implementation beyond the standard nl80211 monitor interface.

## Scope

- Built-in PW6 Wi-Fi hardware.
- Installed MediaTek Gen4m wireless driver.
- Vendor-specific wireless interfaces.
- Driver source and binary analysis.
- AWDL transport feasibility.
- Rust diagnostic tooling.
- Existing Nix development environment.
- Existing `mtp-rs` deployment and evidence retrieval.
- Existing KUAL execution workflow.

## Constraints

- Begin with read-only investigation.
- Do not repeat the rejected monitor-interface experiment without new evidence.
- Do not modify the Kindle root filesystem.
- Do not replace or unload the installed wireless driver.
- Do not load experimental kernel modules.
- Do not modify radio firmware or hardware registers.
- Do not execute undocumented vendor commands.
- Do not transmit experimental wireless frames.
- Do not assume compatibility between different MediaTek chipset generations.
- Require explicit approval for any subsequent active experiment.

## Phase 0.6.1 — Reference Implementation Research

Investigate:

- https://github.com/TheThunderstormX/mt6789-wifi-monitor
- https://github.com/El-HOOT/MT6639-monitor-mode
- https://github.com/Minecraftcon/realme-reverse-engineering
- https://github.com/ronenkr/MT7668-WiFi
- https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m

Determine:

- Which capabilities are provided by the stock driver.
- Which capabilities require additional kernel modules.
- Which capabilities depend on chipset-specific firmware behavior.
- Whether documented userspace interfaces exist.
- Whether raw management and data frame reception are supported.
- Whether transmission capabilities are independently demonstrated.
- Whether timing metadata required by AWDL is available.

Record exact upstream revisions.

Do not directly apply commands, register addresses, binaries, or assumptions from unrelated MediaTek hardware.

## Phase 0.6.2 — Exact Target Source Acquisition

Locate Amazon's published source archive corresponding to PW6 firmware 5.17.1.0.4.

Candidate archive:

`Kindle_src_5.17.1.0.4_4351970007.tar.gz`

Inspect its contents and determine whether it includes:

- Matching Linux kernel source.
- Target kernel configuration.
- MediaTek wireless driver source.
- Driver build configuration.
- Board-specific wireless configuration.
- Firmware interface definitions.

Record source provenance and checksums.

Classify sources as:

- Exact target source.
- Related vendor source.
- Unrelated reference implementation.
- Unverified correspondence.

Do not assume the published archive contains the complete vendor driver.

## Phase 0.6.3 — Installed Driver Inventory

Extend the existing read-only probe to collect:

- Installed module path.
- Module metadata.
- Module version.
- Build identification.
- Available module parameters.
- Exported symbols where accessible.
- Existing driver-related procfs and sysfs entries.
- Advertised wireless interfaces.
- Wireless Extensions availability.
- Vendor command declarations.
- Relevant loaded firmware filenames.
- Available kernel debugging and tracing facilities.

Collect the exact installed module for offline analysis where legally and technically available.

Use existing MTP-based evidence retrieval.

Sanitize reports and avoid committing proprietary binaries.

## Phase 0.6.4 — Offline Driver Analysis

Analyze the installed driver and the closest verified source tree.

Prefer reproducible Nix-provided analysis tools.

Investigate the presence and purpose of:

- `cfg80211_ops`
- `wiphy->interface_modes`
- `CFG_SUPPORT_SNIFFER`
- Monitor mode implementations.
- Radiotap generation.
- Private IOCTL handlers.
- Vendor Netlink handlers.
- Management frame handling.
- Raw RX and TX paths.
- Firmware command interfaces.
- Channel control and timing facilities.

For every potentially relevant capability, determine whether it is:

1. Present in reference source.
2. Present in the installed binary.
3. Reachable through an existing interface.
4. Dependent on an unavailable build option.
5. Dependent on kernel modifications.
6. Dependent on radio firmware behavior.
7. Unresolved.

Function names in reference sources alone are not sufficient evidence.

Account for stripped symbols, compiler optimizations, architecture differences, and incomplete source availability.

## Phase 0.6.5 — Alternative AWDL Transport Assessment

Evaluate the following candidate approaches:

### A. Stock vendor-specific monitor or sniffer interface

Determine whether an existing, reachable interface could provide raw reception without creating an nl80211 monitor interface.

### B. Management frame interfaces

Determine whether supported management frame APIs could satisfy any subset of AWDL requirements.

Do not treat management frame access as equivalent to general 802.11 data frame access.

### C. IBSS-assisted transport

Determine whether IBSS is available and whether it addresses the actual missing capabilities.

Distinguish acknowledgement handling from raw frame reception, transmission, and synchronization.

### D. Driver-assisted transport

Assess whether a minimal additional kernel component could theoretically supply missing functionality.

This is an offline feasibility assessment only.

Do not implement, deploy, or load a kernel module.

### E. Alternative native Apple-compatible transport

Investigate documented alternative transports independently of AWDL.

Do not assume that Wi-Fi Direct, NAN, Quick Share, and AirDrop are interchangeable.

## Phase 0.6.6 — Capability Matrix

Create:

`docs/research/pw6-vendor-wireless-capabilities.md`

Include:

| Capability | Reference source | Installed binary | Reachable interface | Verified on PW6 | Evidence |
| --- | --- | --- | --- | --- | --- |
| Standard monitor creation | | | | | |
| Vendor monitor support | | | | | |
| Sniffer implementation | | | | | |
| Radiotap generation | | | | | |
| Raw management RX | | | | | |
| Raw data RX | | | | | |
| Raw management TX | | | | | |
| Raw data TX | | | | | |
| Channel control | | | | | |
| Hardware timing metadata | | | | | |
| IBSS | | | | | |
| Vendor command interface | | | | | |
| Alternative native transport | | | | | |

Explicitly distinguish static analysis evidence from runtime verification.

## Decision Gates

### STOCK_VENDOR_PATH_CANDIDATE

Evidence identifies a reachable stock-driver interface that could provide the required wireless capabilities.

Prepare a separate controlled experiment proposal.

### DRIVER_ASSISTED_PATH_CANDIDATE

Evidence identifies a plausible missing capability that could be supplied by an additional kernel component or driver modification.

Document required scope changes, compatibility requirements, and recovery risks.

Do not implement without approval.

### NO_VIABLE_PATH_IDENTIFIED

The investigated interfaces do not provide a plausible AWDL transport.

This classification applies to the investigated approaches and evidence, not necessarily to the physical chipset.

### INCONCLUSIVE

Essential evidence remains unavailable or cannot be resolved through static analysis.

Document the missing evidence and how it could be obtained.

## Deliverables

- Reference implementation comparison.
- Target source acquisition report.
- Installed driver inventory.
- Offline binary analysis report.
- Updated wireless capability matrix.
- Ranked candidate transport approaches.
- Evidence-based recommendation for the next experiment.

## Out of Scope

- USBNetwork.
- USB configuration changes.
- SSH infrastructure.
- External wireless adapters.
- macOS bridges.
- LocalSend.
- Application GUI.
- AirDrop file transfer endpoints.
- Active firmware experimentation.
- Kernel module deployment.

## Definition of Done

Milestone 0.6 is complete when the available evidence identifies where the missing wireless capabilities reside, whether they are accessible through the stock driver, and which remaining approach deserves a controlled hardware experiment.

Do not begin Milestone 1.

Do not declare native AirDrop impossible solely because the standard Linux monitor-interface creation path failed.

The project objective remains native Apple AirDrop interoperability using the built-in PW6 Wi-Fi hardware.
