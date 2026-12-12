mod capture;
#[cfg(all(
    target_arch = "arm",
    target_endian = "little",
    target_pointer_width = "32"
))]
pub mod vendor;

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const INTERFACE: &str = "pdmon0";
const MANAGED: &str = "wlan0";
const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn interrupt(_: libc::c_int) {
    INTERRUPTED.store(true, Ordering::Relaxed);
}

fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::Relaxed)
}

struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn run(directory: &Path, transmitter: Option<&str>) -> io::Result<Value> {
    let transmitter = transmitter.map(capture::parse_mac).transpose()?;
    let (directory, _lock) = prepare_run(directory, b"monitor.")?;
    standard_trial(&directory, transmitter)
}

fn prepare_run(directory: &Path, prefix: &[u8]) -> io::Result<(PathBuf, Lock)> {
    // getuid takes no pointers and leaves the process credentials unchanged.
    if unsafe { libc::geteuid() } != 0 {
        return Err(io::Error::other(
            "Monitor test requires a local root session",
        ));
    }
    let directory = directory.canonicalize()?;
    let base = Path::new("/mnt/us/paperdrop-probe").canonicalize()?;
    if directory.parent() != Some(&base)
        || !directory
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(prefix))
    {
        return Err(io::Error::other(
            "Use a new run directory under /mnt/us/paperdrop-probe",
        ));
    }
    let lock = base.join("monitor-test.lock");
    let mut lock_file = new_file(&lock)?;
    let lock = Lock(lock);
    writeln!(lock_file, "{}", std::process::id())?;

    for signal in [libc::SIGHUP, libc::SIGINT, libc::SIGTERM] {
        // The handler only writes an atomic flag. Cleanup runs in the main thread.
        if unsafe { libc::signal(signal, interrupt as *const () as libc::sighandler_t) }
            == libc::SIG_ERR
        {
            return Err(io::Error::last_os_error());
        }
    }

    Ok((directory, lock))
}

fn standard_trial(directory: &Path, transmitter: Option<[u8; 6]>) -> io::Result<Value> {
    let before = directory.join("before.raw");
    let after = directory.join("after.raw");
    let mut actions = serde_json::Map::new();
    let mut created = false;
    let mut creation_uncertain = false;
    let outcome = match snapshot(&before, false) {
        Ok(true) => match trial(
            directory,
            transmitter,
            &mut actions,
            &mut created,
            &mut creation_uncertain,
        ) {
            Ok(outcome) => outcome,
            Err(error) => {
                actions.insert("experiment_error".into(), json!(error.to_string()));
                "experiment_failed"
            }
        },
        Ok(false) => "baseline_failed",
        Err(error) => {
            actions.insert("baseline_error".into(), json!(error.to_string()));
            "baseline_failed"
        }
    };

    let restoration = if created {
        // Attempt removal even after an error or cancellation during activation or reception.
        // Keep cleanup independent of writing an additional on-device log file.
        let output = new_file(&directory.join("delete.txt"))
            .or_else(|_| OpenOptions::new().write(true).open("/dev/null"));
        match output.and_then(|output| execute(&output, "iw", &["dev", INTERFACE, "del"], true)) {
            Ok(result) => {
                let removed = result.success() && !interface_exists();
                actions.insert("delete".into(), result.json());
                if removed {
                    "temporary_interface_removed"
                } else {
                    "cleanup_failed"
                }
            }
            Err(error) => {
                actions.insert("cleanup_error".into(), json!(error.to_string()));
                "cleanup_failed"
            }
        }
    } else if creation_uncertain {
        "driver_state_unknown"
    } else if outcome == "creation_failed" && interface_exists() {
        "unexpected_interface_present"
    } else {
        "not_needed"
    };

    let snapshot_matches = match snapshot(&after, true) {
        Ok(true) if outcome != "baseline_failed" => compare_snapshots(&before, &after).ok(),
        Ok(_) => None,
        Err(error) => {
            actions.insert("after_snapshot_error".into(), json!(error.to_string()));
            None
        }
    };
    Ok(json!({
        "schema_version": 1,
        "managed_interface": MANAGED,
        "test_interface": INTERFACE,
        "outcome": outcome,
        "restoration": restoration,
        "before_after_match": snapshot_matches,
        "actions": actions,
    }))
}

fn trial(
    directory: &Path,
    transmitter: Option<[u8; 6]>,
    actions: &mut serde_json::Map<String, Value>,
    created: &mut bool,
    creation_uncertain: &mut bool,
) -> io::Result<&'static str> {
    if interface_exists() {
        return Ok("monitor_name_in_use");
    }
    let managed = directory.join("managed.raw");
    let result = execute(&new_file(&managed)?, "iw", &["dev", MANAGED, "info"], false)?;
    if !result.success() {
        return Ok("managed_interface_query_failed");
    }
    let managed_info = fs::read_to_string(managed)?;
    let phy = managed_info
        .lines()
        .find_map(|line| line.trim().strip_prefix("wiphy ")?.parse::<u32>().ok());
    let Some(phy) = phy.filter(|_| {
        managed_info
            .lines()
            .any(|line| line.trim() == "type managed")
    }) else {
        return Ok("managed_interface_not_confirmed");
    };

    let create = directory.join("create.txt");
    let create_log = new_file(&create)?;
    *creation_uncertain = true;
    let result = execute(
        &create_log,
        "iw",
        &[
            "phy",
            &format!("phy{phy}"),
            "interface",
            "add",
            INTERFACE,
            "type",
            "monitor",
        ],
        false,
    )?;
    *created = result.success();
    *creation_uncertain = result.timed_out || result.interrupted;
    actions.insert("create".into(), result.json());
    if !*created {
        return Ok(if *creation_uncertain {
            "creation_unconfirmed"
        } else {
            "creation_failed"
        });
    }

    let activation_log = new_file(&directory.join("activate.txt"))?;
    let result = execute(
        &activation_log,
        "ip",
        &["link", "set", "dev", INTERFACE, "up"],
        false,
    )?;
    actions.insert("activate".into(), result.json());
    if !result.success() {
        return Ok("activation_failed");
    }
    let monitor = directory.join("monitor.raw");
    if !execute(
        &new_file(&monitor)?,
        "iw",
        &["dev", INTERFACE, "info"],
        false,
    )?
    .success()
        || !fs::read_to_string(monitor)?
            .lines()
            .any(|line| line.trim() == "type monitor")
    {
        return Ok("monitor_mode_not_confirmed");
    }

    let Some(transmitter) = transmitter else {
        return Ok("activated_capture_not_tested");
    };
    match capture::receive(transmitter) {
        Ok(Some(metadata)) => {
            actions.insert("capture".into(), metadata);
            Ok("radiotap_frame_received")
        }
        Ok(None) => Ok("capture_unconfirmed"),
        Err(error) => {
            actions.insert(
                "capture_error".into(),
                json!({"error": error.to_string(), "errno": error.raw_os_error()}),
            );
            Ok("capture_failed")
        }
    }
}

fn new_file(path: &Path) -> io::Result<File> {
    OpenOptions::new().create_new(true).write(true).open(path)
}

fn interface_exists() -> bool {
    Path::new("/sys/class/net").join(INTERFACE).exists()
}

fn snapshot(path: &Path, cleanup: bool) -> io::Result<bool> {
    let mut output = new_file(path)?;
    for (program, args) in [
        ("iw", &["dev"][..]),
        ("ip", &["link", "show"][..]),
        ("ip", &["addr", "show"][..]),
        ("ip", &["route", "show"][..]),
        ("ip", &["-6", "route", "show"][..]),
        ("iw", &["reg", "get"][..]),
    ] {
        let section = args.strip_suffix(&["show"]).unwrap_or(args);
        writeln!(output, "\n### {program} {}", section.join(" "))?;
        let result = execute(&output, program, args, cleanup)?;
        writeln!(output, "\n[command result {}]", result.json())?;
        if !result.success() {
            return Ok(false);
        }
    }
    Ok(true)
}

fn compare_snapshots(before: &Path, after: &Path) -> io::Result<bool> {
    let before = fs::read_to_string(before)?;
    let after = fs::read_to_string(after)?;
    fn stable_lines(report: &str) -> impl Iterator<Item = &str> {
        report
            .lines()
            .filter(|line| !line.trim_start().starts_with("valid_lft "))
    }
    Ok(stable_lines(&before).eq(stable_lines(&after)))
}

struct CommandResult {
    exit_code: Option<i32>,
    timed_out: bool,
    interrupted: bool,
}

impl CommandResult {
    fn success(&self) -> bool {
        self.exit_code == Some(0)
    }

    fn json(&self) -> Value {
        json!({"exit_code": self.exit_code, "timed_out": self.timed_out, "interrupted": self.interrupted})
    }
}

fn execute(
    output: &File,
    program: &str,
    args: &[&str],
    cleanup: bool,
) -> io::Result<CommandResult> {
    let mut result = CommandResult {
        exit_code: None,
        timed_out: false,
        interrupted: false,
    };
    if !cleanup && interrupted() {
        result.interrupted = true;
        return Ok(result);
    }
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output.try_clone()?)
        .spawn()?;
    let deadline = Instant::now() + COMMAND_TIMEOUT;
    loop {
        if let Some(status) = child.try_wait()? {
            result.exit_code = status.code();
            return Ok(result);
        }
        result.interrupted = !cleanup && interrupted();
        result.timed_out = Instant::now() >= deadline;
        if result.interrupted || result.timed_out {
            let _ = child.kill();
            let _ = child.try_wait();
            return Ok(result);
        }
        thread::sleep(Duration::from_millis(25));
    }
}
