# PaperDrop probe

Milestone 0 investigates whether a jailbroken Kindle Paperwhite 12th Generation can run the wireless link needed for native AirDrop. The Rust probe gathers Linux evidence for that decision. See the [milestone plan](<docs/Milestone 0 — Kindle PW6 Native AirDrop Hardware Feasibility.md>) and [feasibility report](docs/research/milestone-0-feasibility.md).

## Inventory the Kindle

Use the KUAL route below for a Kindle connected over MTP. For direct collection over SSH, use an existing shell to a confirmed Kindle with its host key already verified. In the examples, `root@kindle` represents that destination. Collect hardware facts before judging whether the candidate ARMv7 binary applies to the device.

```sh
nix develop -c bash scripts/collect-target-info.sh root@kindle > artifacts/hardware/pw6-inventory.txt
```

The host streams the collection through a redaction filter. Review the saved file before sharing it because interface names and physical device paths can still identify a setup. `artifacts/hardware/` is ignored by Git. The inventory includes command exit statuses, missing tools and a completion marker. See the [hardware inventory](docs/research/pw6-hardware-inventory.md) for what to check.

## Build and deploy the candidate

The reference PW6 ran static ARMv7 hard-float executables. The candidate uses Rust's `armv7-unknown-linux-musleabihf` target with the pinned Rust and Nix sources from the sibling PaperPad project. The build checks ELF class, architecture, endianness and EABI flags, and checks for an ELF interpreter or dynamic library dependencies. Running the binary on the Kindle is the compatibility check.

```sh
nix develop -c bash scripts/build-probe.sh
sh scripts/deploy-probe.sh root@kindle
```

In a new worktree where the flake is still untracked, use `nix develop 'path:.' -c ...` before collecting device data. A local `path:` flake can copy untracked files to the Nix store.

Deployment requires an executable, read-write user-storage mount at `/mnt/us`. It stages the binary there, verifies the on-device SHA-256, and prints its content-addressed path under `/mnt/us/paperdrop-probe/`. An SSH error, unsupported mount, missing checksum tool or checksum mismatch fails the transfer. Execute the exact path printed by deployment and keep the JSON on the host. For example, with `remote_probe` set to the printed path:

```sh
ssh -T -o BatchMode=yes -o StrictHostKeyChecking=yes -- root@kindle "$remote_probe report" \
  > artifacts/hardware/pw6-probe.json
```

## Run from KUAL over MTP

Build the ARMv7 artifact first. On the Mac, use the existing `mtp-rs` installation to identify the connected Kindle. Set `kindle_usb_location` to the `location` value with a leading `0x`, then install the dedicated KUAL menu. The installer verifies the uploaded files, publishes the menu last, and refuses an existing PaperDrop Probe extension.

```sh
mtp-rs devices --json
bash scripts/probe-mtp.sh install "$kindle_usb_location"
```

Unplug USB, open KUAL, and select **PaperDrop Probe → Run read-only checks**. The launcher writes the inventory, probe output and exit statuses under `/mnt/us/paperdrop-probe/run.*` and updates the run marker when both commands have finished. Reconnect USB, check the device location again, and fetch the evidence.

```sh
bash scripts/probe-mtp.sh fetch "$kindle_usb_location"
```

The fetch command sanitizes the inventory before saving it in `artifacts/hardware/`. The Kindle copy of `inventory.raw` can include identifiers and should be treated as private. On a runtime failure, fetch preserves the inventory and the probe's error output. A failed transfer before menu publication may leave a partial extension directory for inspection.

## Read the probe

| Command | Evidence |
| --- | --- |
| `system` | Architecture, kernel, process credentials and capabilities, interface names, and socket-open results |
| `wifi capabilities` | Generic Netlink and `nl80211` availability, plus PHY advertisements from `iw` if installed |
| `wifi interfaces` | Interface details from `iw dev` and Wireless Extensions listing from `/proc/net/wireless` |
| `network ipv6` | IPv6 socket access and link-local address counts by interface |
| `network tun` | Metadata and open result for `/dev/net/tun` |
| `report` | All findings in schema version 1 JSON |

`exercised` covers the operation shown in that result. `advertised_only` is a driver report. `unavailable`, `failed`, and `not_tested` retain the distinction between absent facilities, errors, and deferred checks. Native failures include the OS errno when available. External `iw` failures include its exit code and diagnostic output. A valid JSON report can contain failed checks. Process status 2 means invalid usage. Process status 1 means the probe could not produce a report.

Raw socket access depends on the process's privileges and network namespace. The AF_PACKET check opens a socket with protocol zero. The TUN check opens the existing node without creating an interface. The probe makes no wireless configuration changes and does not receive or transmit Wi-Fi frames. Monitor mode and subsequent active experiments require approval and a working recovery shell independent of Kindle Wi-Fi.

The separate [Phase 0.5 monitor test](docs/research/pw6-monitor-test.md) documents staging, running, evidence collection, and recovery from a local Kindle terminal.

Phase 0.8 has a separate read-only KUAL preflight and a bounded vendor RX runner for a confirmed local root terminal. Its MTP workflow, channel checks and recovery procedure are documented in the [Phase 0.8 runbook](docs/research/pw6-vendor-monitor-rx.md).

## Inventory the installed wireless driver

Phase 0.6 uses the separate **PaperDrop Probe → Collect wireless driver inventory** KUAL action. With the verified ARMv7 build and the current Kindle USB location, deploy and retrieve the report using MTP.

```sh
bash scripts/probe-mtp.sh install_driver "$kindle_usb_location"
# Unplug USB, run the KUAL action, then reconnect USB.
bash scripts/probe-mtp.sh fetch_driver "$kindle_usb_location"
```

The probe reads module metadata, wireless declarations and available diagnostic nodes. If it finds a unique installed `wlan_drv_gen4m` module, it copies the file for offline comparison. The report and module are saved under the ignored `artifacts/hardware/driver.*` directory. Run `paperdrop-probe wifi driver-inventory` on the Kindle for JSON without a module copy. [Phase 0.6 plan](<docs/Milestone 0.6 — Vendor Wireless Driver Investigation.md>) · [Vendor wireless findings](docs/research/pw6-vendor-wireless-capabilities.md)

## Verify on the host

Phase 0.7's `wifi monitor-abi-dry-run` works on the host and the Kindle build. It prints a proposed ARM32 WEXT request with a zero address placeholder and never submits it. The optional `decode` form interprets sample response bytes without opening a socket. [PW6 ABI and recovery findings](docs/research/pw6-vendor-monitor-abi.md)

```sh
nix develop -c cargo run --locked -- wifi monitor-abi-dry-run enable 6 20
nix develop -c cargo run --locked -- wifi monitor-abi-dry-run disable 6 20
nix develop -c cargo run --locked -- wifi monitor-abi-dry-run decode 0 1
```

```sh
nix develop -c cargo fmt --all -- --check
nix develop -c cargo test --locked
nix develop -c cargo clippy --locked --target armv7-unknown-linux-musleabihf -- -D warnings
nix develop -c shellcheck scripts/*.sh kindle-extension/paperdrop-probe/bin/run.sh
```
