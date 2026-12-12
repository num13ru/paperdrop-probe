use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::net::Ipv4Addr;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{
    MANAGED, capture, compare_snapshots, execute, interrupted, new_file, prepare_run, snapshot,
};
use crate::monitor_abi::transport::{ResultState, issue};

const FIRMWARE: &str = "Kindle 5.17.1.0.4";
const SRCVERSION: &str = "FBF9B00D95DAD064F175DA4";

pub fn run(directory: &Path, args: &[&str]) -> io::Result<Value> {
    let (directory, _lock) = prepare_run(directory, b"vendor-rx.")?;
    let radio = inspect(&directory)?;
    let mut report = json!({"schema_version": 1, "preflight": radio.summary(), "outcome": "preflight_only", "monitor_request_attempted": false});
    if args.is_empty() {
        return Ok(report);
    }
    let [channel, "20MHz", transmitter, peer] = args else {
        return Err(io::Error::other(
            "Expected CHANNEL 20MHz OWNED_TRANSMITTER_MAC PEER_IPV4",
        ));
    };
    let channel = channel.parse::<u8>().map_err(io::Error::other)?;
    let transmitter = capture::parse_mac(transmitter)?;
    let peer = peer.parse::<Ipv4Addr>().map_err(io::Error::other)?;
    if peer.is_unspecified() || peer.is_loopback() || peer.is_broadcast() || peer.is_multicast() {
        return Err(io::Error::other(
            "Peer IPv4 must be a unicast address on the controlled WLAN",
        ));
    }

    let before = directory.join("before.raw");
    let after = directory.join("after.raw");
    let guard = directory.parent().unwrap().join("vendor-recovery.required");
    if !radio.safe_for(channel)
        || guard.exists()
        || !snapshot(&before, false)?
        || !peer_works(&directory, "before", peer, false)?
        || interrupted()
    {
        report["outcome"] = json!("preflight_failed");
        report["recovery_marker_present"] = json!(guard.exists());
        return Ok(report);
    }

    // Persist the recovery marker before the first potentially mutating operation.
    let mut marker = new_file(&guard)?;
    writeln!(
        marker,
        "{}",
        directory.file_name().unwrap().to_string_lossy()
    )?;
    marker.sync_all()?;
    let mut progress = new_file(&directory.join("phase.txt"))?;
    mark(&mut progress, "enable_pending")?;
    report["monitor_request_attempted"] = json!(true);
    let (response, rejected) = match issue(channel, true) {
        Ok(ResultState::Returned {
            response,
            rejected_before_change,
        }) => (response, rejected_before_change),
        Ok(ResultState::Unconfirmed(response)) => {
            report["enable"] = response;
            report["outcome"] = json!("enable_state_unknown");
            return Ok(report);
        }
        Err(error) => {
            fs::remove_file(guard)?;
            report["monitor_request_attempted"] = json!(false);
            report["outcome"] = json!("enable_worker_failed_to_start");
            report["error"] = json!(error.to_string());
            return Ok(report);
        }
    };
    report["enable"] = response;
    let _ = mark(&mut progress, "enable_returned");
    if !rejected
        && !interrupted()
        && report["enable"]["decoded"]["status"] == "host_completion_unconfirmed"
    {
        let capture = wait_for_monitor(false).and_then(|interface| match interface {
            Some(interface) => collect(&directory, &interface, transmitter),
            None => Ok(json!({"status": "monitor_interface_unconfirmed"})),
        });
        report["capture"] = capture.unwrap_or_else(|error| json!({"status": "capture_failed", "error": error.to_string(), "errno": error.raw_os_error()}));
    }

    // An explicit early rejection and an empty interface inventory establish no monitor device to remove.
    let needs_disable =
        !rejected || !vendor_interfaces().is_ok_and(|interfaces| interfaces.is_empty());
    let acknowledged = if needs_disable {
        let _ = mark(&mut progress, "disable_pending");
        // Avoid another state change when a fresh read-only query shows the driver is unresponsive.
        if query(&directory, "cleanup-check", "iw", &["dev"], true).is_err() {
            report["disable"] = json!({"status": "driver_unresponsive"});
            false
        } else {
            match issue(channel, false) {
                Ok(ResultState::Returned { response, .. }) => {
                    let acknowledged =
                        response["decoded"]["status"] == "host_completion_unconfirmed";
                    report["disable"] = response;
                    acknowledged
                }
                Ok(ResultState::Unconfirmed(response)) => {
                    report["disable"] = response;
                    false
                }
                Err(error) => {
                    report["disable"] = json!({"status": "disable_worker_failed_to_start", "error": error.to_string()});
                    false
                }
            }
        }
    } else {
        true
    };
    let _ = mark(&mut progress, "checking_restoration");
    let removed = wait_for_monitor(true).is_ok_and(|interface| interface.is_none());
    let snapshots_match = snapshot(&after, true)
        .ok()
        .filter(|complete| *complete)
        .and_then(|_| compare_snapshots(&before, &after).ok());
    let same_link = query(
        &directory,
        "managed-link-after",
        "iw",
        &["dev", MANAGED, "link"],
        true,
    )
    .is_ok_and(|output| {
        association(&output) == radio.association && frequency(&output) == radio.frequency
    });
    let peer_restored = peer_works(&directory, "after", peer, true).unwrap_or(false);
    let restored =
        acknowledged && removed && snapshots_match == Some(true) && same_link && peer_restored;
    if restored {
        fs::remove_file(&guard)?;
    }
    report["restoration"] = json!({"acknowledged": acknowledged, "monitor_netdev_absent": removed,
        "snapshots_match": snapshots_match, "same_association_and_frequency": same_link,
        "peer_reachable": peer_restored, "recovery_marker_present": !restored});
    report["outcome"] = json!(if !restored {
        "recovery_unconfirmed"
    } else if rejected {
        "enable_rejected"
    } else if interrupted() {
        "interrupted_restored"
    } else {
        "completed_and_restored"
    });
    let _ = mark(&mut progress, report["outcome"].as_str().unwrap());
    Ok(report)
}

fn mark(progress: &mut fs::File, phase: &str) -> io::Result<()> {
    writeln!(progress, "{phase}")?;
    progress.sync_all()
}

struct Radio {
    correct_target: bool,
    wext_declared: bool,
    association: Option<String>,
    frequency: Option<u16>,
    channel: Option<u8>,
    width_mhz: Option<u16>,
    available_channel: bool,
    preexisting_monitor: bool,
}

impl Radio {
    fn summary(&self) -> Value {
        json!({"expected_target": self.correct_target, "wext_driver_declared": self.wext_declared,
            "associated": self.association.is_some(), "frequency_mhz": self.frequency,
            "channel": self.channel, "reported_width_mhz": self.width_mhz,
            "phy_channel_available": self.available_channel, "preexisting_radiotap_device": self.preexisting_monitor})
    }

    fn safe_for(&self, channel: u8) -> bool {
        self.correct_target
            && self.wext_declared
            && self.association.is_some()
            && self.channel == Some(channel)
            && self.width_mhz.is_none_or(|width| width == 20)
            && self.available_channel
            && !self.preexisting_monitor
    }
}

fn inspect(directory: &Path) -> io::Result<Radio> {
    let matches_file =
        |path, text| fs::read_to_string(path).is_ok_and(|value| value.trim() == text);
    let correct_target = fs::read_to_string("/etc/prettyversion.txt").is_ok_and(|value| {
        value.lines().any(|line| {
            line.starts_with(FIRMWARE) && line[FIRMWARE.len()..].starts_with([' ', '('])
        })
    }) && matches_file("/proc/sys/kernel/osrelease", "5.15.41-lab126")
        && matches_file("/sys/module/wlan_drv_gen4m/srcversion", SRCVERSION)
        && fs::read_link("/sys/class/net/wlan0/device/driver/module")
            .is_ok_and(|path| path.ends_with("wlan_drv_gen4m"));
    let declaration = query(directory, "wext", "iwpriv", &[MANAGED], false)?;
    let wext_declared = declaration.lines().any(|line| {
        let words: Vec<_> = line.split_whitespace().collect();
        words
            == [
                "driver", "(8BEF)", ":", "set", "2047", "char", "&", "get", "2047", "char",
            ]
    });
    let info = query(
        directory,
        "managed-info",
        "iw",
        &["dev", MANAGED, "info"],
        false,
    )?;
    let link = query(
        directory,
        "managed-link",
        "iw",
        &["dev", MANAGED, "link"],
        false,
    )?;
    let phy = info
        .lines()
        .find_map(|line| line.trim().strip_prefix("wiphy ")?.parse::<u8>().ok())
        .ok_or_else(|| io::Error::other("Managed PHY number unavailable"))?;
    let phy = query(
        directory,
        "phy",
        "iw",
        &["phy", &format!("phy{phy}"), "info"],
        false,
    )?;
    let frequency = frequency(&link);
    let (channel, available_channel) = frequency.and_then(|freq| phy_channel(&phy, freq)).unzip();
    let width_mhz = info.lines().find_map(|line| {
        line.split_once("width: ")?
            .1
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    });
    let association = info
        .lines()
        .any(|line| line.trim() == "type managed")
        .then(|| association(&link))
        .flatten();
    Ok(Radio {
        correct_target,
        wext_declared,
        association,
        frequency,
        channel,
        width_mhz,
        available_channel: available_channel.unwrap_or(false),
        preexisting_monitor: !vendor_interfaces()?.is_empty(),
    })
}

fn association(link: &str) -> Option<String> {
    let address = link.lines().find_map(|line| {
        line.trim()
            .strip_prefix("Connected to ")?
            .split_whitespace()
            .next()
    })?;
    capture::parse_mac(address).ok()?;
    Some(address.to_ascii_lowercase())
}

fn frequency(link: &str) -> Option<u16> {
    link.lines()
        .find_map(|line| line.trim().strip_prefix("freq:")?.trim().parse().ok())
}

fn phy_channel(phy: &str, frequency: u16) -> Option<(u8, bool)> {
    phy.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        if words.next()? != "*"
            || words.next()?.parse::<u16>().ok()? != frequency
            || words.next()? != "MHz"
        {
            return None;
        }
        let channel = words
            .next()?
            .strip_prefix('[')?
            .strip_suffix(']')?
            .parse()
            .ok()?;
        let restricted = ["disabled", "no ir", "passive", "radar", "dfs"]
            .iter()
            .any(|flag| line.to_ascii_lowercase().contains(flag));
        Some((channel, !restricted))
    })
}

fn vendor_interfaces() -> io::Result<Vec<String>> {
    let mut interfaces = Vec::new();
    for entry in fs::read_dir("/sys/class/net")? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(suffix) = name.strip_prefix("radiotap")
            && !suffix.is_empty()
            && suffix.bytes().all(|byte| byte.is_ascii_digit())
        {
            interfaces.push(name);
        }
    }
    Ok(interfaces)
}

fn wait_for_monitor(cleanup: bool) -> io::Result<Option<String>> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let interfaces = vendor_interfaces()?;
        match interfaces.as_slice() {
            [] if cleanup => return Ok(None),
            [name]
                if !cleanup
                    && fs::read_to_string(format!("/sys/class/net/{name}/type"))
                        .is_ok_and(|value| value.trim() == "803") =>
            {
                return Ok(Some(name.clone()));
            }
            [_, _, ..] => {
                return Err(io::Error::other(
                    "More than one vendor monitor interface is present",
                ));
            }
            _ => {}
        }
        if Instant::now() >= deadline || (!cleanup && interrupted()) {
            return if cleanup {
                Err(io::Error::other("Vendor monitor interface still present"))
            } else {
                Ok(None)
            };
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn collect(directory: &Path, interface: &str, transmitter: [u8; 6]) -> io::Result<Value> {
    query(
        directory,
        "activate",
        "ip",
        &["link", "set", "dev", interface, "up"],
        false,
    )?;
    if let Ok(mut terminal) = fs::OpenOptions::new().write(true).open("/dev/tty") {
        let _ = writeln!(
            terminal,
            "Vendor monitor ready. Generate ordinary traffic from the owned peer now."
        );
    }
    let start = Instant::now();
    let mut counts = BTreeMap::new();
    let mut samples = BTreeMap::<u64, Vec<Value>>::new();
    let mut timing = Vec::<(u32, u128)>::new();
    capture::observe(interface, transmitter, |mut frame| {
        let kind = frame["frame_type"].as_u64().unwrap();
        *counts.entry(kind).or_insert(0_u32) += 1;
        let now = start.elapsed().as_micros();
        if timing.len() < 64
            && let Some(tsft) = frame["tsft_us"]
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
        {
            timing.push((tsft, now));
        }
        let selected = samples.entry(kind).or_default();
        if selected.len() < 8 {
            frame["elapsed_us"] = json!(now);
            selected.push(frame);
        }
        counts.len() == 2 && timing.len() >= 3 && now >= 1_000_000
    })?;
    let nonzero_deltas = timing
        .windows(2)
        .filter(|pair| pair[1].0.wrapping_sub(pair[0].0) != 0)
        .count();
    let timing_pairs: Vec<_> = timing.windows(2).map(|pair| json!({"tsft_delta_mod_u32": pair[1].0.wrapping_sub(pair[0].0), "host_delta_us": pair[1].1 - pair[0].1})).collect();
    Ok(
        json!({"status": "capture_finished", "interface": interface, "elapsed_ms": start.elapsed().as_millis(),
        "management_frames": counts.get(&0).copied().unwrap_or(0), "data_frames": counts.get(&2).copied().unwrap_or(0),
        "metadata_samples_by_frame_type": samples, "timing_samples": timing.len(), "nonzero_tsft_deltas": nonzero_deltas, "timing_pairs": timing_pairs}),
    )
}

fn peer_works(directory: &Path, phase: &str, peer: Ipv4Addr, cleanup: bool) -> io::Result<bool> {
    let peer = peer.to_string();
    let route = query(
        directory,
        &format!("{phase}-peer-route"),
        "ip",
        &["route", "get", &peer],
        cleanup,
    )?;
    let tokens: Vec<_> = route.split_whitespace().collect();
    if tokens.contains(&"via") || !tokens.windows(2).any(|window| window == ["dev", MANAGED]) {
        return Ok(false);
    }
    let log = new_file(&directory.join(format!("{phase}-peer-ping.raw")))?;
    Ok(execute(
        &log,
        "ping",
        &["-I", MANAGED, "-n", "-c", "1", "-W", "2", &peer],
        cleanup,
    )?
    .success())
}

fn query(
    directory: &Path,
    label: &str,
    program: &str,
    args: &[&str],
    cleanup: bool,
) -> io::Result<String> {
    let path = directory.join(format!("{label}.raw"));
    let result = execute(&new_file(&path)?, program, args, cleanup)?;
    if result.success() {
        fs::read_to_string(path)
    } else {
        Err(io::Error::other(format!("{label}: {}", result.json())))
    }
}
