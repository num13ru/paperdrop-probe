use std::collections::BTreeMap;
use std::ffi::CStr;
use std::fs::{self, OpenOptions};
use std::io;
use std::net::Ipv6Addr;
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::process::Command as Process;

use serde_json::{Value, json};

use crate::{Command, netlink};

pub fn run(command: Command) -> Value {
    let findings = match command {
        Command::System => json!({"system": system()}),
        Command::WifiCapabilities => json!({"wifi_capabilities": wifi_capabilities()}),
        Command::WifiInterfaces => json!({"wifi_interfaces": wifi_interfaces()}),
        Command::NetworkIpv6 => json!({"ipv6": ipv6()}),
        Command::NetworkTun => json!({"tun": tun()}),
        Command::Report => json!({
            "system": system(),
            "wifi_capabilities": wifi_capabilities(),
            "wifi_interfaces": wifi_interfaces(),
            "ipv6": ipv6(),
            "tun": tun(),
        }),
    };
    json!({"schema_version": 1, "findings": findings})
}

fn failure(error: io::Error, unavailable: &[i32]) -> Value {
    let errno = error.raw_os_error();
    let status = if errno.is_some_and(|code| unavailable.contains(&code)) {
        "unavailable"
    } else {
        "failed"
    };
    json!({"status": status, "errno": errno, "error": error.to_string()})
}

fn socket(domain: libc::c_int, kind: libc::c_int, protocol: libc::c_int) -> io::Result<OwnedFd> {
    // The syscall returns a fresh descriptor on success.
    let fd = unsafe { libc::socket(domain, kind | libc::SOCK_CLOEXEC, protocol) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn socket_result(result: io::Result<OwnedFd>) -> Value {
    match result {
        Ok(_) => json!({"status": "exercised", "operation": "open socket"}),
        Err(error) => failure(error, &[libc::EAFNOSUPPORT, libc::EPROTONOSUPPORT]),
    }
}

pub(crate) fn system() -> Value {
    let cap_eff = fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status.lines().find_map(|line| {
                let hex = line.strip_prefix("CapEff:")?.trim();
                u64::from_str_radix(hex, 16).ok()
            })
        });
    let names = match interfaces() {
        Ok(interfaces) => {
            json!({"status": "exercised", "names": interfaces.keys().collect::<Vec<_>>()})
        }
        Err(error) => failure(error, &[]),
    };
    json!({
        "arch": std::env::consts::ARCH,
        "pointer_bits": usize::BITS,
        "target_env": if cfg!(target_env = "musl") { "musl" } else if cfg!(target_env = "gnu") { "gnu" } else { "other" },
        "kernel": kernel(),
        "privileges": {
            // These getters take no pointers and do not change process credentials.
            "uid": unsafe { libc::getuid() },
            "effective_uid": unsafe { libc::geteuid() },
            "gid": unsafe { libc::getgid() },
            "effective_gid": unsafe { libc::getegid() },
            "cap_net_admin": cap_eff.map(|mask| mask & (1 << 12) != 0),
            "cap_net_raw": cap_eff.map(|mask| mask & (1 << 13) != 0),
        },
        "interfaces": names,
        "sockets": {
            // Protocol zero prevents AF_PACKET from receiving any packets.
            "af_packet_raw": socket_result(socket(libc::AF_PACKET, libc::SOCK_RAW, 0)),
            "ipv6_raw_icmp": socket_result(socket(libc::AF_INET6, libc::SOCK_RAW, libc::IPPROTO_ICMPV6)),
            "generic_netlink": socket_result(generic_netlink_socket()),
        },
    })
}

fn kernel() -> Value {
    let mut name = std::mem::MaybeUninit::<libc::utsname>::zeroed();
    // uname fills the structure, including the NUL-terminated fields used below.
    if unsafe { libc::uname(name.as_mut_ptr()) } != 0 {
        return failure(io::Error::last_os_error(), &[]);
    }
    let name = unsafe { name.assume_init() };
    json!({
        "status": "exercised",
        "release": unsafe { CStr::from_ptr(name.release.as_ptr()) }.to_string_lossy(),
        "machine": unsafe { CStr::from_ptr(name.machine.as_ptr()) }.to_string_lossy(),
    })
}

fn generic_netlink_socket() -> io::Result<OwnedFd> {
    socket(libc::AF_NETLINK, libc::SOCK_RAW, libc::NETLINK_GENERIC)
}

fn wifi_netlink() -> (Value, Value) {
    match generic_netlink_socket() {
        Ok(fd) => {
            let family = match netlink::nl80211_family(&fd) {
                Ok(id) => json!({"status": "exercised", "family_id": id}),
                Err(error) => failure(error, &[libc::ENOENT]),
            };
            (
                family,
                json!({"status": "exercised", "operation": "open socket"}),
            )
        }
        Err(error) => (
            json!({"status": "not_tested", "reason": "Generic Netlink socket did not open"}),
            failure(error, &[libc::EAFNOSUPPORT, libc::EPROTONOSUPPORT]),
        ),
    }
}

fn iw(subcommand: &str) -> Result<String, Value> {
    let output = Process::new("iw")
        .arg(subcommand)
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| failure(error, &[libc::ENOENT]))?;
    if !output.status.success() {
        return Err(json!({
            "status": "failed",
            "exit_code": output.status.code(),
            "stderr": String::from_utf8_lossy(&output.stderr).trim(),
        }));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub(crate) fn wifi_capabilities() -> Value {
    let (nl80211, generic_netlink) = wifi_netlink();
    let advertised = match iw("phy") {
        Ok(output) if output.trim().is_empty() => {
            json!({"status": "not_tested", "reason": "iw phy returned no PHY data"})
        }
        Ok(output) => json!({"status": "advertised_only", "source": "iw phy", "output": output}),
        Err(error) => error,
    };
    json!({
        "generic_netlink": generic_netlink,
        "nl80211": nl80211,
        "driver_advertisements": advertised,
        "management_frame_registration": {"status": "not_tested"},
        "monitor_interface_activation": {"status": "not_tested"},
        "channel_configuration": {"status": "not_tested"},
        "radiotap_reception": {"status": "not_tested"},
    })
}

pub(crate) fn wifi_interfaces() -> Value {
    let nl80211_interfaces = match iw("dev") {
        Ok(output) => {
            // Keep only interface and radio properties that omit addresses and SSIDs.
            let lines: Vec<_> = output
                .lines()
                .map(str::trim)
                .filter(|line| {
                    ["phy#", "Interface ", "ifindex ", "type ", "channel "]
                        .iter()
                        .any(|prefix| line.starts_with(prefix))
                })
                .collect();
            json!({"status": "exercised", "source": "iw dev", "lines": lines})
        }
        Err(error) => error,
    };
    let wireless_extensions = match fs::read_to_string("/proc/net/wireless") {
        Ok(contents) => {
            let names: Vec<_> = contents
                .lines()
                .skip(2)
                .filter_map(|line| line.split_once(':').map(|(name, _)| name.trim()))
                .collect();
            json!({"status": "exercised", "source": "/proc/net/wireless", "interfaces": names})
        }
        Err(error) => failure(error, &[libc::ENOENT]),
    };
    json!({"nl80211_interfaces": nl80211_interfaces, "wireless_extensions": wireless_extensions})
}

fn interfaces() -> io::Result<BTreeMap<String, usize>> {
    let mut head = std::ptr::null_mut();
    // The kernel-facing library allocates the list and owns its addresses until freeifaddrs.
    if unsafe { libc::getifaddrs(&mut head) } < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut interfaces = BTreeMap::new();
    let mut item = head;
    unsafe {
        while let Some(entry) = item.as_ref() {
            let name = CStr::from_ptr(entry.ifa_name)
                .to_string_lossy()
                .into_owned();
            let count = interfaces.entry(name).or_insert(0);
            if let Some(address) = entry.ifa_addr.as_ref()
                && address.sa_family == libc::AF_INET6 as libc::sa_family_t
            {
                let address = &*entry.ifa_addr.cast::<libc::sockaddr_in6>();
                if Ipv6Addr::from(address.sin6_addr.s6_addr).is_unicast_link_local() {
                    *count += 1;
                }
            }
            item = entry.ifa_next;
        }
        libc::freeifaddrs(head);
    }
    Ok(interfaces)
}

fn ipv6() -> Value {
    let link_local = match interfaces() {
        Ok(interfaces) => {
            json!({"status": "exercised", "link_local_counts_by_interface": interfaces})
        }
        Err(error) => failure(error, &[]),
    };
    json!({
        "datagram_socket": socket_result(socket(libc::AF_INET6, libc::SOCK_DGRAM, 0)),
        "link_local_addresses": link_local,
        "peer_connectivity": {"status": "not_tested"},
    })
}

fn tun() -> Value {
    const PATH: &str = "/dev/net/tun";
    let (present, open) = match fs::metadata(PATH) {
        Ok(meta) if meta.file_type().is_char_device() => {
            let opened = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(PATH);
            let result = match opened {
                Ok(_) => json!({"status": "exercised", "operation": "open device"}),
                Err(error) => failure(error, &[libc::ENOENT, libc::ENODEV, libc::ENXIO]),
            };
            (
                json!({"status": "exercised", "character_device": true}),
                result,
            )
        }
        Ok(_) => (
            json!({"status": "unavailable", "character_device": false}),
            json!({"status": "not_tested"}),
        ),
        Err(error) => (
            failure(error, &[libc::ENOENT, libc::ENOTDIR]),
            json!({"status": "not_tested"}),
        ),
    };
    json!({"path": PATH, "device": present, "open": open, "create_tap": {"status": "not_tested"}})
}
