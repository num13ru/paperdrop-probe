# PW6 vendor monitor RX results

## Phase 0.8.1 readiness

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

## Experiment capability matrix

| Capability | Result | Evidence |
| --- | --- | --- |
| Vendor activation ABI | Static reconstruction, live declaration and on-device dry-run serialization | The target serialized both reconstructed ARM32 requests. No active invocation. [ABI report](pw6-vendor-monitor-abi.md) · [Target report](../../artifacts/hardware/vendor-rx.h64eyU/report.json) |
| IOCTL acceptance | Not tested | No active request |
| Monitor netdev registration | Not tested | Deferred worker identified statically |
| Radiotap interface type | Not tested | Hardware type 803 identified statically |
| Raw management RX | Not tested | No matching frame observation |
| Raw data RX | Not tested | No matching frame observation |
| Valid Radiotap metadata | Not tested | Static header generation only |
| TSFT presence | Not tested | Static field packing only |
| TSFT progression | Not tested | No live timing series |
| Vendor monitor netdev removal | Not tested | Disable path traced statically |
| Managed Wi-Fi restoration | Not tested | No enable, disable, or recovery needed yet |
| Recovery marker resolution | Marker absent | On-device preflight observed no pending recovery marker |
