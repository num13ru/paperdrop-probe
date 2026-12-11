# PW6 temporary monitor-interface test

## Result on 2026-12-11

**NO-GO for the stock monitor-based AWDL path.** On PW6 firmware 5.17.1.0.4 with `wlan_drv_gen4m`, the explicitly invoked Rust test asked `phy0` to add `pdmon0` while preserving the existing managed `wlan0`. The operator used the same launcher from the verified local root terminal. The creation command returned exit status 161 and `command failed: Operation not supported (-95)`. No monitor interface appeared. The before and after network snapshots matched, and the runner stopped at creation. Frame reception and Radiotap timing were therefore untested. [Probe report](../../artifacts/hardware/monitor.hjkhLa/report.json) · [Driver response](../../artifacts/hardware/monitor.hjkhLa/create.sanitized.txt)

The two sanitized snapshots are byte-identical. They cover interface state, addresses, routes and regulatory information. The experiment did not exercise traffic continuity or recovery after successful activation. [Before](../../artifacts/hardware/monitor.hjkhLa/before.sanitized.txt) · [After](../../artifacts/hardware/monitor.hjkhLa/after.sanitized.txt)

A separate MTP download matched the verified static ARMv7 host build byte for byte. The experiment binary's SHA-256 was `0e7206b7fa502da6468b1d38e65cffd3e1174ec2a273a75d49d45ea4e259d2c4`.

### Driver investigation

The device bound `wlan0` to the vendor `wlan` platform driver with the `CONNAC` modalias. Its PHY advertised `new_interface`, with `monitor` absent from the interface mode list. In upstream Linux 5.15.41, the generic `nl80211` creation path returns `EOPNOTSUPP` for a missing add-interface callback or a type disallowed by `cfg80211_iftype_allowed`. For this request, the latter check consults the registered `wiphy->interface_modes` bitmask before calling the driver. This explains how the observed mode list can reject the request. The exact return site in Amazon's build was not traced, and the exact vendor module source was not verified. [PW6 hardware inventory](pw6-hardware-inventory.md) · [Linux 5.15.41 creation path](https://github.com/gregkh/linux/blob/v5.15.41/net/wireless/nl80211.c#L3954-L4008) · [Linux 5.15.41 mode check](https://github.com/gregkh/linux/blob/v5.15.41/net/wireless/util.c#L2263-L2284)

A related public MediaTek Gen4m branch sets its `wiphy` interface mask during registration and gates a separate sniffer implementation on `CFG_SUPPORT_SNIFFER`. The comparison illustrates how Gen4m builds can differ in their monitor support. The tested Kindle result comes from its own mode list and kernel response. [Gen4m wiphy registration](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_init.c#L3032-L3038) · [Gen4m sniffer build guard](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_init.c#L2390-L2399)

## Preconditions

Phase 0.5 requires approval for a temporary wireless interface and an independent recovery shell for the duration of the test. Use the existing on-device terminal, confirm it is interactive and `id -u` reports `0`, and keep it available. Run only on the owned Kindle, and use an owned transmitter in a controlled RF setting for any capture. [Milestone 0.5 plan](<../Milestone 0.5 — Monitor Mode Feasibility.md>)

The recorded `phy0` modes omit monitor and the advertised combinations omit managed-plus-monitor. The test asks the driver once, using the PHY currently associated with the existing managed `wlan0`. It saves the exact `iw` error if creation fails. [PW6 hardware inventory](pw6-hardware-inventory.md)

## Stage and run

Build the ARMv7 binary with `scripts/build-probe.sh` and transfer it with the existing MTP tool. Set `kindle_usb_location` to the current Kindle location from `mtp-rs devices --json`, prefixed by `0x`. For an existing read-only installation, transfer the monitor-enabled binary and launcher before publishing the expanded menu.

```sh
bash scripts/probe-mtp.sh install_monitor "$kindle_usb_location"
```

Unplug USB and select **PaperDrop Probe → Test temporary monitor interface** in KUAL. If opening KUAL would close the recovery terminal, invoke the same launcher from that terminal in the background. Both invocations check creation and activation. For the passive capture step, run the launcher from the terminal with the owned Apple transmitter's current over-the-air MAC address as the final argument. Keep the existing radio channel and regulatory configuration. Use the owned Apple device on that channel during the capture window.

```sh
sh /mnt/us/extensions/paperdrop-probe/bin/monitor.sh &
```

The Rust test saves before and after interface, address, route and regulatory snapshots. It attempts to add `pdmon0`, brings it up if creation succeeds and checks that the driver reports monitor mode. Given a transmitter address, it waits up to 20 seconds for a matching 802.11 frame with a Radiotap header. It reports frame type and TSFT timing when present. Wi-Fi can briefly disconnect or degrade even when `wlan0` stays in managed mode.

## Verify recovery and evidence

The probe attempts to remove the temporary interface it created. A command time limit or an unresponsive driver can leave the result of interface creation uncertain. An unkillable process or an unresponsive kernel can prevent cleanup even with a local terminal. Compare the final managed-interface state and addresses/routes with the baseline, allowing for normal changes such as address lifetimes. Confirm Kindle Wi-Fi still works as it did before the test. If the run reports `cleanup_failed`, `driver_state_unknown` or `unexpected_interface_present`, keep the recovery shell open. Check `iw dev` before taking any recovery action. Delete `pdmon0` only after confirming that it is the test interface and was absent from the baseline.

```sh
iw dev pdmon0 del
iw dev
ip link show wlan0
ip route show
```

After the run finishes, reconnect USB and fetch the evidence into the ignored `artifacts/hardware/` directory. The fetch sanitizes the snapshots and saves the command results and report. Keep the original Kindle snapshots private.

```sh
bash scripts/probe-mtp.sh fetch_monitor "$kindle_usb_location"
```

An absent monitor interface after a rejected creation can establish that the standard path failed without a cleanup mutation. A successful activation needs captured 802.11 frames with Radiotap to satisfy the reception criterion.
