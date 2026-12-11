# Milestone 0 feasibility report

**Decision on 2026-12-11 — INCONCLUSIVE.** Phases 0.1–0.4 reached the first active-test boundary. The static ARMv7 binary ran on the PW6 with elevated privileges and returned a complete read-only inventory and probe report. The driver reports no monitor interface mode. Raw 802.11 reception and transmission, which are essential to the candidate AWDL implementation, require further evidence.

## PW6 capability matrix

| Capability | Advertised | Tested | Verified | Evidence and classification |
| --- | --- | --- | --- | --- |
| Monitor mode | Omitted | No | No | `NOT_TESTED` · `iw phy` omits `monitor`; a temporary interface test needs approval |
| Raw frame reception | Unknown | No | No | `NOT_TESTED` · Await real monitor capture |
| Management frame transmission | `frame` command and types listed | No | No | `ADVERTISED_ONLY` · Kernel command and frame type listing, no over-the-air evidence |
| Data frame transmission | Unknown | No | No | `NOT_TESTED` · Await prior gate, approval and independent receiver |
| Radiotap support | Unknown | No | No | `NOT_TESTED` · Await actual headers and TSFT in capture |
| Channel switching | `channel_switch` listed | No | No | `ADVERTISED_ONLY` · Channels 6, 44 and 149 appear in the PHY frequencies. Check current regulatory and interface constraints before an active test |
| AF_PACKET socket access | `CONFIG_PACKET=y` | Yes | Yes | `VERIFIED` · Raw socket opened with protocol zero as UID 0 and `CAP_NET_RAW` |
| nl80211 | `CONFIG_CFG80211=m` | Yes | Yes | `VERIFIED` · Generic Netlink controller resolved the family (ID 24) and `iw` returned PHY and interface data |
| IPv6 link-local configuration | `CONFIG_IPV6=y` | Yes | Yes | `VERIFIED` · One local link-local address on `wlan0`, plus successful datagram and raw ICMPv6 socket opens. Peer connectivity remains untested |
| TUN device access | `CONFIG_TUN=y` | Yes | Yes | `VERIFIED` · Character device exists and opened successfully |
| TAP interface creation | Unknown | No | No | `NOT_TESTED` · Creation requires an approved state change |
| BLE advertising | Vendor Bluetooth code present | No | No | `UNSUPPORTED` through the standard Linux Bluetooth stack (`CONFIG_BT` unset and sysfs class absent). Vendor path and controller unverified |
| Concurrent interfaces | Managed/P2P combinations listed | No | No | `ADVERTISED_ONLY` · The listed combinations omit monitor mode |
| AWDL peer discovery | Unknown | No | No | `NOT_TESTED` · Await candidate link and an owned Apple peer |
| Bidirectional AWDL communication | Unknown | No | No | `NOT_TESTED` · Await interface-scoped IPv6 test on the AWDL link |
| Network state restoration | Not applicable | No | No | `NOT_TESTED` · No Kindle wireless configuration was changed |

`ADVERTISED_ONLY` means the target driver declared the capability. `VERIFIED` requires the relevant operation and evidence on the target, with an independent receiver for transmission. `FAILED` records an attempted operation and error. Use `UNSUPPORTED` when evidence establishes that the tested configuration cannot supply the capability. Use `INCONCLUSIVE` when collected evidence cannot resolve a test or the milestone decision. Missing tools, access, equipment or approval leave a capability `NOT_TESTED`.

The reviewed implementations require monitor reception with timing metadata, management/data transmission, channel behavior and virtual IPv6 networking. The deployed binary was transferred with `mtp-rs` byte verification, launched from KUAL, and checked by MTP readback of its status and report. A separate binary download matched the verified host artifact, SHA-256 `a7e4d965f2fcace4bde17c5e50575026fc70ca1ca191af08966316a10c56042a`. [Prior art](airdrop-prerequisites.md) · [Hardware inventory](pw6-hardware-inventory.md) · [Probe report](../../artifacts/hardware/run.ZeoQw3/report.json)

## First approval boundary

Phase 0.5 requires separate approval to create and remove a temporary monitor interface. The equipment is a confirmed owned PW6, an independent USB/local shell that remains open throughout, and an owned Mac or iPhone on a regulatory-permitted channel in an isolated test setting. The verified KUAL/MTP route supplies read-only evidence. An independent recovery shell was not established during the run.

Record interface, address, route, regulatory and connectivity state before the test. Keep the existing managed interface in place. If the driver accepts a temporary monitor interface, briefly activate it and observe owned-device traffic for raw 802.11 frames and Radiotap metadata. The radio may briefly lose or degrade managed connectivity. Record the driver's exact error and stop if creation fails. From the recovery shell, remove only the temporary interface created for the test and compare the final interface/address/route state and Wi-Fi functionality to the baseline. If the comparison or cleanup fails, stop and retain the independent shell for recovery. No Phase 0.5–0.8 experiment was run.

The next step is a single approved monitor-mode test after the independent shell is available. If this driver rejects monitor creation, document the error and reevaluate the IBSS-based alternative against the observed driver and firmware before planning any transmission tests. Keep Milestone 1 pending the decision gates in the [milestone plan](<../Milestone 0 — Kindle PW6 Native AirDrop Hardware Feasibility.md>).
