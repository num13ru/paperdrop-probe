# PW6 vendor monitor RX results

## Phase 0.8.1 readiness

### Channel 6 repeat preflight, 2026-12-12

**Read-only preflight passed.** The OpenWrt operator reported `PaperDrop-Lab` on channel 6 (2437 MHz) at 20 MHz. The Mac independently reported channel 6 at 20 MHz, 802.11n, and country `RU`. The Kindle reported an associated `wlan0` on channel 6 (2437 MHz), an available PHY channel, and regulatory domain `00`. Its `associated_bss_operation` width source confirmed 20 MHz using the cached operation data for the current association. The AP and both client readings agree on channel and width. [Kindle report](../../artifacts/hardware/vendor-rx.ufBxKU/report.json)

| Readiness gate | Repeat preflight evidence |
| --- | --- |
| Target fingerprint and privileges | The target and WEXT declaration matched. The driver module SHA-256 was `bf1fac240009ac90057377642331791079f07dee0ef48844bdae5766cb9044eb`. The runner reported ARM32, effective UID 0, `CAP_NET_ADMIN`, `CAP_NET_RAW`, and a successful AF_PACKET socket open. [Kindle report](../../artifacts/hardware/vendor-rx.ufBxKU/report.json) |
| Baseline and recovery state | The runner exited with status 0 and reported `baseline_complete=true`, an associated managed interface, no existing Radiotap netdev, and no pending recovery marker. [Run status](../../artifacts/hardware/vendor-rx.ufBxKU/status.txt) · [Sanitized baseline](../../artifacts/hardware/vendor-rx.ufBxKU/before.sanitized.txt) |
| ARM32 request pair | The dry run serialized `MONITOR 1 6 20 0` and `MONITOR 0 6 20 0` for `wlan0` with WEXT `0x8bef`, a 32-byte `iwreq`, and 16 bytes of input excluding NUL. The report recorded `monitor_request_attempted=false` and `driver_request_submitted=false` for both dry runs. [Kindle report](../../artifacts/hardware/vendor-rx.ufBxKU/report.json) |

The operator confirmed the Kindle was associated with the `PaperDrop-Lab` OpenWrt BSSID at 2437 MHz, with a local root KTerm session. The Kindle resolved the Mac's IPv4 address directly through `wlan0` and received a reply to its interface-bound ping. Mac System Settings confirmed `PaperDrop-Lab`. The Mac's route and neighbor entry for the Kindle were on-link through Wi-Fi `en0`, which confirms the Kindle-initiated echo exchange stayed on Wi-Fi. A Mac-initiated ping to the Kindle returned `No route to host`. A Mac ping bound to `en0` reached the OpenWrt gateway and can supply ordinary Mac traffic during the RX window. [Runbook](pw6-vendor-monitor-rx.md#single-active-run)

The operator confirmed the local root KTerm session, physical restart access, and approval for one activation attempt. The readiness decision was **GO for one attempt** on channel 6 at HT20.

### Earlier preflight on channel 36

**BLOCKED_BY_TEST_ENVIRONMENT.** On 2026-12-12, the Kindle was associated on channel 36 (5180 MHz) with regulatory domain `00`. Neither its live interface nor its cached BSS established channel width. The Mac's connected `en0` reported channel 64 (5320 MHz), 160 MHz, 802.11ac and regulatory country `RU`. A common, locally permitted 20 MHz primary channel is still required. PaperPad's successful LAN connection establishes earlier IP connectivity. No active vendor monitor request was submitted. [Target report](../../artifacts/hardware/vendor-rx.h64eyU/report.json)

The hardened runner was installed and independently read back over MTP. Verified build SHA-256 `2a0a9f375a83085b670cfbddddfbf3338606e9bc099fd8c7999909a2810eae34`. Run `vendor-rx.h64eyU` returned status 0, `monitor_request_attempted=false`, and `driver_request_submitted=false` for both dry-run requests. Seven host unit tests, host and ARMv7 Clippy, and static ARMv7 ELF verification passed using the installed Rust and LLVM tools. The pinned Nix shell could not be realized from the available cache. [Run status](../../artifacts/hardware/vendor-rx.h64eyU/status.txt)

| Readiness gate | Evidence and status |
| --- | --- |
| Target fingerprint | The on-device preflight confirmed firmware `5.17.1.0.4`, kernel `5.15.41-lab126`, Gen4m source version `FBF9B00D95DAD064F175DA4`, the `wlan0` driver link, and module-file SHA-256 `bf1fac240009ac90057377642331791079f07dee0ef48844bdae5766cb9044eb`. [Module provenance](pw6-installed-wireless-driver.md) |
| Exact request pair | The on-device dry run produced ARM32 WEXT `0x8bef` on `wlan0`, a 32-byte `iwreq`, and a 17-byte input length excluding NUL. For a confirmed channel 36 at 20 MHz, enable is `MONITOR 1 36 20 0` and disable is `MONITOR 0 36 20 0`. The pointer slot in the dry-run serialization was zero. [ABI evidence](pw6-vendor-monitor-abi.md) · [Target report](../../artifacts/hardware/vendor-rx.h64eyU/report.json) |
| Expected interfaces | One new `radiotap%d` netdev of hardware type 803 is expected if the deferred worker registers it. Its name is discovered. The original managed `wlan0` must remain available, and presence alone proves neither association nor RX. [Driver lifecycle](pw6-vendor-monitor-lifecycle.md) |
| Baseline and privileges | The Kindle executable reported ARM, 32-bit pointers, effective UID 0, and a successful AF_PACKET socket open. The read-only baseline covered interface state, hardware types, addresses, routes, regulatory information, and driver event categories. It found an associated `wlan0`, no monitor interface and no recovery marker. Current peer reachability on the eventual test WLAN and physical restart access still need confirmation. [Sanitized baseline](../../artifacts/hardware/vendor-rx.h64eyU/before.sanitized.txt) · [Target report](../../artifacts/hardware/vendor-rx.h64eyU/report.json) |
| Recovery | The flag changes before firmware completion. A numeric errno can come from the driver or the WEXT path and supplies no proof of rollback. A returned enable can be reversed once if the driver is responsive. A timeout leaves the marker in place and stops further IOCTLs. Monitor removal, baseline state, matching association and ordinary peer reachability are required before clearing the marker. A driver hang can block the local terminal. Keep physical restart available. [Recovery procedure](pw6-vendor-monitor-rx.md#single-active-run) |

The runner blocks absent width information. Direct `iw` channel definition is preferred. The associated BSS cache is used only when it explicitly identifies the same BSSID and frequency and its HT/VHT operation information supports 20 MHz. A shared channel can be arranged manually on a controlled access point by choosing fixed **20 MHz**, selecting **channel 36 (5180 MHz)** if permitted locally, and associating both devices to that radio. A locally permitted 2.4 GHz alternative such as channel 6 uses the same fixed width. Confirm both endpoints' actual channel and width. Any active run requires separate explicit approval after the readiness checks pass.

## Active experiment on channel 6, 2026-12-12

**VENDOR_MONITOR_PARTIALLY_VERIFIED.** The Kindle registered `radiotap0` and received 152 matching 802.11 data-type frames in 20.028 seconds. All eight retained samples were subtype 4 (Null Data), leaving payload-bearing data RX unverified. The run observed zero matching management frames. The Mac sent ordinary pings to the lab gateway through `en0` throughout the attempt and received 96 of 96 replies. [Kindle report](../../artifacts/hardware/vendor-rx.zw23WL/report.json)

Both WEXT requests returned kernel status 0 and the driver's `set monitor config success` response. The phase log recorded registration, capture readiness, removal, and completed restoration. The runner preserved the original association and frequency, matched the normalized network baseline, and reached the Mac again through `wlan0`. The before and after readbacks differ only in the elapsed IPv6 address lifetimes. The recovery marker was cleared, and MTP readback verified `probe_exit=0`. [Phase log](../../artifacts/hardware/vendor-rx.zw23WL/phase.txt) · [Run status](../../artifacts/hardware/vendor-rx.zw23WL/status.txt) · [Before](../../artifacts/hardware/vendor-rx.zw23WL/before.sanitized.txt) · [After](../../artifacts/hardware/vendor-rx.zw23WL/after.sanitized.txt)

## Experiment capability matrix

| Capability | Result | Evidence |
| --- | --- | --- |
| Vendor activation ABI | Exercised on target | One ARM32 WEXT `0x8bef` enable request, `MONITOR 1 6 20 0`, on `wlan0`. [ABI report](pw6-vendor-monitor-abi.md) |
| IOCTL acceptance | Observed | Enable returned kernel status 0 and the driver's success response. |
| Monitor netdev registration | Verified | The phase log recorded `monitor_netdev_seen` and `monitor_ready`. |
| Radiotap interface type | Verified | Capture used `radiotap0`, hardware type 803. |
| Raw management RX | Inconclusive | Zero matching management frames during the capture. |
| Raw data RX | Partially verified | 152 matching data-type frames. The eight retained samples were all Null Data. |
| Valid Radiotap metadata | Verified for sampled fields | All eight retained samples passed fixed-header and selected-field validation and reported 2437 MHz. All eight reported 0 dBm, leaving signal accuracy unverified. |
| TSFT presence | Observed | The runner retained 64 TSFT samples. |
| TSFT progression | Observed | All 63 adjacent 32-bit modular deltas were nonzero. They ranged from 1,635 to 944,596 µs. |
| Vendor deactivation | Verified | One `MONITOR 0 6 20 0` request returned kernel status 0 and the driver's success response. The monitor interface was then confirmed absent. |
| Vendor monitor netdev removal | Verified | The phase log recorded `monitor_netdev_removed` and the final check confirmed absence. |
| Managed Wi-Fi restoration | Verified | The runner confirmed matching normalized network snapshots, the same association and frequency, and a successful direct peer ping. |
| Recovery marker resolution | Cleared | The report recorded `completed_and_restored` with `recovery_marker_present=false`. |
