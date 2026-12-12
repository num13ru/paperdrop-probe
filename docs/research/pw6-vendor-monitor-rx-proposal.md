# Proposed Phase 0.8 vendor monitor RX test

This procedure is a proposal. Phase 0.7 recovered enough of the interface to generate both requests offline. It also found that the host flag and deferred netdev work can change before firmware completion, with no confirmed rollback. Resolve the recovery gap and obtain explicit approval before implementing or running an active step. A local shell covers Wi-Fi loss. A kernel or driver stall can take that shell away. [ABI decision](pw6-vendor-monitor-abi.md) · [Recovery analysis](pw6-vendor-monitor-lifecycle.md)

## Preconditions

- Confirm the tested PW6, firmware `5.17.1.0.4`, module source version `FBF9B00D95DAD064F175DA4`, and the `wlan0` private WEXT declaration `driver (8BEF)`. Keep the existing on-device root terminal open and arrange physical recovery independent of Wi-Fi. Evaluate how to recover from a kernel hang before approving the test.
- Use an owned Apple transmitter in an RF-controlled setting. Select a current, regulatory-permitted 20 MHz channel shared by the Kindle and the test transmitter. Prefer the managed link's current channel so the test needs no channel switch. Record the current channel, interface state, addresses, routes, association and owned-peer connectivity. Verify the channel is permitted in the current locale. The request examples below assume authorized channel 6.
- Record the existing netdev names and hardware types, including any `radiotap` device. Begin from a known managed state with no other vendor monitor operation in progress. Prepare a bounded stop deadline and arrange to retain the KUAL logs and MTP run marker before execution.

## Recovered request pair

The intended enable payload is `MONITOR 1 6 20 0`, and the paired disable payload is `MONITOR 0 6 20 0`. Both use WEXT request `0x8bef` on `wlan0` with an ARM32 `iwreq`, a mutable 2,047-byte user buffer, 16 input bytes and zero flags. Use the same validated channel and width for both directions. The driver validates those fields when disabling. The Phase 0.7 binary only serializes a placeholder header and command for these inputs. It has no path that submits them.

```sh
cargo run --locked -- wifi monitor-abi-dry-run enable 6 20
cargo run --locked -- wifi monitor-abi-dry-run disable 6 20
```

## Bounded observation after a future approval

1. Use the existing Rust probe, KUAL launcher and MTP workflow to stage and verify a separately reviewed test build. Require the local recovery terminal to stay usable. Collect the baseline and generate the exact request pair before any state change.
2. Submit the single enable request. Record the syscall result, output bytes and length, before/after interface state and elapsed time. The expected host response is bounded text `set monitor config success` or `set monitor config fail` if the parser reached the OID handler. A zero syscall result alone is insufficient. The firmware set requires no radio acknowledgement. The worker may register a separate `radiotap%d` netdev of hardware type 803 before or after host completion. The numeric suffix comes from the kernel. Ensure `wlan0` remains present and record any change in managed connectivity.
3. If the interface is confirmed and the plan's safety checks pass, observe the owned device for up to 20 seconds on the selected channel. Record metadata only. Verify a Radiotap header and identifiable raw 802.11 management and data from the owned peer, with frame type and TSFT presence. Compare multiple TSFT observations for monotonicity and plausible elapsed time, and account for the zero-extended 32-bit field. One frame or a present field leaves timing quality unresolved.
4. On completion, interruption, or a partial activation with a responsive driver, use the prepared paired disable operation under the approved recovery procedure. Check the returned text and wait a bounded time for the test netdev to disappear. Compare `wlan0`, addresses, routes, channel, association and owned-peer connectivity with the baseline. Verify managed data actually works. A removed netdev establishes host cleanup only.
5. On rejection, timeout, lost managed connectivity, or failed cleanup, stop further trials and preserve the logs. Avoid repeated enable requests. The driver updates its Boolean before registration and a same-state retry can resubmit firmware configuration without requeuing netdev creation. A usable local shell can diagnose the state after Wi-Fi loss. Host reboot is expected to clear volatile driver variables. Recovery of firmware and the managed link after reboot remains unverified. Keep the final outcome distinct from any later recovery action.

The scope is a single enable, passive reception and paired disable. Channel hopping, experimental TX and AWDL are separate milestones. [Phase 0.7 ABI evidence](pw6-vendor-monitor-abi.md)
