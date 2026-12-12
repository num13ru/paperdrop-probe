use std::process::ExitCode;

#[cfg(target_os = "linux")]
mod driver;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod monitor;
mod monitor_abi;
#[cfg(all(test, not(target_os = "linux")))]
#[path = "monitor/capture.rs"]
mod monitor_capture_tests;
#[cfg(any(target_os = "linux", test))]
mod netlink;
#[cfg(all(
    test,
    not(all(
        target_os = "linux",
        target_arch = "arm",
        target_endian = "little",
        target_pointer_width = "32"
    ))
))]
#[path = "monitor/vendor/width.rs"]
mod vendor_channel_width_tests;

enum Command {
    System,
    WifiCapabilities,
    WifiInterfaces,
    NetworkIpv6,
    NetworkTun,
    Report,
}

const USAGE: &str = "Usage: paperdrop-probe <system|wifi capabilities|wifi interfaces|network ipv6|network tun|report>\n       paperdrop-probe wifi monitor-test RUN_DIRECTORY [OWNED_TRANSMITTER_MAC]\n       paperdrop-probe wifi driver-inventory [DRIVER_RUN_DIRECTORY]\n       paperdrop-probe wifi monitor-abi-dry-run <enable|disable> CHANNEL WIDTH [above|below]\n       paperdrop-probe wifi monitor-abi-dry-run decode KERNEL_STATUS RETURNED_LENGTH [RESPONSE]\n       paperdrop-probe wifi vendor-monitor-rx RUN_DIRECTORY [CHANNEL 20MHz OWNED_TRANSMITTER_MAC[,OWNED_TRANSMITTER_MAC...] PEER_IPV4]";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let words: Option<Vec<_>> = args.iter().map(|arg| arg.to_str()).collect();
    let command = match words.as_deref() {
        Some(["--help" | "-h"]) => {
            println!(
                "{USAGE}\nOutputs JSON. Device diagnostics require Linux. The ABI dry-run also runs on the host."
            );
            return ExitCode::SUCCESS;
        }
        Some(["system"]) => Command::System,
        Some(["wifi", "capabilities"]) => Command::WifiCapabilities,
        Some(["wifi", "interfaces"]) => Command::WifiInterfaces,
        Some(["wifi", "driver-inventory"]) => return run_driver(None),
        Some(["wifi", "driver-inventory", directory]) => return run_driver(Some(directory)),
        Some(["wifi", "monitor-abi-dry-run", args @ ..]) => {
            return match monitor_abi::dry_run(args) {
                Ok(report) => write_report(&report),
                Err(error) => {
                    eprintln!("{error}\n{USAGE}");
                    ExitCode::from(2)
                }
            };
        }
        Some(["wifi", "monitor-test", directory]) => return run_monitor(directory, None),
        Some(["wifi", "monitor-test", directory, transmitter]) => {
            return run_monitor(directory, Some(transmitter));
        }
        Some(["wifi", "vendor-monitor-rx", directory, args @ ..]) => {
            return run_vendor_monitor(directory, args);
        }
        Some(["network", "ipv6"]) => Command::NetworkIpv6,
        Some(["network", "tun"]) => Command::NetworkTun,
        Some(["report"]) => Command::Report,
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    run(command)
}

#[cfg(all(
    target_os = "linux",
    target_arch = "arm",
    target_endian = "little",
    target_pointer_width = "32"
))]
fn run_vendor_monitor(directory: &str, args: &[&str]) -> ExitCode {
    match monitor::vendor::run(std::path::Path::new(directory), args) {
        Ok(report) => write_report(&report),
        Err(error) => {
            eprintln!("Vendor monitor test could not complete: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(all(
    target_os = "linux",
    target_arch = "arm",
    target_endian = "little",
    target_pointer_width = "32"
)))]
fn run_vendor_monitor(_: &str, _: &[&str]) -> ExitCode {
    eprintln!("Vendor monitor RX is only available in the PW6 ARMv7 build.");
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn run(command: Command) -> ExitCode {
    write_report(&linux::run(command))
}

#[cfg(target_os = "linux")]
fn run_driver(directory: Option<&str>) -> ExitCode {
    write_report(&driver::inventory(directory.map(std::path::Path::new)))
}

#[cfg(not(target_os = "linux"))]
fn run_driver(_: Option<&str>) -> ExitCode {
    run(Command::Report)
}

#[cfg(target_os = "linux")]
fn run_monitor(directory: &str, transmitter: Option<&str>) -> ExitCode {
    match monitor::run(std::path::Path::new(directory), transmitter) {
        Ok(report) => write_report(&report),
        Err(error) => {
            eprintln!("Monitor test could not start: {error}");
            ExitCode::FAILURE
        }
    }
}

fn write_report(report: &serde_json::Value) -> ExitCode {
    use std::io::{self, Write};

    let mut stdout = io::stdout().lock();
    let result = serde_json::to_writer_pretty(&mut stdout, report)
        .map_err(io::Error::other)
        .and_then(|()| stdout.write_all(b"\n"));
    if let Err(error) = result {
        eprintln!("Could not write probe report: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "linux"))]
fn run(_: Command) -> ExitCode {
    eprintln!(
        "The diagnostics require a Linux kernel. Cross-compile for the Kindle or run on a Linux host."
    );
    ExitCode::FAILURE
}

#[cfg(not(target_os = "linux"))]
fn run_monitor(_: &str, _: Option<&str>) -> ExitCode {
    run(Command::Report)
}
