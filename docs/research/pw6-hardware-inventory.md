# Paperwhite 6 hardware inventory

## Evidence available on 2026-12-11

| Property | Observation | Evidence |
| --- | --- | --- |
| Host | Apple Silicon and macOS 27.2.1 (26B131) | Measured locally |
| PW6 model and firmware | Firmware 5.17.1.0.4, build `sangria_bellatrix4-435197`. Device tree model `MT8113 Bellatrix device` | `/etc/prettyversion.txt`, `/etc/version.txt`, device tree |
| CPU and kernel | `armv7l`, two visible ARMv7 processors, CPU part `0xd03`, NEON and VFPv4, Linux 5.15.41-lab126 | `uname`, `/proc/cpuinfo` |
| Userspace ABI | ELF32 little-endian ARM EABI5 hard-float, glibc 2.20 and loader `/lib/ld-linux-armhf.so.3`. The static ARMv7 musl probe ran successfully as UID 0 with `CAP_NET_RAW` and `CAP_NET_ADMIN` | Shell ELF header, `getconf`, probe report |
| Radio chipset, driver, bus and firmware | `wlan0` binds to the `wlan` platform driver with modalias `platform:CONNAC`, module `wlan_drv_gen4m`, vendor `wmt` modules and `cfg80211`. The exact chipset, underlying physical bus and firmware version remain unconfirmed | Sysfs platform link, loaded modules and kernel config |
| Wi-Fi capabilities | `phy0` advertises 2.4 and 5 GHz, IBSS, managed, AP, P2P-client and P2P-GO. Monitor mode is absent from the interface mode list and valid combinations. Managed/P2P combinations and up to two channels are advertised | `iw phy`, `iw list`, `iw reg get` |
| Bluetooth and kernel features | `CONFIG_BT` is unset and `/sys/class/bluetooth` is absent. Vendor `wmt_cdev_bt` is loaded and `CONFIG_MTK_COMBO_BT=y`. The vendor Bluetooth path and physical controller are unverified. `CONFIG_PACKET`, `CONFIG_IPV6`, `CONFIG_TUN` and Wireless Extensions are enabled. `CONFIG_CFG80211=m` and `CONFIG_MAC80211` is unset | Sysfs, kernel config, loaded modules and probe report |
| Reference Apple peer | The Mac's OS is recorded above. The iPhone OS remains pending | Host version check |

The stock kernel configuration has `CONFIG_MTK_COMBO_CHIP="MT6620"` and leaves `CONFIG_MTK_COMBO_CHIP_MT7668` unset. Those are build settings. The running platform driver's generic `CONNAC` name and module list do not identify the physical part. The MT7668 attribution remains a community lead. [MobileRead PW6 thread](https://www.mobileread.com/forums/showthread.php?t=370470)

Reference repo revision `a4c9ca8` in `/Users/user/GIT/rust_x11_hello` records the earlier static run in `docs/benchmarks/framebuffer-compression.md` under “Paperwhite 6 decoder results,” and the board name in `docs/archive/mxcfb-manual-validation.md`. That run justified the candidate binary before live Kindle access.

Run `ZeoQw3` on the confirmed Kindle used the PaperPad-style KUAL launcher. `mtp-rs` verified the uploaded artifact byte for byte and returned inventory and probe exit status 0. Sanitized inventory, structured results and the run status are under the ignored `artifacts/hardware/run.ZeoQw3/` directory. [Inventory](../../artifacts/hardware/run.ZeoQw3/inventory.txt) · [Probe report](../../artifacts/hardware/run.ZeoQw3/report.json) · [Run status](../../artifacts/hardware/run.ZeoQw3/status.txt)

## Read-only collection

Use the KUAL/MTP procedure or a trusted SSH shell, as described in the README. Check for the final `[collection complete]` marker. Inspect the shell ELF header, libc files and kernel release before applying the candidate build to a different firmware or hardware variant. [README](../../README.md)

Match network device symlinks, bus identifiers, driver/module names, driver firmware metadata and device tree when identifying the radio. An empty `iw` result, absent Bluetooth sysfs class or missing device node describes the observed interface or namespace. Collect corroborating evidence before drawing a hardware conclusion. Record `iw` advertisements separately from running an interface, capturing frames or sending traffic.
