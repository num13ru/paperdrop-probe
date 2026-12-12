# Milestone 0 feasibility report

**Decision on 2026-12-11 — NO-GO for the stock monitor-based AWDL path on the tested PW6.** The stock driver on firmware 5.17.1.0.4 rejected temporary monitor interface creation with `EOPNOTSUPP (-95)`. The preceding read-only probe verified that compatible userspace binaries run and can access packet sockets, nl80211, IPv6 and the TUN device. Other native AWDL paths remain unproven. [Phase 0.5 result](pw6-monitor-test.md#result-on-2026-12-11)

## PW6 capability matrix

| Capability | Advertised | Tested | Verified | Evidence and classification |
| --- | --- | --- | --- | --- |
| Stock `nl80211` monitor mode | Omitted | Yes | Rejected | `UNSUPPORTED` through stock `nl80211` on the tested firmware. `iw` returned `Operation not supported (-95)` |
| Raw frame reception | Unknown through stock `nl80211` | Yes, vendor path | Data, QoS Data, Null Data, and QoS Null RX | `VERIFIED` on channel 6, including protected QoS Data with body bytes from the owned Mac. The installed host monitor path filters management and control before Radiotap delivery. [RX coverage and filtering](pw6-rx-coverage.md#readiness-and-active-result) |
| Management frame transmission | `frame` command and types listed | No | No | `ADVERTISED_ONLY` · Kernel command and frame type listing, no over-the-air evidence |
| Data frame transmission | Unknown | No | No | `NOT_TESTED` · Await prior gate, approval and independent receiver |
| Radiotap support | Unknown through stock `nl80211` | Yes, vendor path | Type 803, selected metadata, and TSFT progression | `VERIFIED` for sampled fields on channel 6. Signal accuracy remains `INCONCLUSIVE`. [Vendor RX result](pw6-vendor-monitor-rx-results.md#active-experiment-on-channel-6-2026-12-12) |
| Channel switching | `channel_switch` listed | No | No | `ADVERTISED_ONLY` · Channels 6, 44 and 149 appear in the PHY frequencies. Check current regulatory and interface constraints before an active test |
| AF_PACKET socket access | `CONFIG_PACKET=y` | Yes | Yes | `VERIFIED` · Raw socket opened with protocol zero as UID 0 and `CAP_NET_RAW` |
| nl80211 | `CONFIG_CFG80211=m` | Yes | Yes | `VERIFIED` · Generic Netlink controller resolved the family (ID 24) and `iw` returned PHY and interface data |
| IPv6 link-local configuration | `CONFIG_IPV6=y` | Yes | Yes | `VERIFIED` · One local link-local address on `wlan0`, plus successful datagram and raw ICMPv6 socket opens. Peer connectivity remains untested |
| TUN device access | `CONFIG_TUN=y` | Yes | Yes | `VERIFIED` · Character device exists and opened successfully |
| TAP interface creation | Unknown | No | No | `NOT_TESTED` · Creation requires an approved state change |
| BLE advertising | Vendor Bluetooth code present | No | No | `UNSUPPORTED` through the standard Linux Bluetooth stack (`CONFIG_BT` unset and sysfs class absent). Vendor path and controller unverified |
| Concurrent interfaces | Managed/P2P combinations listed | Managed + monitor attempted | Managed + monitor rejected | `ADVERTISED_ONLY` for managed/P2P. The tested addition of a monitor to the existing managed setup returned `EOPNOTSUPP` |
| AWDL peer discovery | Unknown | No | No | `NOT_TESTED` · Await candidate link and an owned Apple peer |
| Bidirectional AWDL communication | Unknown | No | No | `NOT_TESTED` · Await interface-scoped IPv6 test on the AWDL link |
| Network state restoration | Not applicable | Yes, after stock rejection and vendor deactivation | Matching network baselines | `VERIFIED` after vendor deactivation on channel 6. The monitor interface was removed and the original association and direct peer reachability returned. [Vendor RX result](pw6-vendor-monitor-rx-results.md#active-experiment-on-channel-6-2026-12-12) |

`ADVERTISED_ONLY` means the target driver declared the capability. `VERIFIED` requires the relevant operation and evidence on the target, with an independent receiver for transmission. `FAILED` records an attempted operation and error. Use `UNSUPPORTED` when evidence establishes that the tested configuration cannot supply the capability. Use `INCONCLUSIVE` when collected evidence cannot resolve a test or the milestone decision. Missing tools, access, equipment or approval leave a capability `NOT_TESTED`.

The reviewed implementations require monitor reception with timing metadata, management/data transmission, channel behavior and virtual IPv6 networking. The deployed binary was transferred with `mtp-rs` byte verification, launched from KUAL, and checked by MTP readback of its status and report. A separate binary download matched the verified host artifact, SHA-256 `a7e4d965f2fcace4bde17c5e50575026fc70ca1ca191af08966316a10c56042a`. [Prior art](airdrop-prerequisites.md) · [Hardware inventory](pw6-hardware-inventory.md) · [Probe report](../../artifacts/hardware/run.ZeoQw3/report.json)

## Phase 0.5 stopping point

The operator confirmed the on-device terminal was running as UID 0, invoked the monitor launcher there and used MTP to return evidence. The test stopped on the first creation failure. No channel change, capture, or transmission experiment followed. [Phase 0.5 report and recovery procedure](pw6-monitor-test.md)

The tested stock monitor path cannot supply the interface that `filin` and OWL need. Any future investigation of a different path would require new evidence and a separately scoped test. Keep Milestone 1 pending the decision gates in the [milestone plan](<../Milestone 0 — Kindle PW6 Native AirDrop Hardware Feasibility.md>).

Phase 0.6 identified a separate firmware-dependent Radiotap receive path in the installed vendor module and found that the monitor interface provides no transmit callback. The decision for alternative native AWDL paths remains **INCONCLUSIVE**. [Vendor wireless capabilities](pw6-vendor-wireless-capabilities.md)

Phase 0.7 recovered the target-specific WEXT enable and disable requests offline. It identified a host monitor flag that can change before firmware completion. Phase 0.8 verified the runner over MTP. [ABI evidence](pw6-vendor-monitor-abi.md) · [Phase 0.8 runbook](pw6-vendor-monitor-rx.md)

Phase 0.8.1 is **VENDOR_MONITOR_PARTIALLY_VERIFIED**. The single approved channel 6 HT20 run verified activation, Radiotap data-type RX, TSFT progression, deactivation, and managed Wi-Fi recovery on the tested PW6. The eight retained samples were Null Data. Management RX and payload-bearing data RX remain unverified. [Readiness and experiment matrix](pw6-vendor-monitor-rx-results.md)

Phase 0.8.2 is **RX_COVERAGE_PARTIALLY_VERIFIED**. The fingerprinted host driver has a data-only gate before Radiotap construction. The controlled HTTP run returned 343 decoded packets, including 241 protected QoS Data frames with body bytes from the Mac, and zero management or control frames before ownership filtering. The monitor interface was removed and managed Wi-Fi recovery was verified. Independent over-the-air evidence of the missing frame categories remains unavailable. [RX coverage and filtering](pw6-rx-coverage.md)
