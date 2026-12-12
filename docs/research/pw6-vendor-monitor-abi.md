# PW6 vendor monitor activation ABI

**Decision — `ABI_PARTIALLY_RECOVERED`.** The installed module and live declarations identify a Wireless Extensions route to the vendor monitor handler. The ARM32 request, command grammar, and paired enable and disable operations are recoverable offline. The host can enter a partial state before firmware completion, and the recovered disable path gives no evidence that the radio or managed link will return to its prior state. The offline evidence does not establish a safe recovery contract for Phase 0.8. [Lifecycle and recovery evidence](pw6-vendor-monitor-lifecycle.md)

## Provenance and evidence scope

The analyzed file is the 2,783,824-byte MTP readback of `/lib/modules/5.15.41-lab126/extra/wlan_drv_gen4m.ko` on the PW6 running 5.17.1.0.4. SHA-256 `bf1fac240009ac90057377642331791079f07dee0ef48844bdae5766cb9044eb`. The `wlan0` driver link, unique installed path, loaded sysfs source version `FBF9B00D95DAD064F175DA4`, and corresponding live symbols tie this file to the installed driver. ELF `.modinfo` identifies `5.15.41-lab126 SMP preempt mod_unload modversions ARMv7 p2v8`, declares `Dual BSD/GPL`, and lists `cfg80211`, `wmt_drv` and `wmt_chrdev_wifi` as dependencies. The ELF and live module attributes exposed no GNU build ID. [Installed module provenance](pw6-installed-wireless-driver.md) · [Device inventory](../../artifacts/hardware/driver.YXlOA3/report.json)

This is a little-endian ARM EABI5 relocatable ELF with `.symtab` and ARM `REL` relocations. Its `.comment` reports Arm GNU Toolchain 11.3.Rel1, GCC 11.3.1 dated 2022-07-12. Build attributes permit ARM and Thumb-2. The mapping symbols contain 2,291 ARM markers and no Thumb markers, and the reviewed handlers disassemble as A32. No `R_ARM_THM*` relocations were found. Section offsets below are ELF offsets within the named section. REA/Hopper corroborates the principal procedure names and offsets in evidence `ev_1e650ea6f36abd4109665c7aae66cdd511e58941211036245be819fa9b62fc13`. LLVM 21.1.8 `llvm-objdump -dr` and `llvm-readelf -Wr` supply the instruction and relocation evidence.

Amazon's matching source archive provides the kernel, WEXT and netdev dispatch. The shipped ELF provides the exact Gen4m implementation because the archive omits its source. Xiaomi Gen4m `d9ebd8015bffce87b345dc1c4858ab25c79178c0` is closely related for WEXT and netdev lifecycle. The MT7668 USB port `23bfc6f6f2196947c160136acca70f95d86fb535` is structurally similar for the firmware payload and monitor parser. Realme `5204cb784e2923914be39dcb9f2e62e693cc1a36` is a structurally similar downstream observation on another chipset. The other MediaTek experiments involve unrelated drivers or additional kernel components. Their success does not establish an ABI for this build. [Exact Amazon source](pw6-vendor-source.md) · [Pinned references and observed differences](pw6-vendor-wireless-references.md)

## Userspace entry point

The `wlan0` inventory lists `driver (8BEF): set 2047 char & get 2047 char`. In the ELF, `rIwPrivTable` has the same command and character counts. The relocation at `.rodata+0x492c` binds private WEXT slot 15 in `rIwPrivHandler` to `priv_set_driver`. Its call at `.text+0x85524` reaches `priv_driver_cmds`. Amazon's `net/wireless/wext-priv.c:137–184` explains how the odd request is treated as a variable-length GET even though the installed handler explicitly copies an input command. `net/wireless/wext-core.c:1038–1057` covers copying the outer request. [Live declarations](../../artifacts/hardware/driver.YXlOA3/report.json) · [Exact Amazon source](pw6-vendor-source.md)

| ARM32 `iwreq` field | Offset | Size | Contract |
| --- | ---: | ---: | --- |
| Interface name | 0 | 16 | `wlan0` with NUL padding |
| `iw_point.pointer` | 16 | 4 | Target userspace address of a readable and writable 2,047-byte buffer. The dry-run writes a zero placeholder |
| `iw_point.length` | 20 | 2 | Input character count excluding NUL, then returned byte count. The handler rejects input over 2,046 to leave room for its terminator |
| `iw_point.flags` | 22 | 2 | Zero for this named handler. The installed handler does not read a selector here |
| Union tail | 24 | 8 | Zero padding in the serialized request |

`iwreq` is 32 bytes aligned to 4, with a 16-byte request union at offset 16. The `iw_point` is eight bytes aligned to 4. The proof combines Amazon's `include/uapi/linux/wireless.h:691–695,939–947` with target ARM loads at `priv_set_driver` and the target's 32-bit pointer width. The dry-run serializes these fields explicitly, uses no host pointer, and opens no sockets.

At `.text+0x8548c–0x85524`, the handler bounds the length, copies the supplied bytes with `arm_copy_from_user`, appends a NUL and calls the parser with 2,047 bytes of kernel scratch space. The WEXT core allocates its own buffer and performs the output copy, bounded by the descriptor's maximum. The transport requires a present `wlan0` with the registered private handler. The parser also rejects a halted driver. The reviewed entry point shows no explicit `IFF_UP` check. The kernel's generic WEXT capability check applies to SET requests and special restricted GETs, so this odd command avoids that generic SET check. Use the existing independent local root shell if a future experiment is approved. Invocation privileges were not tested. [Amazon WEXT source provenance](pw6-vendor-source.md)

### Other compiled entries

`wlanDoIOCTL+0x44–0x54` dispatches `0x89f1` (`SIOCDEVPRIVATE+1`) to `priv_support_driver_cmd`. This older adapter treats ARM32 `ifreq+16` as a user pointer to 520 readable bytes. The buffer starts with 512 inline bytes, followed by two signed 32-bit words. The first word at 512 corresponds to `used_len` in related source. The target does not consume it along this path. The second word at 516 is the required total length in `1..=512`, and the handler forces byte 511 to NUL. The wrapper's copy is inbound only. It normalizes parser completion to zero and can format a negative-result fallback in kernel scratch space.

The installed ops table relocates `wlanDoIOCTL` at `.rodata+0x31fc`, `wlan_netdev_ops+0x2c`, corresponding to `ndo_do_ioctl`. The field `ndo_siocdevprivate` at `+0x3c` is empty. Amazon `include/linux/netdevice.h:1391–1402` defines the separate signatures, and `net/core/dev_ioctl.c:278–290` requires `ndo_siocdevprivate` for this request. The recovered legacy buffer is therefore a comparison fixture. `CONFIG_CFG80211_WEXT` governs a separate compatibility layer and does not invalidate the driver's own live WEXT handler declaration. [Amazon kernel provenance](pw6-vendor-source.md)

The ELF also contains private struct and procfs routes to the shared parser. `procCreateFsEntry+0xd4` installs a `driver` node with ops from `.rodata+0x7aac`. Its write callback reaches `priv_driver_cmds` at `.text+0xac078`. The live report verified the `wlan` procfs directory and did not inventory that child. These alternative paths have less runtime corroboration than WEXT for this device and are outside the proposed test.

## Command grammar and responses

`.data+0x262c` resolves through a relocation to the `MONITOR` string, and the adjacent `.data+0x2630` entry points to `priv_driver_set_monitor`. At `.text+0x84258–0x84268`, `priv_driver_cmds` compares the case-insensitive prefix using the command token's length. The command builder emits the canonical uppercase verb and ASCII spaces. `wlanCfgParseArgument` (`.text+0xa664`) requires a NUL within 512 bytes, retains up to eight tokens and stops on end or newline. `wlanCfgFindNextToken` (`.text+0xa36c`) recognizes spaces, commas, tabs and carriage returns, with quote, escape and comment handling.

The canonical form is `MONITOR <enable> <primary> <width-MHz> <secondary-above>`. The monitor handler requires the verb and all four numeric tokens, reads the first four arguments, and ignores later ones. Disable follows the same validation, including a legal primary channel and compatible width. There is no shorthand off form. The four calls at `.text+0x73ea8`, `0x73ed8`, `0x73f08` and `0x73f38` use base-zero `kstrtouint`. Amazon `lib/kstrtox.c:25–41,205–234` defines decimal, leading-zero octal and `0x` hexadecimal, with optional `+`, no minus and no store on failure. The target reuses one initialized `u32`, logs conversion failures, and narrows each result to a byte. A malformed field can inherit the previous successful value. The offline command builder accepts decimal input, validates it before narrowing, and serializes enable as `0` or `1`.

| Input | Target behavior | Evidence |
| --- | --- | --- |
| Enable | Low byte zero disables. Any other low byte sets the host Boolean. The firmware payload retains the byte | `priv_driver_set_monitor+0x214–0x2a8` |
| Primary | Low byte determines the channel. The regulatory check uses band 1 through channel 14 and band 2 above 14 | `.text+0x73f58–0x73f78`, `rlmDomainIsLegalChannel` |
| 20 MHz | Width code 0, extension 0, centers zero | Monitor width branches and internal field stores |
| 40 MHz | Width code 0. A nonzero secondary argument produces extension 1 (above), and zero produces extension 3 (below) | Monitor width branches and related channel-offset enumeration |
| 80 MHz | Width code 1, extension 0. First center is 42, 58, 106, 122, 138 or 155 for primary ranges 36–48, 52–64, 100–112, 116–128, 132–144, or 149–161 respectively | `.text+0x7413c–0x7430c`, including the relocated jump table |
| 160 MHz | Width code 2, extension 0. Second center is 50 for primary 36–64 or 114 for 100–128. First center remains zero | `.text+0x73fec–0x74018` and `0x74288` |

The exact diagnostic strings are `monitor [Enable][PriChannel][ChannelWidth][Sco]`, `Illegal primary channel %d`, `Invalid primary channel %d with bandwidth %d`, and `set monitor config %s` with `success` or `fail`. The formatting calls leave the byte count in ARM `r0`. The epilogue at `.text+0x73fcc–0x73fe8` checks the stack canary in `r2` and `r3` and preserves `r0`. The dispatcher clamps the count to capacity and includes its terminator when it fits. Positive counts set the WEXT return length. A zero count can represent an empty result, and a negative parser result can be masked to transport success with the original input length. A bounded message can classify a driver diagnostic. Echoed data, empty output, and transport success all require independent state checks. Generic failures include bad pointers or oversized input (`EFAULT`), allocation failure (`ENOMEM`), absent device (`ENODEV`), or missing handler (`EOPNOTSUPP`). [Lifecycle and completion evidence](pw6-vendor-monitor-lifecycle.md)

## Internal and firmware structures

The request sent by userspace contains the command string. The handler independently zeroes a 16-byte OID object and populates byte fields at `.text+0x74070–0x740c8`. The firmware helper receives a separate 16-byte payload. `wlanoidSetMonitor+0x2c` stores required length 16, and `+0x80–0xbc` copies the first seven bytes into the firmware buffer and submits the command.

| Offset | Width and type | Driver object | Firmware payload |
| --- | --- | --- | --- |
| 0 | 1 unsigned byte | Parsed enable byte | Copied |
| 1 | 1 unsigned byte | Zero. Interpretation as a band slot comes from related source | Zero observed on this caller path. No band derived here |
| 2 | 1 unsigned byte | Regulatory-checked primary channel | Copied |
| 3 | 1 unsigned byte | Secondary channel encoding, default zero | Copied |
| 4 | 1 unsigned byte | Channel width code, default zero | Copied |
| 5 | 1 unsigned byte | First center, default zero | Copied |
| 6 | 1 unsigned byte | Second center, default zero | Copied |
| 7–15 | 9 bytes | Zero initialized. No receive-filter field demonstrated | No explicit initialization or source-field copy demonstrated for these bytes |

The compiled command identifier is `0xfc`, with set true, response-required false and OID true. The generic submit helper queues the request. The host worker can wait for completion up to 3,000 kernel ticks. The generic set completion and timeout callbacks feed host OID status. No radio reply is requested by this command, so the driver's success text can indicate local completion without verifying that the radio changed mode. The monitor workqueue and OID paths are independent. The separately allocated firmware tail's contents and firmware interpretation remain unverified. [Host and radio completion](pw6-vendor-monitor-lifecycle.md)

Xiaomi Gen4m has the same basic WEXT variable-buffer approach and related parser branches. The MT7668 port uses a 2,000-byte parser capacity in the related WEXT function, compared with the PW6's 2,047. The Xiaomi 160 MHz branch places the center in the first slot and initializes its firmware payload. The PW6 writes the second slot, as in the older MT7668 port, and shows explicit stores for the first seven payload bytes. These differences rule out treating either tree as byte-for-byte target source. [Xiaomi WEXT](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_wext_priv.c#L3388-L3492) · [Xiaomi parser](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_wext_priv.c#L11524-L11686) · [MT7668 port](https://github.com/ronenkr/MT7668-WiFi/tree/23bfc6f6f2196947c160136acca70f95d86fb535)

## Evidence matrix

| ABI element | Recovered value | Evidence | Confidence | Runtime verified |
| --- | --- | --- | --- | --- |
| IOCTL request | WEXT `0x8bef`, `driver` | `rIwPrivTable`, handler relocation, `iwpriv` report | `TARGET_STATIC_CONFIRMED` | Declaration verified |
| Legacy entry | `0x89f1` handler compiled, normal dispatch unavailable | Installed legacy ops slot and exact `dev_ioctl.c` | `CONTRADICTED` as the normal entry point | No |
| Request structure | ARM32 32-byte `iwreq`, eight-byte `iw_point` | Target loads and exact Linux UAPI | `TARGET_STATIC_CONFIRMED` | No |
| Buffer layout | 2,047 mutable bytes, input up to 2,046. Monitor tokenizer limit 511 text bytes | `priv_set_driver`, exact WEXT and tokenizer | `TARGET_STATIC_CONFIRMED` | Declaration verified |
| Target interface | `wlan0` | Live wireless and private declaration | `RUNTIME_VERIFIED` | Interface and listing only |
| Command identifier | `MONITOR`, case-insensitive prefix matcher | Private table relocation and dispatcher | `TARGET_STATIC_CONFIRMED` | No |
| Activation arguments | Four numeric fields, enable 1 canonical | Installed monitor parser | `TARGET_STATIC_CONFIRMED` | No |
| Deactivation arguments | Same fields, enable 0 | Installed validation, flag transition and OID | `TARGET_STATIC_CONFIRMED` | No |
| Channel encoding | Unsigned primary byte, band derived for regulatory validation | Target branch and call | `TARGET_STATIC_CONFIRMED` | No |
| Bandwidth encoding | Width codes 0, 0, 1, 2 with the respective center/extension rules | Branches and jump table | `TARGET_STATIC_CONFIRMED` | No |
| Driver configuration layout | 16 bytes, seven leading byte fields | Zeroing, stores and separate copy into submission buffer | `TARGET_STATIC_CONFIRMED` | No |
| Firmware command identifier | `0xfc`, host set with response-needed clear | `wlanoidSetMonitor` call site | `TARGET_STATIC_CONFIRMED` | No |
| Monitor netdev lifecycle | Deferred `radiotap%d`, ARPHRD 803, RX path, no TX callback | Monitor worker and netdev ops | `TARGET_STATIC_CONFIRMED` | No |
| Firmware completion semantics | Host completion, 3,000-tick wait, radio state unknown | Queue, callback and wait disassembly | `TARGET_STATIC_CONFIRMED` for host semantics | No |
| Error propagation | WEXT may mask parser error. Firmware result text can reflect host completion | Return branches in the handler, dispatcher and WEXT | `TARGET_STATIC_CONFIRMED` | No |
| Recovery behavior | Disable clears host flag and queues removal. Prior channel/radio behavior unresolved | Transition and OID; no verified restoration | `UNRESOLVED` for end-to-end recovery | No |

## Offline validation

Six host tests passed, including ARM32 serialization, the WEXT buffer bound, channel and width validation, and response/error classification. The ARMv7 test binary compiled. Clippy passed for host and ARMv7, and direct CLI checks verified both request forms and the distinction between host completion and device state. The release artifact passed `scripts/build-probe.sh` ELF checks for static little-endian ARM EABI5 hard-float. SHA-256 `fc7b66b8151428f6b4bb3bbbdd2207aee64f94a14620069c3dc049b6abf7a914`.

The pinned Nix shell could not be realized from the available cache. Validation used the installed Rust 1.97.1 and LLVM 21.1.8. The Kindle was unavailable over USB during the final checks. Target deployment and dry-run execution remain unverified. Phase 0.7 made no active wireless requests. [Offline CLI usage](../../README.md#verify-on-the-host)

[Monitor lifecycle and state diagram](pw6-vendor-monitor-lifecycle.md) · [Milestone 0.8 conditional test proposal](pw6-vendor-monitor-rx-proposal.md)
