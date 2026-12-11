use std::process::ExitCode;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", test))]
mod netlink;

enum Command {
    System,
    WifiCapabilities,
    WifiInterfaces,
    NetworkIpv6,
    NetworkTun,
    Report,
}

const USAGE: &str = "Usage: paperdrop-probe <system|wifi capabilities|wifi interfaces|network ipv6|network tun|report>";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let words: Option<Vec<_>> = args.iter().map(|arg| arg.to_str()).collect();
    let command = match words.as_deref() {
        Some(["--help" | "-h"]) => {
            println!("{USAGE}\nOutputs JSON. Run on Linux.");
            return ExitCode::SUCCESS;
        }
        Some(["system"]) => Command::System,
        Some(["wifi", "capabilities"]) => Command::WifiCapabilities,
        Some(["wifi", "interfaces"]) => Command::WifiInterfaces,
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

#[cfg(target_os = "linux")]
fn run(command: Command) -> ExitCode {
    use std::io::{self, Write};

    let mut stdout = io::stdout().lock();
    let result = serde_json::to_writer_pretty(&mut stdout, &linux::run(command))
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
