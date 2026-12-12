# PW6 wireless driver source provenance

## Amazon source release

Amazon's source notice lists `Kindle_src_5.17.1.0.4_4351970007.tar.gz` under **Kindle Paperwhite (12th Generation)**. The separate `4351960007` archive belongs to the Kindle (11th Generation, 2024 release). The source release's firmware and build agree with the live PW6 inventory, which recorded firmware 5.17.1.0.4 and `sangria_bellatrix4-435197`. The matching release identifies the source bundle. Correspondence with the installed wireless module still depends on finding its source and build configuration. [Archived Amazon source notice](https://web.archive.org/web/20250508190001id_/https://www.amazon.com/gp/help/customer/display.html?nodeId=200203720) · [PW6 hardware inventory](pw6-hardware-inventory.md)

The archive linked from the notice is served by Amazon S3. The object response reports 481,873,619 bytes, last modified 2024-12-09 09:27:36 UTC, and multipart ETag `9d1a2c02df42991bf9b45542738ceaee-58`. The live Amazon source notice returned HTTP 503 during this investigation. Archived notices from May 2025, February 2026, and October 2026 agree on the download URL. [Amazon source bundle](https://s3.amazonaws.com/kindledownloads/Kindle_src_5.17.1.0.4_4351970007.tar.gz)

| Archive | Bytes | SHA-256 |
| --- | ---: | --- |
| `Kindle_src_5.17.1.0.4_4351970007.tar.gz` | 481,873,619 | `c9fc8701698a005299a86cf7988c5809afbdae2dc294489dae3ca31d974ba3c6` |
| `gplrelease/linux-5.15.tar.gz` | 218,261,866 | `72c28d5dfe4595d3c73a75b575dffe49c8adcd5aadc48d5209701b7cccf8e11b` |

Recomputing the archive's multipart ETag from 58 ranges using Amazon's 8 MiB part boundaries matched the published S3 ETag. SHA-256 values were computed locally. Both archives listed successfully with `tar -tzf` and were inspected offline. The outer bundle has 110 entries and the Linux archive has 87,257 entries.

## Kernel and board correspondence

The bundle's `gplrelease/linux-5.15.tar.gz` contains a `Makefile` declaring Linux `5.15.41`. `arch/arm/configs/mt8113-bellatrix-v4_defconfig` sets `CONFIG_LOCALVERSION="-lab126"`, `CONFIG_CFG80211=m`, `CONFIG_MTK_COMBO=y`, `CONFIG_MTK_COMBO_BT=y`, and `CONFIG_MTK_COMBO_WIFI=y`. Those settings agree with the live kernel release and the observed cfg80211 module and MediaTek combo stack. The separate `sangria_defconfig` sets `CONFIG_CFG80211=y` and explicitly selects `CONFIG_MTK_COMBO_CHIP_CONSYS_8512=y`. Its settings differ from the live Kindle. This comparison checks the relevant settings and leaves the complete build configuration unverified. [PW6 hardware inventory](pw6-hardware-inventory.md)

The board tree `arch/arm/boot/dts/mediatek/mt8113-sangria.dts` declares `model = "MT8113 Bellatrix device"`. It includes `mt8113-bellatrix-v3.dtsi`, whose `mediatek,mt8110` and `mediatek,mt8512` compatible strings also appear on the device. Its inherited `mt8110.dtsi` describes a platform Wi-Fi node with the generic `mediatek,wifi` compatible. These entries identify the board and SoC family. Radio silicon identification requires separate evidence. [PW6 hardware inventory](pw6-hardware-inventory.md)

## Wireless source coverage

| Component | Evidence in the release |
| --- | --- |
| Linux cfg80211 and nl80211 | `net/wireless/nl80211.c:2037` advertises `NEW_INTERFACE` for a registered `add_virtual_intf` callback. Its creation path at lines 4197–4227 checks the requested interface type before calling the driver. `net/wireless/util.c:2438` reads the `wiphy->interface_modes` bitmask. The PW6's advertised command and mode list agree with a rejection in this generic check. [Phase 0.5 result](pw6-monitor-test.md) |
| Board connectivity configuration | `drivers/misc/mediatek/connectivity/Kconfig` contains a generic combo-chip choice. The Bellatrix v4 defconfig enables the combo stack without explicitly selecting a chip. The menu includes MT6620 and MT7668, and labels alone leave the physical radio identity unresolved |
| MediaTek platform glue | `drivers/misc/mediatek/connectivity/Makefile:28–32` builds `connadp` from `common/connectivity_build_in_adapter.c` and `common/wmt_build_in_adapter.c`. The latter describes a bridge to `wmt_drv.ko`. The exact-release source includes this platform bridge, plus a separate upstream `mt76` driver family |
| Installed Gen4m driver and firmware interface | The full inventory showed no identifiable `wlan_drv_gen4m` source, build file or module. The outer `gplrelease/modules-out-of-tree/` directory had no members. The searched wireless source, connectivity glue and board files yielded no exact Gen4m sniffer build flags, board radio configuration blobs or Gen4m firmware command definitions |

Use the Amazon kernel source to interpret cfg80211 and platform behavior. For vendor callback registration, sniffer, and firmware boundaries, use evidence from the installed module and treat other Gen4m branches as related source. [Reference comparison](pw6-vendor-wireless-references.md)

## Source classification

| Source | Classification | Basis |
| --- | --- | --- |
| Amazon `5.17.1.0.4_4351970007` GPL bundle | Exact target release for the published source files | Amazon's notice identifies both the model and build. A component absent from this release still requires separate provenance |
| Linux `v5.15.41` | Related upstream source | Same base kernel version. The Kindle reports the vendor-suffixed `5.15.41-lab126` build |
| Public MediaTek Gen4m branch | Related vendor source | Useful for understanding the family of wireless interfaces. The exact build, board configuration, and chipset correspondence require independent evidence |
| Other MediaTek monitor experiments | Unrelated reference implementations | Each result is bounded to its own handset, driver and firmware. See the [reference comparison](pw6-vendor-wireless-references.md) |

The sibling `rust_x11_hello` repository previously reviewed the same-named archive for the Kindle display driver, including `hwtcon_extra_feature.c`. That historical result corroborates kernel material in the release. Wireless coverage requires inspecting the archive itself. [Sibling device evidence](../../../rust_x11_hello/docs/archive/mxcfb-device-evidence.md)
