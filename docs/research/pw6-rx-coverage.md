# PW6 RX coverage and filtering

## Milestone 0.8.1 audit

The probe opened a nonblocking `AF_PACKET` raw socket with protocol zero, then bound `ETH_P_ALL` to the new Radiotap netdev. It polled for up to 20 seconds and read into a 4096-byte buffer with `MSG_TRUNC`. The reported length could exceed the bytes in the buffer. The collector kept no socket packet count, receive-buffer drop count, or parse failure counters. It could also end early if it saw both accepted frame types and enough timing samples. [First experiment](pw6-vendor-monitor-rx-results.md#active-experiment-on-channel-6-2026-12-12)

Before a frame contributed to the histogram, the parser required a version-zero Radiotap header and at least 24 bytes after it. It then accepted only management or data with 802.11 version zero and an exact match to the Mac at address 2. That address is the transmitter for those layouts, including four-address data. The first experiment excluded the AP's beacons by transmitter, skipped control frames, and discarded failures while walking selected Radiotap fields. Its fixed minimum could also accept incomplete QoS, four-address, or HT Control headers. Missing TSFT, RSSI, or channel fields alone did not cause rejection. The reviewed collector is `crates/paperdrop-probe/src/monitor/capture.rs` at commit `b255fff`.

The saved report counted 152 accepted data-type frames and zero accepted management frames. It kept the first eight samples per accepted type. All eight data samples were Null Data. The artifact has no record of the remaining subtypes or the packets rejected upstream, so those distributions cannot be recovered. The Mac's small ICMP workload established IP traffic but did not independently identify over-the-air frame subtypes. [First experiment report](../../artifacts/hardware/vendor-rx.zw23WL/report.json)

## Collector and evidence format

The version 2 vendor report counts every userspace socket read. `valid_radiotap + invalid_radiotap` equals `socket_packets`. The valid Radiotap subtotal splits into valid, unsupported, malformed, and truncated 802.11 headers. The valid 802.11 subtotal splits into matched, unmatched, and no usable transmitter. Socket buffer truncation and the distinct-packet truncation count can overlap these totals. Linux `PACKET_STATISTICS`, when available, reports the socket's packet and drop counts, which can include packets still queued at the end of the observation. The socket statistics do not observe frames rejected before the packet socket. [Collector](../../crates/paperdrop-probe/src/monitor/capture.rs)

Complete type and subtype histograms describe decoded 802.11 headers. The parser distinguishes transmitter and receiver from source, destination, and BSSID, including four-address data and QoS. ACK and CTS contribute to the aggregate without ownership attribution. Unsupported control variants remain in their error bucket. Channel, TSFT, signal, and reported bad-FCS counts cover each valid selected Radiotap header, including reads that lack a recognized 802.11 header. `payload_capable_subtype` is a header classification. The separate body-bytes count uses reported length with header, Radiotap padding and FCS accounted for. A protected frame's body can include encryption overhead, and the collector neither decrypts nor records the body. [Frame parser](../../crates/paperdrop-probe/src/monitor/capture/frame.rs)

The launcher accepts one to three distinct, comma-separated owned transmitter addresses. The initial run uses Mac first and OpenWrt BSSID second. The report identifies them as slots 1 and 2, omits literal addresses, and stores at most four metadata samples per subtype per slot. Other frames contribute aggregate counts only. Capture uses the existing 20-second bound even when both management and data appear early. [Coverage accounting](../../crates/paperdrop-probe/src/monitor/capture/coverage.rs)

On 2026-12-12, the pinned Nix shell passed all 13 host unit tests and Clippy on macOS and Linux ARMv7. The existing build script validated a static ARM32 hard-float ELF. An independent MTP download matched the staged executable byte for byte with SHA-256 `ff072689b3a363a78ad9bc3a4e9bc4000e51e17b78767b6021ac517034b80606`.

## Installed driver RX path

The copied `wlan_drv_gen4m.ko` matches the tested SHA-256 `bf1fac240009ac90057377642331791079f07dee0ef48844bdae5766cb9044eb`. In `nicRxProcessRFBs`, a monitor-mode branch calls `nicRxProcessMonitorPacket` at `.text+0x3c60c` and returns to the RX loop. The normal data and management calls use separate paths. In the monitor handler, `.text+0x3af90..0x3afa0` fills the RX record and checks a descriptor flag mask of `0x06`. The branch at `.text+0x3afa4..0x3afb4` reads the first halfword at the frame pointer, extracts frame-control type bits 2–3, and requires type 2 (Data). Both failed checks lead to the RX-record return path at `.text+0x3b2dc..0x3b304`, before Radiotap construction or socket delivery. [Installed module provenance](pw6-installed-wireless-driver.md#static-analysis)

For accepted records, the handler constructs Radiotap at the frame pointer, sizes the `skb` from the descriptor length and Radiotap length (`.text+0x3b18c..0x3b1dc`), and signals the RX queue. `kalRxIndicateOnePkt` selects the monitor netdev in monitor mode and contains `netif_rx` and `netif_rx_ni` calls. This establishes host-side management and control exclusion in the identified monitor branch. The flag mask's descriptor semantics, firmware and hardware filters, and any additional conditions on protected, unicast or multicast data remain unresolved. The normal management indication path uses `cfg80211_rx_mgmt_ext` and supplies no evidence of delivery through `radiotap0`. REA records `ev_6cc0bb0e099baac98b49a193b21ba52087038f471b49b17e1f8e27caeb759036` and `ev_4866ca6e8f6538bbde949a0f3d7b76caaf2895fa2f32804a0baa26bfbca69df2` cover the two monitor procedures, with branch targets corroborated by relocated ARM disassembly. [Driver lifecycle](pw6-vendor-monitor-lifecycle.md)

## OpenWrt reference assessment

The operator reported a Xiaomi Mi Router 4C with MT7628AN, OpenWrt 24.10.8 and Linux 6.6.144, using `mt7603e`, `mt76`, `mac80211`, and `cfg80211`. `phy0-ap0` serves `PaperDrop-Lab` on channel 6 at HT20. The PHY lists `monitor` as an interface mode. Its reported hardware interface combinations list AP and a single channel, with monitor concurrency unestablished. The tool inventory reported no packet-capture executable. `/tmp` had 28.2 MiB free and reported available RAM was about 12.6 MiB. No concurrent capture or Radiotap delivery has been verified on the router.

This PHY transmits the AP's own beacons and downlink traffic. Local counters or frames copied on that same PHY cannot independently establish their transmission over the air. A separately approved observer would need a distinct receiver for that evidence. The first Kindle run uses the AP configuration and local traffic logs, with reference capture unavailable.

## Operator runbook

1. **Mac, prepare the build.** Run the synthetic tests and Clippy in the pinned Nix shell. Build the static ARMv7 binary with `scripts/build-probe.sh` and install it with `scripts/probe-mtp.sh install_vendor_rx`. Read the installed binary back and compare it byte for byte with the host build. Expect a verified transfer. Resolve a transfer or build failure before moving to the Kindle terminal.
2. **Kindle, check prerequisites with USB unplugged.** Open KTerm as root. `id -u` should print `0`. `iw dev wlan0 link` should show `PaperDrop-Lab` and 2437 MHz, with the AP's current BSSID. Run `ip route get MAC_WIFI_IPV4`, then `ping -I wlan0 -n -c 1 -W 2 MAC_WIFI_IPV4`. Expect `dev wlan0` without a gateway and a reply. Run `sh /mnt/us/extensions/paperdrop-probe/bin/vendor-rx.sh` with no arguments. Expect `preflight_only`. Reconnect in MTP mode so Codex can verify schema 2, the stock driver and firmware fingerprint, HT20 width evidence, socket access, the clean baseline, and the absence of a recovery marker. Report discrepancies and hold the active run.
3. **Mac, verify the peer and prepare traffic.** Confirm macOS shows `PaperDrop-Lab` and `en0` has the intended private Wi-Fi address and IPv4. Check `route -n get -ifscope en0 192.168.50.1` and verify `interface: en0`. Compare the AP's live BSSID and channel with the Kindle's link. Confirm that the operator can reopen the root terminal with USB unplugged and has physical restart access. Present a command with the actual current addresses and request approval for one session.
4. **Mac, start the workload after approval.** Use the HTTP workload below. Keep its process running until the Kindle command exits. Tell the operator to start only after seeing a successful response on the verified Wi-Fi path. If traffic fails before the start, hold activation. Keep workload and device timestamps for correlation and allow for clock differences.
5. **Kindle, run once on signal from Codex.** Unplug USB and keep KTerm visible. Execute the exact approved command in the form below. Expect the monitor-ready message and return to the shell. Report errors, a hang, or the completion message. Preserve the recovery marker and the latest-run pointer if recovery is uncertain. Use the existing physical restart procedure if the device hangs, then verify managed Wi-Fi before any further experiment. [Recovery procedure](pw6-vendor-monitor-rx.md#single-active-run)
6. **Mac, retrieve evidence.** Once the command has ended, stop the workload and have the operator reconnect in MTP mode. Fetch with `scripts/probe-mtp.sh fetch_vendor_rx`. Verify a new run directory, phase order, schema, counter totals, deactivation, direct peer reachability, and marker clearance. Preserve partial readback and classify recovery as uncertain if those checks are incomplete. One approval covers one activation attempt.

```sh
sh /mnt/us/extensions/paperdrop-probe/bin/vendor-rx.sh 6 20MHz MAC_WIFI_ADDRESS,OPENWRT_BSSID MAC_WIFI_IPV4
```

### Workloads

| Workload | Controlled stimulus and evidence |
| --- | --- |
| AP beacons | Leave the AP operating on channel 6 at 2437 MHz, HT20, for the full capture. Use the current `phy0-ap0` BSSID as owned slot 2. Record the beacon interval if reported. The current inventory did not give an interval. |
| Idle Mac | Keep the Mac associated without added traffic for a separate, approved bounded capture. Compare Null Data and QoS Null against the loaded interval. |
| ICMP | To reproduce the earlier comparison, use `ping -n -b en0 -S MAC_WIFI_IPV4 -i 1 -t 120 192.168.50.1`. Record transmit and reply counts and elapsed time. |
| HTTP | Use one HTTP/1.1 GET per second from Mac to `http://192.168.50.1/` over `en0`. A read-only trial returned HTTP 200 and 664 bytes, with the expected Wi-Fi source and gateway destination. Log times, status, endpoints and byte counts and discard the response body. The workload provides ordinary uplink request and downlink response data. The request log alone cannot pair an encrypted radio frame with a particular HTTP exchange. |
| Natural management | A normal owned Mac reassociation can produce association and authentication traffic. It requires separate approval and is outside the initial HTTP and beacon run. |

```bash
for ((request=1; request<=180; request++)); do
    printf '%s request=%d ' "$(date -u +%FT%TZ)" "$request"
    curl --noproxy '*' --interface if!en0 --http1.1 --connect-timeout 2 --max-time 3 \
        --fail --silent --show-error --output /dev/null \
        --write-out 'status=%{http_code} local=%{local_ip} remote=%{remote_ip} bytes=%{size_download}\n' \
        http://192.168.50.1/
    sleep 1
done
```

## Readiness and active result

The 0.8.2 read-only preflight completed with schema 2 and exit status 0. It verified the same target fingerprint, ARM32, effective UID 0, packet socket access, an associated `wlan0` on channel 6 at 2437 MHz, and 20 MHz width from the associated BSS operation data. The baseline was complete, with no monitor netdev or recovery marker. Both monitor requests were dry runs. The Kindle's direct `wlan0` ping to the Mac passed, and the Mac's route and neighbor entry for the Kindle were on Wi-Fi `en0`. [Read-only report](../../artifacts/hardware/vendor-rx.zyB11f/report.json)

The operator confirmed physical restart access and approved one run. The Kindle issued `MONITOR 1 6 20 0` and `MONITOR 0 6 20 0` once each. Both WEXT calls returned kernel status 0 and the driver's success string. The phase log records `radiotap0` registration, capture readiness, removal, and completed restoration. The runner preserved the original association and frequency, reached the Mac through `wlan0`, matched the normalized network baseline, and cleared the recovery marker. The sanitized snapshots differ only in elapsed IPv6 address lifetimes. MTP readback verified `probe_exit=0`. [Active report](../../artifacts/hardware/vendor-rx.1KE7Bu/report.json) · [Phase log](../../artifacts/hardware/vendor-rx.1KE7Bu/phase.txt) · [Before](../../artifacts/hardware/vendor-rx.1KE7Bu/before.sanitized.txt) · [After](../../artifacts/hardware/vendor-rx.1KE7Bu/after.sanitized.txt)

**RX_COVERAGE_PARTIALLY_VERIFIED.** The Kindle read 343 packets from `radiotap0` over 20.111 seconds. All 343 passed the selected Radiotap and 802.11 header checks. `PACKET_STATISTICS` reported 343 packets and zero drops. There were no truncated reads, unsupported or malformed headers, or packets without a usable transmitter. All 343 carried channel, TSFT, and RSSI fields. The 11 retained samples showed 2437 MHz and 0 dBm. The runner retained 64 timing samples with 63 nonzero modular deltas. RSSI accuracy remains unverified. [Active report](../../artifacts/hardware/vendor-rx.1KE7Bu/report.json)

| Data subtype | All decoded | Mac, slot 1 | AP, slot 2 | Unmatched |
| --- | ---: | ---: | ---: | ---: |
| Data | 18 | 0 | 0 | 18 |
| Null Data | 81 | 81 | 0 | 0 |
| QoS Data | 241 | 241 | 0 | 0 |
| QoS Null | 3 | 3 | 0 | 0 |
| **Total** | **343** | **325** | **0** | **18** |

The Mac received 165 HTTP 200 responses of 664 bytes each from OpenWrt over `en0`. The workload logged successful requests from 11:00:44 through 11:03:38 Moscow time. The Kindle recorded capture from 11:02:50.147 to 11:03:10.260. Comparing the recorded clocks, 18 requests fall wholly within the capture after excluding requests in the two boundary seconds. All 241 Mac QoS Data frames had the Protected flag and bytes beyond the MAC header. Four retained samples were 102–177 bytes. This establishes protected, payload-capable data RX from the owned Mac. The workload and metadata support the correlation, while the encrypted frame bodies remain uninterpreted. The 18 unmatched Data frames were protected and had body bytes. Their transmitter identity was intentionally omitted and cannot be attributed to the AP. [Mac workload log](../../artifacts/hardware/rx-workload.RR3DWk/http.log)

There were zero management and control frames in the aggregate before ownership filtering. Every socket read decoded and the socket reported zero drops. The aggregate counts agree with the confirmed host-side data-type gate. The AP configuration establishes the expected beacon source, while the run lacks independent over-the-air evidence of the beacon or control traffic during capture. That keeps firmware and hardware filtering unresolved. A separate same-channel observer would establish beacon presence for a follow-up that specifically needs live corroboration of this gate. [Installed driver RX path](#installed-driver-rx-path)

## Capability matrix

| Capability | Expected in the first 0.8.2 workload | Observed on PW6 | OpenWrt reference |
| --- | --- | --- | --- |
| Beacon RX | AP is configured to beacon | Zero. Host monitor type gate excludes management. | AP configuration only |
| Probe Request and Response RX | No controlled probe workload | Zero. Host monitor type gate excludes management. | Unobserved |
| Association RX | No planned reassociation | Zero. Host monitor type gate excludes management. | Unobserved |
| Authentication RX | No planned reassociation | Zero. Host monitor type gate excludes management. | Unobserved |
| Action frame RX | No controlled Action traffic | Zero. Host monitor type gate excludes management. | Unobserved |
| Data RX | HTTP request and response carry application data | 18 unmatched frames with body bytes. | No independent trace |
| QoS Data RX | HTTP request and response carry application data | 241 Mac frames with body bytes. | No independent trace |
| Null Data RX | Normal station traffic may include it | 81 Mac frames. | Unobserved |
| QoS Null RX | Normal station traffic may include it | Three Mac frames. | Unobserved |
| Control RX | Ordinary Wi-Fi exchanges may involve control frames | Zero. Host monitor type gate excludes control. | Unobserved |
| Protected data RX | WPA2-CCMP WLAN | 259 decoded protected data frames with body bytes, including 241 from the Mac. | No independent trace |
| Multiple transmitter RX | AP and Mac are configured as distinct owned slots | The Mac slot had 325 and the AP slot had zero. Eighteen frames were unmatched. Two owned sources remain unverified. | Unobserved |
| Radiotap validity | Hardware type 803 | All 343 passed fixed-header and selected-field checks. | Unobserved |
| TSFT availability | Sampled across the capture | Present in all 343. Retained 64 samples with 63 nonzero modular deltas. | Unobserved |
| RSSI availability | Record presence and value | Present in all 343. Eleven retained samples reported 0 dBm. Accuracy remains unverified. | Unobserved |
| Managed Wi-Fi recovery | Original link, peer and baseline restored | Verified after monitor removal and marker clearance. | Not applicable |
