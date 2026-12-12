# PW6 vendor monitor lifecycle and recovery

This analysis uses the read-back Kindle PW6 ARM module with SHA-256 `bf1fac240009ac90057377642331791079f07dee0ef48844bdae5766cb9044eb`. Offsets below are relative to named ELF symbols and come from ARM disassembly and relocations. In this firmware the managed `wlan0` was observed and standard monitor creation failed. The private control path remained offline throughout this analysis. [Installed module provenance](pw6-installed-wireless-driver.md) · [Standard monitor test](pw6-monitor-test.md)

## Host lifecycle

`wlanProbe+0xa6c` loads `wlanMonWorkHandler` when initializing the work item. After parsing and channel validation, `priv_driver_set_monitor+0x214..+0x248` normalizes the low byte of the enable argument to a Boolean for the host flag. A change to that flag queues the work item on the system workqueue. The handler then submits the monitor OID at `priv_driver_set_monitor+0x2a8`. The workqueue return at `+0x248` is ignored, and the OID call can occur before or after the work item runs.

| State or action | Evidence from the PW6 module |
| --- | --- |
| Enable with no monitor pointer | `wlanMonWorkHandler+0x8..+0x20` reads the enable flag and monitor pointer. The allocation path at `+0x84..+0xa4` uses `ether_setup` and a string relocation to `radiotap%d`. The kernel chooses an available numeric suffix. `radiotap0` is a possible instance name |
| Separate receive interface | `wlanMonWorkHandler+0xb8..+0xd8` writes the parent glue pointer to netdev private data, assigns hardware type `803` (`ARPHRD_IEEE80211_RADIOTAP`), and attaches `wlan_mon_netdev_ops`. This allocation is distinct from the existing managed `wlan0` |
| Registration and link state | `wlanMonWorkHandler+0xe0..+0xf8` clears carrier, stops TX queues, resets netdev statistics, and calls `register_netdev`. The worker contains no administrative link-up call. `wlanMonOpen+0x38` starts queues and `wlanMonStop+0xc` stops them. The monitor ops table supplies only these two callbacks. The managed ops table has its own TX callback |
| Allocation or registration failure | `wlanMonWorkHandler+0xac..+0xb0` returns from allocation failure with the pointer null. On negative registration status, `+0x14c..+0x164` calls `free_netdev` and clears the pointer. Both paths leave the enable flag set and end in the worker |
| Disable | `wlanMonWorkHandler+0x2c..+0x44` skips deletion when the pointer is null. Otherwise it calls `unregister_netdev` and clears the pointer. In the published Amazon kernel, the unregister completion path at `net/core/dev.c:10619` conditions `free_netdev` on `needs_free_netdev`. Reclamation after normal monitor removal remains unresolved |
| Repeat the same request | `priv_driver_set_monitor+0x214..+0x250` skips queuing when the normalized flag is unchanged, and the validated request still takes the OID path. The worker skips allocating a second netdev when its pointer is already present. Same-state requests can resubmit firmware configuration while leaving a failed allocation or registration unresolved |

The host state transitions below describe workqueue behavior. The firmware command is a separate operation with its own status.

```mermaid
stateDiagram-v2
    [*] --> ManagedOnly
    ManagedOnly --> EnableQueued: enable flag set
    EnableQueued --> MonitorRegistered: worker registers netdev
    EnableQueued --> EnableIncomplete: allocation or registration fails
    EnableIncomplete --> EnableIncomplete: same flag, OID only
    MonitorRegistered --> MonitorRegistered: same flag, OID only
    EnableQueued --> DisableQueued: flag cleared before worker finishes
    EnableIncomplete --> DisableQueued: enable flag cleared
    MonitorRegistered --> DisableQueued: enable flag cleared
    DisableQueued --> ManagedOnly: worker unregisters netdev if present
```

`ManagedOnly` in this diagram means the vendor monitor netdev is absent and the host flag is clear. Association, channel restoration and managed data still require verification. Reversals can coalesce because the scheduled worker reads the current flag. Firmware completion can precede or follow the netdev work.

## Receive path and managed connectivity

`nicRxProcessRFBs+0x2c4..+0x2d0` consults the same glue flag set by the private handler and routes that receive branch into `nicRxProcessMonitorPacket`. The monitor function builds Radiotap metadata, updates packet buffer bounds, queues a receive packet and signals the receive event at `+0x304`. `kalRxIndicateOnePkt+0x34..+0x44` selects the monitor pointer when that flag is set, then its receive path calls `netif_rx` or `netif_rx_ni` at `+0x13c` or `+0x14c`. The related Xiaomi Gen4m branch also selects the monitor netdev on this data path and delivers packets with the Radiotap header. [Related Gen4m receive dispatch](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/nic/nic_rx.c#L4014-L4042) · [Related Gen4m netdev selection](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_kal.c#L1318-L1323)

The lifecycle handler leaves the managed interface object in place. The shared firmware command and receive diversion can affect connectivity, even if `wlan0` stays present and keeps its prior addresses. During the gap between setting the flag and publishing a usable monitor pointer, the receive-selection code can inspect that pointer without a local null guard. The existence and reachability of a bad interleaving depend on receive activity, workqueue scheduling, and firmware state. There is no live coexistence or crash result.

## Disable, completion, and recovery

The reverse action uses the same validated monitor request with the enable field set to zero. `priv_driver_set_monitor+0x214..+0x248` clears the host flag and queues removal if the flag changes. The common OID path also submits the disable configuration to firmware. The implementation supplies the parsed channel fields again. There is no saved pre-enable channel in the reviewed enable/disable path. Firmware behavior after disable and restoration of managed association remain unresolved.

`wlanoidSetMonitor+0x58..+0xbc` calls the command submission helper as a set request with its response-needed Boolean clear. It supplies the common set-completion and timeout handlers. `nicCmdEventSetCommon+0x18..+0x3c` synthesizes a successful OID completion, while `nicOidCmdTimeoutCommon+0xc..+0x30` supplies a failure completion. The host wait in `kalIoctlByBssIdx.part.0+0x17c..+0x19c` passes `3000` kernel ticks to `wait_for_completion_timeout`. The generic callbacks leave the host flag and scheduled work in place on submission failure or timeout. Radio state remains unknown until independently observed.

At `priv_driver_set_monitor+0x2ac..+0x2d8`, the handler formats `set monitor config success` or `set monitor config fail` based on `kalIoctl`. Its epilogue preserves the formatted length in ARM return register `r0`. The WEXT path copies the parser's bounded output back to userspace. The separate legacy wrapper has input-only copying and is unavailable through this kernel's normal private socket IOCTL dispatch. Firmware state, monitor registration and actual frame delivery require separate observations. [Transport and response evidence](pw6-vendor-monitor-abi.md)

After any future approved reversal, observe the monitor netdev disappear and compare `wlan0` link, addresses, routes, association and owned-peer connectivity against the baseline. A missing monitor netdev alone leaves firmware state and managed connectivity unresolved. If the driver stalls or fails to complete cleanup, preserve the independent root terminal and stop further commands. A normal restart would be expected to clear volatile host state because the monitor state lives in driver memory. Radio reset and managed Wi-Fi recovery through a restart have not been verified on this PW6. [Related Gen4m worker and cleanup](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_init.c#L2415-L2468) · [Related Gen4m control and completion](https://github.com/xiaomi-mt6789-devs/kernel_mediatek-modules_connectivity_wlan_core_gen4m/blob/d9ebd8015bffce87b345dc1c4858ab25c79178c0/os/linux/gl_wext_priv.c#L11654-L11674)
