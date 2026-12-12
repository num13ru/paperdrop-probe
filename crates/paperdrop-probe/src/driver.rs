use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const MODULE: &str = "wlan_drv_gen4m";
const MODULE_FILES: &[&str] = &[
    "wlan_drv_gen4m.ko",
    "wlan_drv_gen4m.ko.gz",
    "wlan_drv_gen4m.ko.xz",
    "wlan_drv_gen4m.ko.zst",
];
const RUN_ROOT: &str = "/mnt/us/paperdrop-probe";
const MAX_MODULE_BYTES: u64 = 32 * 1024 * 1024;

pub fn inventory(directory: Option<&Path>) -> Value {
    let sys = Path::new("/sys/module").join(MODULE);
    let modules_path = Path::new("/lib/modules");
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease");
    let active_tree = kernel
        .as_ref()
        .ok()
        .map(|release| modules_path.join(release.trim()));
    let mut candidates = BTreeSet::new();
    if let Some(tree) = active_tree.as_ref() {
        walk(
            tree,
            8,
            &|name| MODULE_FILES.contains(&name),
            &mut candidates,
        );
    }
    let mut candidate_scope = "running_kernel_tree";
    if candidates.is_empty() {
        candidate_scope = "known_module_directories";
        for root in [
            modules_path,
            Path::new("/usr/lib/modules"),
            Path::new("/opt"),
        ] {
            walk(
                root,
                8,
                &|name| MODULE_FILES.contains(&name),
                &mut candidates,
            );
        }
    }
    let installed = if candidates.len() == 1 {
        candidates.first().map(PathBuf::as_path)
    } else {
        None
    };

    let symbols = match symbol_names() {
        Ok(names) => json!({"status": "read", "names": names}),
        Err(error) => failed(error),
    };
    let mut firmware = BTreeSet::new();
    for root in ["/lib/firmware", "/usr/lib/firmware", "/opt/firmware"] {
        walk(Path::new(root), 4, &related_name, &mut firmware);
    }
    let declared_firmware =
        installed.map(|path| query("modinfo", &["-F", "firmware", &path.to_string_lossy()]));
    let active_firmware = related_paths(&["/sys/class/firmware", "/sys/devices/virtual/firmware"]);
    let artifact = match (directory, installed, sys.exists()) {
        (Some(directory), Some(module), true) => match copy_module(directory, module) {
            Ok(bytes) => {
                json!({"status": "copied", "name": module.file_name().and_then(|name| name.to_str()), "bytes": bytes})
            }
            Err(error) => failed(error),
        },
        (Some(_), _, _) => {
            json!({"status": "not_copied", "reason": "A unique installed file and a loaded module are required"})
        }
        (None, _, _) => json!({"status": "not_requested"}),
    };
    let trace_nodes = [
        "/sys/kernel/debug",
        "/sys/kernel/tracing",
        "/sys/kernel/debug/tracing",
        "/sys/kernel/tracing/available_events",
        "/sys/kernel/debug/tracing/available_events",
    ]
    .into_iter()
    .map(|path| (path, Path::new(path).exists()))
    .collect::<std::collections::BTreeMap<_, _>>();

    json!({
        "schema_version": 1,
        "kernel_release": kernel.ok().map(|release| release.trim().to_owned()),
        "driver": fs::read_link("/sys/class/net/wlan0/device/driver").ok(),
        "module_symlink": fs::read_link("/sys/class/net/wlan0/device/driver/module").ok(),
        "module": {
            "name": MODULE,
            "loaded_sysfs": sys.exists(),
            "candidate_scope": candidate_scope,
            "candidate_paths": candidates,
            "installed_path": installed,
            "version": field(&sys.join("version")),
            "srcversion": field(&sys.join("srcversion")),
            "taint": field(&sys.join("taint")),
            "build_id_note_hex": fs::read(sys.join("notes/.note.gnu.build-id")).ok().filter(|bytes| bytes.len() <= 128)
                .map(|bytes| bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>()),
            "parameter_names": list(&sys.join("parameters")),
            "artifact": artifact,
        },
        "kallsyms_module_names_without_addresses": symbols,
        "related_proc_sysfs_names": related_paths(&["/proc", "/proc/driver", "/proc/net", "/sys/class", "/sys/bus/platform/drivers"]),
        "firmware": {"declared_by_module": declared_firmware, "candidate_files": firmware, "class_entries": active_firmware},
        "trace_nodes": trace_nodes,
        "wireless_extensions_private_declarations": query("iwpriv", &["wlan0"]),
        "wifi_interfaces": crate::linux::wifi_interfaces(),
        "wifi_capabilities": crate::linux::wifi_capabilities(),
    })
}

fn failed(error: io::Error) -> Value {
    json!({"status": if error.kind() == io::ErrorKind::NotFound { "unavailable" } else { "failed" },
        "errno": error.raw_os_error(), "error": error.to_string()})
}

fn query(program: &str, args: &[&str]) -> Value {
    // Both callers request declarations. In particular iwpriv gets no private command name.
    match Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
    {
        Ok(output) => json!({"status": if output.status.success() { "read" } else { "failed" },
            "exit_code": output.status.code(), "stdout": String::from_utf8_lossy(&output.stdout).trim(),
            "stderr": String::from_utf8_lossy(&output.stderr).trim()}),
        Err(error) => failed(error),
    }
}

fn field(path: &Path) -> Value {
    match fs::read_to_string(path) {
        Ok(value) => json!({"status": "read", "value": value.trim()}),
        Err(error) => failed(error),
    }
}

fn list(path: &Path) -> Value {
    match fs::read_dir(path) {
        Ok(entries) => json!({"status": "read", "names": entries.filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned()).collect::<BTreeSet<_>>() }),
        Err(error) => failed(error),
    }
}

fn related_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["wlan", "wifi", "wmt", "connac", "7668", "6639", "mtk"]
        .iter()
        .any(|term| name.contains(term))
}

fn related_paths(roots: &[&str]) -> Value {
    json!(
        roots
            .iter()
            .map(|root| {
                let value = match fs::read_dir(root) {
                    Ok(entries) => json!({"status": "read", "names": entries.filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| related_name(name)).collect::<BTreeSet<_>>()}),
                    Err(error) => failed(error),
                };
                (*root, value)
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    )
}

fn walk(root: &Path, depth: u8, matches: &impl Fn(&str) -> bool, found: &mut BTreeSet<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() && depth > 0 {
            walk(&entry.path(), depth - 1, matches, found);
        } else if (kind.is_file() || kind.is_symlink())
            && matches(&entry.file_name().to_string_lossy())
            && let Ok(path) = entry.path().canonicalize()
            && path.is_file()
        {
            found.insert(path);
        }
    }
}

fn symbol_names() -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for line in BufReader::new(File::open("/proc/kallsyms")?).lines() {
        let line = line?;
        let mut fields = line.split_whitespace().skip(1);
        if let (Some(kind), Some(name), Some("[wlan_drv_gen4m]")) =
            (fields.next(), fields.next(), fields.next())
        {
            names.push(format!("{kind} {name}"));
        }
    }
    Ok(names)
}

fn copy_module(directory: &Path, module: &Path) -> io::Result<u64> {
    let dir = directory.canonicalize()?;
    let root = Path::new(RUN_ROOT).canonicalize()?;
    if dir.parent() != Some(&root)
        || !dir
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(b"driver."))
    {
        return Err(io::Error::other(
            "Expected a driver run directory under /mnt/us/paperdrop-probe",
        ));
    }
    let source = File::open(module)?;
    let metadata = source.metadata()?;
    if !metadata.is_file() || metadata.len() > MAX_MODULE_BYTES {
        return Err(io::Error::other(
            "Module must be a regular file of at most 32 MiB",
        ));
    }
    let name = module
        .file_name()
        .ok_or_else(|| io::Error::other("Module file has no name"))?;
    let destination = dir.join(name);
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)?;
    let result = io::copy(&mut source.take(MAX_MODULE_BYTES + 1), &mut output).and_then(|bytes| {
        output.flush()?;
        if bytes != metadata.len() {
            return Err(io::Error::other("Module size changed during copy"));
        }
        Ok(bytes)
    });
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}
