# Milestone 0 — Kindle PW6 Native AirDrop Hardware Feasibility

## Objective

Determine whether a jailbroken Kindle Paperwhite 12th Generation (PW6) can participate in Apple's native AirDrop protocol using its built-in Wi-Fi hardware, without kernel modifications or Wi-Fi firmware patches.

The long-term goal is to build a standalone Rust application that appears as a native AirDrop recipient on iOS and macOS.

The working project name is **PaperDrop**.

This milestone is a hardware and software feasibility investigation, not an application implementation.

## Target Environment

### Host

- macOS on Apple Silicon
- Nix-based development environment
- Rust as the preferred implementation language
- Cross-compilation where necessary

### Target

- Kindle Paperwhite 12th Generation (PW6)
- Jailbroken firmware
- Shell access through existing jailbreak tooling
- Embedded Linux
- Presumed MediaTek MT7668 Wi-Fi chipset — must be independently verified
- Existing Kindle networking stack

### Reference devices

- Apple Silicon MacBook
- iPhone with native AirDrop support

Record actual operating system and firmware versions before testing.

## Development Constraints

- Follow the existing global `AGENTS.md` instructions.
- Prefer Nix for development tools and reproducible build environments.
- Do not install host-level dependencies without explicit approval.
- Do not modify the Kindle root filesystem.
- Do not replace system binaries.
- Do not modify persistent network configuration.
- Do not patch the kernel or Wi-Fi firmware.
- Do not disable or replace existing Kindle networking services without approval.
- Do not assume that advertised driver capabilities actually work.
- Do not perform network mutations without an explicitly approved recovery procedure.
- Restrict wireless experiments to owned devices in a controlled environment.
- Preserve the original Kindle functionality after every experiment.

All target-side experimental binaries and logs should reside in a dedicated directory under `/mnt/us/`, subject to filesystem and execution compatibility.

## Phase 0.1 — Prior Art Investigation

Investigate the following projects:

- https://github.com/seemoo-lab/owl
- https://github.com/seemoo-lab/opendrop
- https://github.com/ayourtch-llm/opendrop-rs
- https://github.com/alexfrih/airdropd
- https://www.mobileread.com/forums/showthread.php?t=370470

Identify:

- Minimum AWDL hardware requirements.
- Required Linux kernel interfaces.
- Monitor mode requirements.
- Raw 802.11 frame injection requirements.
- Management frame transmission requirements.
- Data frame transmission requirements.
- Radiotap requirements.
- Channel switching requirements.
- TUN/TAP requirements.
- IPv6 link-local networking requirements.
- Bluetooth LE discovery requirements.
- Compatibility limitations with contemporary Apple devices.
- Dependencies, architecture requirements, and licensing constraints.

Pay particular attention to the separation between `filin` (AWDL link layer) and `luftlift` (AirDrop application layer) in `opendrop-rs`.

Investigate whether any documented newer AirDrop-compatible transport provides a practical alternative to AWDL on embedded Linux.

Do not assume that Wi-Fi Direct, Wi-Fi Aware, AWDL, and AirDrop are interchangeable.

Record upstream repository revisions used during the investigation.

### Deliverable

`docs/research/airdrop-prerequisites.md`

## Phase 0.2 — Target Hardware Inventory

Collect a read-only hardware and operating system inventory.

Use available commands where supported:

```sh
uname -a
uname -m
cat /proc/cpuinfo
cat /proc/version
cat /proc/modules

lsmod
lsusb

ip link
ip addr
ip route
ip -6 addr

iw dev
iw list
iw phy
iw reg get

ls -l /sys/class/net
ls -l /dev/net/tun

readlink -f /sys/class/net/wlan0/device/driver

cat /proc/net/wireless
```

Inspect available kernel configuration sources, device tree information, loaded modules, firmware metadata, and network interface attributes.

Determine:

- CPU architecture and instruction set.
- Kernel version.
- Userspace ABI.
- libc implementation and version.
- Wi-Fi chipset.
- Wi-Fi driver.
- Hardware connection type.
- Firmware version, if exposed.
- Supported frequency bands.
- Supported wireless interface types.
- Available interface combinations.
- Bluetooth controller availability.
- Relevant kernel configuration options.

Commands may be unavailable on the Kindle. Record missing commands instead of treating them as failed hardware capabilities.

Do not install missing tools globally.

### Deliverable

`docs/research/pw6-hardware-inventory.md`

Store sanitized raw command output under `artifacts/hardware/`.

## Phase 0.3 — Reproducible Toolchain

Inspect the target ABI before selecting a cross-compilation target.

Create a minimal reproducible Nix development environment if the repository does not already provide one.

Potential tools:

- Rust toolchain
- Appropriate cross-compiler
- `file`
- `readelf`
- `iw`
- `libpcap`
- Packet analysis tools

Only include dependencies justified by the investigation.

Build a minimal target-compatible executable that reports:

- Architecture
- Process privileges
- Available network interfaces
- Socket creation results

Verify that the executable runs on the Kindle.

Evaluate static linking where practical, but do not assume that static linking guarantees compatibility with the target kernel.

Do not build the complete AirDrop stack at this stage.

### Deliverables

- Reproducible development environment.
- Minimal target compatibility probe.
- Documented build and deployment procedure.

## Phase 0.4 — Wireless Capability Probe

Implement a small Rust CLI diagnostic tool:

`paperdrop-probe`

Prefer standard Linux interfaces and existing libraries over custom wireless protocol implementations.

Suggested command interface:

```text
paperdrop-probe system
paperdrop-probe wifi capabilities
paperdrop-probe wifi interfaces
paperdrop-probe network ipv6
paperdrop-probe network tun
paperdrop-probe report
```

The initial implementation must be read-only.

Investigate the availability of:

- `AF_PACKET` sockets.
- Raw socket permissions.
- Generic Netlink.
- `nl80211`.
- Wireless Extensions, if relevant.
- Monitor interface support.
- Management frame registration.
- Channel configuration.
- Radiotap packet access.
- IPv6 link-local addresses.
- TUN/TAP devices.

Distinguish between:

- Capability advertised by the driver.
- Capability successfully exercised.
- Capability verified independently.
- Capability unavailable.
- Capability not yet tested.

Use structured output where practical, including JSON.

Report actual OS error codes rather than generic failure messages.

### Deliverable

A target-compatible, read-only wireless capability probe.

## Phase 0.5 — Controlled Monitor Mode Experiment

**Requires explicit user approval before execution.**

First establish a recovery mechanism that does not depend on the Kindle's Wi-Fi connection.

An independent USB or local shell must remain available throughout the experiment.

Record the existing wireless interface state and networking configuration.

Investigate whether the driver permits:

1. Creating an additional monitor interface.
2. Activating a monitor interface.
3. Receiving raw 802.11 frames.
4. Receiving frames with Radiotap metadata.
5. Observing traffic generated by owned Apple devices.
6. Restoring the original interface state.

Prefer creating a temporary additional interface over changing the existing managed interface.

If the driver rejects monitor interface creation, record the exact error and stop the experiment.

Do not automatically attempt driver replacement, service termination, firmware modification, or alternative undocumented driver commands.

All temporary interfaces must be removed after testing.

### Success Criteria

- A monitor interface can be activated.
- Actual raw frames can be received.
- Original Kindle networking can be restored.
- No persistent changes remain.

## Phase 0.6 — Frame Injection Feasibility

**Requires explicit user approval before execution.**

Proceed only if monitor mode works, or if prior-art investigation identifies a viable alternative transmission mechanism supported by the installed driver.

Use a controlled test environment and owned receiving equipment.

Independently verify transmission of:

- Benign 802.11 management/action frames.
- Benign 802.11 data frames.

Use a separate capture-capable wireless device to confirm that transmitted frames actually appear over the air.

Do not treat a successful `send()` call or packet injection API return value as proof of transmission.

Record:

- Frame transmission API results.
- Observed over-the-air results.
- Driver errors.
- Channel configuration.
- Frame integrity.
- Whether firmware modifies or rejects frames.

Do not transmit deauthentication, disassociation, or disruptive frames.

### Success Criteria

Both management/action frames and data frames required by the candidate AWDL implementation can be transmitted and independently observed.

## Phase 0.7 — Channel and Network Feasibility

Determine whether the target supports:

- Operation on regulatory-permitted AWDL-relevant channels.
- Channel changes while using the selected wireless interface mode.
- Reliable frame reception after channel changes.
- Concurrent managed and monitor interfaces.
- IPv6 link-local communication.
- Creation of a temporary TAP interface.

Measure channel switching latency where supported.

Distinguish essential requirements from optional capabilities such as concurrent infrastructure Wi-Fi connectivity.

Investigate Kindle power management behavior:

- Wireless interface suspension.
- Firmware power-saving behavior.
- Device sleep behavior.
- Radio availability while an application is running.

Do not modify persistent power management settings.

All active tests require prior approval and a documented cleanup procedure.

## Phase 0.8 — Minimal AWDL Integration

Proceed only if the previous phases demonstrate a viable wireless communication mechanism.

Evaluate existing implementations before writing custom AWDL code.

Preferred candidates:

1. `opendrop-rs/filin`
2. OWL

Attempt to build the smallest viable upstream AWDL component for the Kindle.

Assess:

- Cross-compilation compatibility.
- Runtime dependencies.
- Kernel API compatibility.
- Virtual network interface creation.
- Memory consumption.
- Required privileges.
- Wireless driver behavior.

If feasible, perform a controlled AWDL interoperability test:

1. Start the experimental AWDL component.
2. Observe AWDL announcements from an owned Apple device.
3. Attempt peer discovery and synchronization.
4. Verify bidirectional IPv6 communication.
5. Stop the experimental component.
6. Restore normal Kindle networking.

Do not implement AirDrop application-layer endpoints during this phase.

A successful AWDL link does not establish full AirDrop compatibility.

## Phase 0.9 — Feasibility Report

Create:

`docs/research/milestone-0-feasibility.md`

Include a capability matrix:

| Capability | Advertised | Tested | Verified | Evidence |
|---|---|---|---|---|
| Monitor mode | | | | |
| Raw frame reception | | | | |
| Management frame injection | | | | |
| Data frame injection | | | | |
| Radiotap support | | | | |
| Channel switching | | | | |
| AF_PACKET | | | | |
| nl80211 | | | | |
| IPv6 link-local | | | | |
| TUN/TAP | | | | |
| BLE advertising | | | | |
| Concurrent interfaces | | | | |
| AWDL peer discovery | | | | |
| Bidirectional AWDL communication | | | | |
| Network state restoration | | | | |

Use the following evidence classifications:

- `VERIFIED`
- `ADVERTISED_ONLY`
- `UNSUPPORTED`
- `FAILED`
- `NOT_TESTED`
- `INCONCLUSIVE`

For each failed or inconclusive test, document the suspected limitation and supporting evidence.

## Decision Gates

### GO — Native AWDL approach

Proceed to Milestone 1 if:

- Target-compatible userspace binaries run successfully.
- Raw wireless frame reception works.
- Required frame transmission works.
- Required channel behavior is supported.
- Virtual networking requirements are satisfied.
- Bidirectional AWDL communication with an Apple device is demonstrated.
- Original Kindle networking can be restored reliably.

### CONDITIONAL GO — Further research required

Continue targeted research if:

- Some required capabilities work.
- Remaining limitations are identifiable.
- A plausible userspace-only workaround exists.
- Additional experiments can be performed without persistent system modifications.

### NO-GO — Stock wireless stack

Stop the native AWDL implementation path if:

- Required frame reception or transmission is demonstrably unavailable.
- No practical userspace alternative exists.
- Required networking functionality depends on unavailable kernel features.
- The approach requires modifications outside the approved scope.

A NO-GO decision applies to the tested hardware, driver, firmware, and implementation approach. It must not be presented as proof that AirDrop on PW6 is fundamentally impossible.

Evaluate alternative architectures separately:

- macOS AirDrop bridge.
- LocalSend-compatible receiver.
- LAN-based file transfer.
- Alternative documented wireless transport.

### INCONCLUSIVE

Use this outcome when essential capabilities could not be tested.

Missing tools, missing test equipment, or missing approval must not be classified as unsupported hardware.

## Proposed Repository Structure

```text
paperdrop/
├── AGENTS.md
├── README.md
├── flake.nix
├── flake.lock
├── Cargo.toml
├── crates/
│   └── paperdrop-probe/
├── scripts/
│   ├── collect-target-info.sh
│   └── deploy-probe.sh
├── artifacts/
│   └── hardware/
└── docs/
    └── research/
        ├── airdrop-prerequisites.md
        ├── pw6-hardware-inventory.md
        └── milestone-0-feasibility.md
```

Adapt this structure to the existing repository rather than replacing established conventions.

Do not commit sensitive device identifiers, credentials, private network information, or unsanitized packet captures.

## Out of Scope

- Application GUI.
- E-Ink rendering.
- Touch handling.
- KUAL integration.
- KOReader integration.
- AirDrop contact authentication.
- AirDrop file transfer endpoints.
- Production daemon.
- Background discovery service.
- Kernel module development.
- Wi-Fi firmware patching.
- Persistent system modifications.

## Definition of Done

Milestone 0 is complete when:

- The target hardware and software environment is documented.
- Relevant upstream implementations are evaluated.
- A reproducible diagnostic tool can run on the target.
- Available wireless capabilities are classified using observable evidence.
- Approved hardware experiments have documented results.
- All temporary experimental network changes have been reverted.
- A justified GO, CONDITIONAL GO, NO-GO, or INCONCLUSIVE decision is recorded.
- The recommended next milestone is based on experimental evidence rather than assumptions.

## Execution Strategy

Begin with Phases 0.1–0.4.

Inspect existing project files and global development instructions before making changes.

Stop at the first approval boundary and present:

- Collected evidence.
- Identified limitations.
- Proposed experiment.
- Expected side effects.
- Recovery procedure.
- Required test equipment.

Do not proceed into active wireless experiments without explicit approval.

Prioritize falsifying assumptions over implementing features.