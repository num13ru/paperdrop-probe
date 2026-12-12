# PW6 vendor monitor RX test

## Decision and evidence

**Pending hardware validation.** Phase 0.8 was authorized for a single vendor-monitor exercise using an independently accessible local root terminal. The test seeks evidence of management and data reception with Radiotap, usable timestamp samples and verified restoration of managed networking. [Proposed test and scope](pw6-vendor-monitor-rx-proposal.md) · [Recovered ABI](pw6-vendor-monitor-abi.md)

On 2026-12-12, the static ARMv7 runner and KUAL preflight were installed. A separate MTP download matched the host artifact with SHA-256 `c80093351d4ad4b65ea1122acd885b8865945c783dab275f9ed0c93a85b852a0`. The operator ran the read-only preflight and reported the expected driver, a matching WEXT declaration, association on channel 36 (5180 MHz), a PHY channel available for the test, and no existing Radiotap netdev. The driver did not report the channel width. The host Mac independently reported channel 64 at 160 MHz. PaperPad communication confirms LAN reachability. The two radio observations leave the shared 20 MHz prerequisite unmet. No Phase 0.8 enable request has been submitted.

## Stage and preflight

Build the static ARMv7 binary with `scripts/build-probe.sh` and transfer it with the existing MTP workflow. Use the connected Kindle's current MTP location, prefixed with `0x`.

```sh
bash scripts/probe-mtp.sh install_vendor_rx "$kindle_usb_location"
```

The **PaperDrop Probe → Check vendor monitor prerequisites** KUAL action runs a read-only preflight. The Phase 0.8.1 build reports the installed module's SHA-256, driver identity, the WEXT declaration, socket access, ARM32 dry-run requests, association, channel, width and any existing monitor devices. It also collects the interface/address/route baseline and a limited kernel event summary. From the existing root terminal, the same launcher without arguments prints the JSON. Keep this terminal available independently of Wi-Fi, and have physical access to restart the Kindle if the kernel hangs.

```sh
sh /mnt/us/extensions/paperdrop-probe/bin/vendor-rx.sh
```

The active test requires the already-associated Kindle and the owned transmitter on the same permitted 20 MHz channel in a controlled RF setting. The runner checks the live interface width first. Its fallback reads the cached, currently associated BSS in `iw ... scan dump`, which does not initiate a scan. The fallback needs explicit operation information for the exact BSSID and frequency. A missing width blocks activation. Confirm the access point and transmitter settings independently. Use the transmitter's current per-network MAC and local IPv4 address. The peer must respond to ordinary ICMP before activation over a direct route through `wlan0`. The runner checks the exact firmware, kernel, module source version and file digest, plus the WEXT declaration, channel, PHY availability and monitor-interface absence.

## Single active run

Run the staged launcher in the local root terminal only after confirming preflight and the recovery arrangements. Set `channel`, `owned_mac` and `peer_ipv4` locally to the verified values. Use ordinary traffic from the owned transmitter on that channel during the observation window.

```sh
sh /mnt/us/extensions/paperdrop-probe/bin/vendor-rx.sh "$channel" 20MHz "$owned_mac" "$peer_ipv4"
```

The runner records the baseline and a recovery marker before requesting enable. It submits one WEXT enable on the current channel. It observes netdev appearance during the call and for up to five seconds after host completion. A host completion response and a newly registered interface of Radiotap hardware type are both required before it brings that temporary interface up for receive. The receive window is at most 20 seconds. The collector filters on the frame transmitter and saves only matching management and data metadata, plus bounded TSFT and host-arrival samples. The metadata includes the selected Radiotap channel and signal fields when present and the frame length. It saves no frame payloads or addresses. It sends a normal peer reachability check before and after the experiment and sends no experimental 802.11 frames.

When the driver remains responsive, the runner requests disable once with the same channel and width, even after an uncertain errno, capture error or interrupt. It skips disable after a recognized pre-mutation parser diagnostic only when observation shows no monitor interface. The driver worker has a 35-second userspace wait limit per request. A driver stuck in kernel I/O can outlive that limit, and the runner avoids a second state change after an unconfirmed enable. Ctrl-C asks the runner to stop reception and clean up where the driver can respond. The test ends by checking that the monitor interface is gone, baseline snapshots match, the original BSSID and frequency are present, and ordinary peer traffic works again.

If the test reports `enable_state_unknown` or `recovery_unconfirmed`, keep the recovery terminal available. The file `/mnt/us/paperdrop-probe/vendor-recovery.required` blocks a further run. Preserve the journal and check the network state. If the driver or kernel is stalled, use the device's normal physical restart procedure. After any restart, independently verify managed connectivity and monitor-interface absence before clearing the stale marker or lock. The marker is evidence of an unresolved run. Restart and manual cleanup are outside automated recovery.

## Retrieve the evidence

Reconnect USB in MTP mode. The launcher publishes its run marker before execution, and readback preserves the last completed phase even when the process did not finish. An incomplete readback returns a failing status after saving the files it could retrieve.

```sh
bash scripts/probe-mtp.sh fetch_vendor_rx "$kindle_usb_location"
```

The host report and sanitized before/after snapshots are stored in the ignored `artifacts/hardware/vendor-rx.*` directory. Treat a host completion response, a local monitor netdev, observed management frames, observed data frames, TSFT quality and post-test restoration as separate observations.
