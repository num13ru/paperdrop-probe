use std::mem::{align_of, offset_of, size_of};

use serde_json::{Value, json};

const WEXT_DRIVER_REQUEST: u16 = 0x8bef;
const LEGACY_REQUEST: u16 = 0x89f1;
const WEXT_BUFFER_BYTES: usize = 2047;
const MAX_COMMAND_BYTES: usize = WEXT_BUFFER_BYTES - 1;
const INTERFACE: &str = "wlan0";

#[cfg(all(
    target_os = "linux",
    target_arch = "arm",
    target_endian = "little",
    target_pointer_width = "32"
))]
pub mod transport;

// ARMv7 UAPI layout. The address is a 32-bit target value even on a 64-bit host.
#[repr(C)]
struct IwPoint32 {
    pointer: u32,
    length: u16,
    flags: u16,
}

#[repr(C)]
struct IwRequest32 {
    name: [u8; 16],
    point: IwPoint32,
    union_padding: [u8; 8],
}

// Documented for comparison. The target's legacy netdev callback is not the
// SIOCDEVPRIVATE entry point used by its kernel.
#[repr(C)]
struct LegacyCommand32 {
    command: [u8; 512],
    used_length: i32,
    total_length: i32,
}

const _: () = {
    assert!(size_of::<u32>() == 4 && size_of::<i32>() == 4 && size_of::<u16>() == 2);
    assert!(size_of::<IwPoint32>() == 8 && align_of::<IwPoint32>() == 4);
    assert!(offset_of!(IwPoint32, pointer) == 0);
    assert!(offset_of!(IwPoint32, length) == 4);
    assert!(offset_of!(IwPoint32, flags) == 6);
    assert!(size_of::<IwRequest32>() == 32 && align_of::<IwRequest32>() == 4);
    assert!(offset_of!(IwRequest32, name) == 0);
    assert!(offset_of!(IwRequest32, point) == 16);
    assert!(offset_of!(IwRequest32, union_padding) == 24);
    assert!(size_of::<LegacyCommand32>() == 520 && align_of::<LegacyCommand32>() == 4);
    assert!(offset_of!(LegacyCommand32, used_length) == 512);
    assert!(offset_of!(LegacyCommand32, total_length) == 516);
};

#[cfg(all(target_os = "linux", target_arch = "arm"))]
const _: () = {
    assert!(size_of::<usize>() == 4 && size_of::<*const u8>() == 4);
    assert!(cfg!(target_endian = "little"));
    assert!(size_of::<libc::ifreq>() == size_of::<IwRequest32>());
    assert!(align_of::<libc::ifreq>() == align_of::<IwRequest32>());
};

impl IwRequest32 {
    fn for_command(command: &[u8]) -> Result<Self, &'static str> {
        if command.is_empty() || command.len() > MAX_COMMAND_BYTES || command.contains(&0) {
            return Err("The WEXT input must contain 1–2046 non-NUL bytes");
        }
        let length = u16::try_from(command.len()).map_err(|_| "Input length overflow")?;
        let mut name = [0; 16];
        name[..INTERFACE.len()].copy_from_slice(INTERFACE.as_bytes());
        Ok(Self {
            name,
            // Dry-run fixtures have no live userspace buffer address.
            point: IwPoint32 {
                pointer: 0,
                length,
                flags: 0,
            },
            union_padding: [0; 8],
        })
    }

    fn little_endian_bytes(&self) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[..16].copy_from_slice(&self.name);
        bytes[16..20].copy_from_slice(&self.point.pointer.to_le_bytes());
        bytes[20..22].copy_from_slice(&self.point.length.to_le_bytes());
        bytes[22..24].copy_from_slice(&self.point.flags.to_le_bytes());
        bytes[24..].copy_from_slice(&self.union_padding);
        bytes
    }
}

enum Operation {
    Enable,
    Disable,
}

struct MonitorConfig {
    operation: Operation,
    channel: u8,
    bandwidth_mhz: u8,
    secondary_above: bool,
}

impl MonitorConfig {
    fn parse(
        operation: &str,
        channel: &str,
        bandwidth: &str,
        secondary: Option<&str>,
    ) -> Result<Self, &'static str> {
        let operation = match operation {
            "enable" => Operation::Enable,
            "disable" => Operation::Disable,
            _ => return Err("Expected enable or disable"),
        };
        let channel = channel
            .parse::<u8>()
            .ok()
            .filter(|channel| *channel != 0)
            .ok_or("Primary channel must fit a nonzero 8-bit channel number")?;
        let bandwidth_mhz = bandwidth
            .parse::<u8>()
            .map_err(|_| "Expected a bandwidth in MHz")?;
        let secondary_above = match (bandwidth_mhz, secondary) {
            (40, Some("above")) => true,
            (40, Some("below")) | (20 | 80 | 160, None) => false,
            (40, _) => return Err("Specify above or below for 40 MHz"),
            (20 | 80 | 160, Some(_)) => {
                return Err("The secondary-channel argument applies to 40 MHz");
            }
            _ => return Err("Bandwidth must be 20, 40, 80 or 160 MHz"),
        };
        let has_center = match bandwidth_mhz {
            80 => {
                matches!(channel, 36..=48 | 52..=64 | 100..=112 | 116..=128 | 132..=144 | 149..=161)
            }
            160 => matches!(channel, 36..=64 | 100..=128),
            _ => true,
        };
        if !has_center {
            return Err("The driver has no center-channel encoding for this channel and bandwidth");
        }
        Ok(Self {
            operation,
            channel,
            bandwidth_mhz,
            secondary_above,
        })
    }

    fn command(&self) -> String {
        let enable = u8::from(matches!(self.operation, Operation::Enable));
        format!(
            "MONITOR {enable} {} {} {}",
            self.channel,
            self.bandwidth_mhz,
            u8::from(self.secondary_above)
        )
    }

    fn report(self) -> Result<Value, &'static str> {
        let enable = matches!(self.operation, Operation::Enable);
        let command = self.command();
        let request = IwRequest32::for_command(command.as_bytes())?;
        Ok(json!({
            "schema_version": 1,
            "mode": "offline_driver_abi",
            "operation": if enable { "request_vendor_monitor_enable" } else { "request_vendor_monitor_disable" },
            "driver_request_submitted": false,
            "interface": INTERFACE,
            "command": command,
            "wext": {
                "request": format!("0x{WEXT_DRIVER_REQUEST:04x}"),
                "layout": "ARM32 little-endian iwreq",
                "command_buffer_capacity": WEXT_BUFFER_BYTES,
                "input_length": request.point.length,
                "input_includes_nul": false,
                "data_pointer_is_placeholder": true,
                "iwreq_bytes_hex": hex(&request.little_endian_bytes()),
                "command_bytes_hex": hex(command.as_bytes()),
            },
            "legacy_ioctl": {"request": format!("0x{LEGACY_REQUEST:04x}"), "stock_socket_dispatch": "unavailable"},
            "channel_regulatory_status": "not_checked_offline",
            "completion_evidence": "socket status and response alone cannot establish firmware or netdev state",
        }))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn decode(status: i32, length: usize, buffer: &[u8]) -> Result<Value, &'static str> {
    if status < 0 {
        let errno = status
            .checked_neg()
            .filter(|errno| *errno <= 4095)
            .ok_or("Expected a Linux kernel status of 0 or a negative errno")?;
        let class = match errno {
            1 | 13 => "permission_denied",
            5 | 14 => "io_or_copy_failure",
            7 | 22 | 34 => "invalid_request_or_length",
            11 | 16 => "busy_or_retryable",
            12 => "allocation_failed",
            19 | 95 => "interface_or_operation_unavailable",
            110 => "timed_out",
            _ => "kernel_error",
        };
        return Ok(json!({"status": class, "errno": errno, "state_confirmed": false}));
    }
    if status != 0 {
        return Err("Expected a Linux kernel status of 0 or a negative errno");
    }
    if length > WEXT_BUFFER_BYTES || length > buffer.len() {
        return Err("Returned length exceeds the WEXT capacity or supplied response bytes");
    }
    let response = &buffer[..length];
    let (class, message) = if response.is_empty() || response[0] == 0 {
        ("empty_completion_unconfirmed", None)
    } else if let Some(nul) = response.iter().position(|byte| *byte == 0) {
        let message =
            std::str::from_utf8(&response[..nul]).map_err(|_| "Driver response is not UTF-8")?;
        let class = match message {
            "set monitor config fail" => "driver_reported_failure",
            "set monitor config success" => "host_completion_unconfirmed",
            message
                if message.starts_with("Illegal primary channel ")
                    || message.starts_with("Invalid primary channel ")
                    || message == "monitor [Enable][PriChannel][ChannelWidth][Sco]" =>
            {
                "driver_diagnostic"
            }
            _ => "unrecognized_completion_unconfirmed",
        };
        (class, Some(message))
    } else {
        ("unterminated_completion_unconfirmed", None)
    };
    Ok(
        json!({"status": class, "message": message, "returned_length": length, "state_confirmed": false}),
    )
}

pub fn dry_run(args: &[&str]) -> Result<Value, &'static str> {
    if let ["decode", status, length, response @ ..] = args {
        let status = status
            .parse::<i32>()
            .map_err(|_| "Expected a signed kernel status")?;
        let length = length
            .parse::<usize>()
            .map_err(|_| "Expected an unsigned returned length")?;
        let mut bytes = match response {
            [] => Vec::new(),
            [text] => text.as_bytes().to_vec(),
            _ => return Err("Supply at most one response string"),
        };
        // argv cannot contain NUL. Model a C terminator when exactly one byte is missing.
        if length == bytes.len() + 1 {
            bytes.push(0);
        }
        return decode(status, length, &bytes);
    }
    let (operation, channel, width, secondary) = match args {
        [operation, channel, width] => (*operation, *channel, *width, None),
        [operation, channel, width, secondary] => (*operation, *channel, *width, Some(*secondary)),
        _ => return Err("Expected operation, channel, bandwidth and optional secondary channel"),
    };
    MonitorConfig::parse(operation, channel, width, secondary)?.report()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_the_arm32_request_and_separate_command_buffer() {
        let enable = dry_run(&["enable", "6", "20"]).unwrap();
        let disable = dry_run(&["disable", "6", "20"]).unwrap();
        assert_eq!(enable["command"], "MONITOR 1 6 20 0");
        assert_eq!(disable["command"], "MONITOR 0 6 20 0");
        assert_eq!(enable["driver_request_submitted"], false);
        assert_eq!(enable["wext"]["request"], "0x8bef");
        assert_eq!(enable["wext"]["input_length"], 16);
        assert_eq!(
            enable["wext"]["command_bytes_hex"],
            "4d4f4e49544f52203120362032302030"
        );
        assert_eq!(
            enable["wext"]["iwreq_bytes_hex"],
            "776c616e30000000000000000000000000000000100000000000000000000000"
        );
        assert_eq!(
            enable["wext"]["iwreq_bytes_hex"],
            disable["wext"]["iwreq_bytes_hex"]
        );
    }

    #[test]
    fn enforces_the_transport_length_independently_of_the_monitor_grammar() {
        assert_eq!(
            IwRequest32::for_command(&[b'a'; 2046])
                .unwrap()
                .point
                .length,
            2046
        );
        assert!(IwRequest32::for_command(&[b'a'; 2047]).is_err());
        assert!(IwRequest32::for_command(b"\0").is_err());
        assert!(IwRequest32::for_command(b"").is_err());
    }

    #[test]
    fn validates_channel_width_and_secondary_arguments() {
        for args in [
            &["enable", "0", "20"][..],
            &["enable", "256", "20"],
            &["enable", "0x6", "20"],
            &["enable", "6", "40"],
            &["enable", "6", "20", "above"],
            &["disable", "6", "10"],
            &["disable", "35", "80"],
            &["enable", "65", "160"],
        ] {
            assert!(dry_run(args).is_err(), "{args:?}");
        }
        assert_eq!(
            dry_run(&["disable", "6", "40", "above"]).unwrap()["command"],
            "MONITOR 0 6 40 1"
        );
        assert!(dry_run(&["enable", "64", "160"]).is_ok());
        assert!(dry_run(&["enable", "161", "80"]).is_ok());
    }

    #[test]
    fn keeps_transport_completion_distinct_from_device_state() {
        assert_eq!(
            decode(0, 1, b"\0").unwrap()["status"],
            "empty_completion_unconfirmed"
        );
        let message = b"Illegal primary channel 0\0";
        assert_eq!(
            decode(0, message.len(), message).unwrap()["status"],
            "driver_diagnostic"
        );
        assert_eq!(
            decode(0, 7, b"MONITOR").unwrap()["status"],
            "unterminated_completion_unconfirmed"
        );
        assert_eq!(
            decode(0, 8, b"MONITOR\0").unwrap()["state_confirmed"],
            false
        );
        assert_eq!(decode(-95, 0, b"").unwrap()["errno"], 95);
        assert_eq!(decode(-14, 0, b"").unwrap()["status"], "io_or_copy_failure");
        let host_done = b"set monitor config success\0";
        let failed = b"set monitor config fail\0";
        assert_eq!(
            decode(0, host_done.len(), host_done).unwrap()["status"],
            "host_completion_unconfirmed"
        );
        assert_eq!(
            decode(0, failed.len(), failed).unwrap()["status"],
            "driver_reported_failure"
        );
        assert!(decode(i32::MIN, 0, b"").is_err());
        assert!(decode(1, 0, b"").is_err());
        assert!(decode(0, 2048, &[0; 2048]).is_err());
        assert!(decode(0, 2, b"\0").is_err());
        assert!(decode(0, 2, b"\xff\0").is_err());
    }
}
