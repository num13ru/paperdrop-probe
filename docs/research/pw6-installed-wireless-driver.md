# PW6 installed wireless driver analysis

## Inventory and identity

KUAL inventory run `driver.YXlOA3` completed with exit status 0 on firmware 5.17.1.0.4. The running kernel was `5.15.41-lab126`. `wlan0` linked to the `wlan` platform driver, whose module symlink resolved to `wlan_drv_gen4m`. The probe found one candidate in the running kernel tree at `/lib/modules/5.15.41-lab126/extra/wlan_drv_gen4m.ko`. A separate MTP download matched the copy byte for byte. [KUAL status](../../artifacts/hardware/driver.YXlOA3/status.txt) · [Collected inventory](../../artifacts/hardware/driver.YXlOA3/report.json)

| Field | Observation |
| --- | --- |
| Installed file | 2,783,824 bytes, ELF32 little-endian ARM EABI5 relocatable, 14,902 ELF symbols and no DWARF `.debug_info` section |
| SHA-256 | `bf1fac240009ac90057377642331791079f07dee0ef48844bdae5766cb9044eb` |
| Source version | `FBF9B00D95DAD064F175DA4` in both loaded sysfs and file `.modinfo` |
| Build identity | ELF `vermagic` reports `5.15.41-lab126 SMP preempt mod_unload modversions ARMv7 p2v8`. No GNU build ID was found in the copied ELF or through module sysfs |
| Dependencies and provenance | `cfg80211`, `wmt_drv`, `wmt_chrdev_wifi`. The module is marked `O` in sysfs and declares `Dual BSD/GPL` in `.modinfo` |
| Version and parameters | The live `version` attribute and `parameters` directory were absent. This is separate from the reported source version |
| Live symbols | `/proc/kallsyms` listed 7,516 module symbol records. The inventory saved names and types with addresses removed. Several monitor functions identified statically were also found in that live list |

The loaded source version, driver module link, matching live symbols and unique running-kernel path tie the file to the installed driver. The SHA-256 identifies the local disk copy. Memory contents were outside the collection scope.

## Live declarations and observability

- `nl80211` still reports one managed `wlan0` on `phy0`, with the same advertised mode and command scope as the earlier runs. `iwpriv` listed private Wireless Extensions declarations successfully, including a generic driver entry. The listing exposed no separately named monitor operation. No private operation was invoked. The PHY report has no vendor command or event list, so it leaves the live vendor Netlink table unresolved. [Collected inventory](../../artifacts/hardware/driver.YXlOA3/report.json)
- The collector saw `/proc/wlan`, `/proc/net/wlan`, `/proc/net/wlan0`, vendor Wi-Fi log and WMT classes, and a tracefs event listing under `/sys/kernel/debug/tracing`. It read directory entries and checked trace-node existence. Trace contents and hardware events were outside the test scope. [Collected inventory](../../artifacts/hardware/driver.YXlOA3/report.json)
- `modinfo -F firmware` returned successfully with no declarations. `/lib/firmware` contained `WIFI_RAM_CODE_soc2_1_2_1.bin` and `soc2_1_ram_wifi_2_1_hdr.bin`, plus `WMT_SOC.cfg`, `WMT_STEP.cfg` and `wifi.cfg`. The ELF contains CONNAC firmware-name construction code and the `WIFI_RAM_CODE_soc2_1` prefix. These identify candidates. The active image, radio firmware version and physical chipset SKU remain unresolved. [Collected inventory](../../artifacts/hardware/driver.YXlOA3/report.json)

## Static analysis

LLVM 21.1.8 `llvm-readelf`, `llvm-nm` and ARM `llvm-objdump` were used to check the ELF header, `.modinfo`, table relocations and calls. REA with Hopper independently found the four monitor procedures in the copied ARM module, evidence `ev_a6308e07f661030d7415c1094e7e036964e81ff4d3794a31aa73478995f4bd55`. The relocation-backed observations below establish code and table membership. They describe compiled behavior under the relevant branches, with live execution of those branches still untested.

| Path | Installed binary evidence | Limit |
| --- | --- | --- |
| Standard wireless operations | Relocations within `mtk_cfg_ops` point to interface addition, management frame registration and TX, remain-on-channel and channel-switch handlers, and IBSS join/leave | Phase 0.5 exercised standard monitor creation. The matching Amazon kernel gates the request by the wiphy mode bitmask before the driver callback. Neither other operations nor channel-switch timing were exercised |
| Private sniffer control | `wlanDoIOCTL` dispatches to `priv_support_driver_cmd`, which calls `priv_driver_cmds`. The private command table contains `priv_driver_set_monitor`. Its function relocations reference `wlanoidSetMonitor`, which calls `wlanSendSetQueryCmd` | This is an installed private handler and command path to firmware. No documented PW6 invocation, firmware acceptance, or live monitor netdev was demonstrated |
| Monitor netdev and receive flow | The monitor work handler calls `alloc_netdev_mqs`, `register_netdev` and `unregister_netdev`. The RX dispatch `nicRxProcessRFBs` calls `nicRxProcessMonitorPacket`, which calls the MCS and VHT Radiotap helpers | This is compiled monitor reception and header synthesis. Delivered management/data classes still need live evidence |
| Radiotap timing | In `nicRxProcessMonitorPacket`, the ARM instructions set Radiotap presence bit 0 and copy a 32-bit RX record value into the low word of the eight-byte TSFT field, leaving the high word zero. This matches the descriptor-to-TSFT packing in the related Gen4m source | Static packing establishes the reported width. The actual firmware clock, units, resolution, continuity, wrap and suitability for AWDL remain unmeasured |
| Monitor TX and managed TX | The monitor netdev ops table has relocations only for `wlanMonOpen` and `wlanMonStop`. The ordinary managed netdev table has a separate `wlanHardStartXmit` callback | The monitor netdev supplies no transmit callback. The managed data path does not establish a general raw 802.11 TX path. The investigation did not identify one elsewhere in the module |
| Management RX and TX | `kalIndicateRxMgmtFrame` calls `cfg80211_rx_mgmt_ext`. The standard operations table wires separate management-frame register/update and TX handlers | The API is relevant to AWDL action frames. Registration of the needed frames, delivery, firmware behavior and independent RF observation remain untested. Payload data is a separate capability |
| Vendor Netlink | The module contains a vendor operations table and event table. Reviewed relocations include channel-list and RSSI-monitoring handlers. The latter is a signal-level operation | The tables establish compiled features. The probe did not resolve which vendor command IDs are published at runtime or find a vendor Netlink handler for the Radiotap sniffer in the inspected table |

Amazon's matching kernel archive explains the standard interface-mode rejection and the platform glue. It omits the Gen4m implementation. Related source supports interpretation of the binary and supplies the TSFT hypothesis. It leaves the installed build option values and firmware command semantics unresolved. [Exact-release source](pw6-vendor-source.md) · [Related source comparison](pw6-vendor-wireless-references.md)
