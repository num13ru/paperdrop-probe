#[cfg_attr(not(target_os = "linux"), path = "capture/coverage.rs")]
mod coverage;
#[cfg_attr(not(target_os = "linux"), path = "capture/frame.rs")]
mod frame;
#[cfg(test)]
#[cfg_attr(not(target_os = "linux"), path = "capture/tests.rs")]
mod tests;

#[cfg(target_os = "linux")]
use std::ffi::CString;
#[cfg(target_os = "linux")]
use std::fs;
use std::io;
#[cfg(target_os = "linux")]
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

use serde_json::{Value, json};

#[cfg(target_os = "linux")]
use super::{INTERFACE, interrupted};
use frame::{Frame, Mac, ParseError};

#[cfg(target_os = "linux")]
pub(super) use coverage::Coverage;

pub fn parse_mac(address: &str) -> io::Result<[u8; 6]> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Expected one owned transmitter MAC address",
        )
    };
    let mut bytes = [0; 6];
    let mut fields = address.split(':');
    for byte in &mut bytes {
        let field = fields
            .next()
            .filter(|field| field.len() == 2)
            .ok_or_else(invalid)?;
        *byte = u8::from_str_radix(field, 16).map_err(|_| invalid())?;
    }
    if fields.next().is_some() || bytes[0] & 1 != 0 || bytes == [0; 6] {
        return Err(invalid());
    }
    Ok(bytes)
}

pub(super) fn parse_transmitters(input: &str) -> io::Result<Vec<Mac>> {
    let mut transmitters = Vec::new();
    for field in input.split(',') {
        let address = parse_mac(field)?;
        if transmitters.len() == 3 || transmitters.contains(&address) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Specify one to three distinct owned transmitter MAC addresses",
            ));
        }
        transmitters.push(address);
    }
    Ok(transmitters)
}

#[cfg(target_os = "linux")]
pub fn receive(transmitter: [u8; 6]) -> io::Result<Option<Value>> {
    let mut frame = None;
    observe(INTERFACE, |bytes, wire_length| {
        let Some(packet) = Radiotap::parse(bytes)
            .and_then(|radio| radio.packet(bytes, wire_length))
            .ok()
            .filter(|packet| {
                matches!(packet.frame.kind, 0 | 2)
                    && packet.frame.usable_transmitter() == Some(transmitter)
            })
        else {
            return false;
        };
        frame = Some(packet.sample());
        true
    })?;
    Ok(frame)
}

#[cfg(target_os = "linux")]
pub(super) struct SocketStats {
    pub packets: u32,
    pub drops: u32,
}

#[cfg(target_os = "linux")]
pub(super) fn observe(
    interface: &str,
    mut found: impl FnMut(&[u8], usize) -> bool,
) -> io::Result<Option<SocketStats>> {
    // ARPHRD_IEEE80211_RADIOTAP describes the interface's packet header format.
    let sysfs = format!("/sys/class/net/{interface}/type");
    if fs::read_to_string(sysfs)?.trim() != "803" {
        return Err(io::Error::other(
            "Monitor interface does not expose Radiotap frames",
        ));
    }
    let name = CString::new(interface)?;
    let index = unsafe { libc::if_nametoindex(name.as_ptr()) };
    if index == 0 {
        return Err(io::Error::last_os_error());
    }

    // Protocol zero prevents reception until the socket is bound to the test interface.
    let fd = unsafe {
        libc::socket(
            libc::AF_PACKET,
            libc::SOCK_RAW | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            0,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let socket = unsafe { OwnedFd::from_raw_fd(fd) };
    let mut address: libc::sockaddr_ll = unsafe { std::mem::zeroed() };
    address.sll_family = libc::AF_PACKET as _;
    address.sll_protocol = (libc::ETH_P_ALL as u16).to_be();
    address.sll_ifindex = index as _;
    if unsafe {
        libc::bind(
            socket.as_raw_fd(),
            (&raw const address).cast(),
            size_of_val(&address) as _,
        )
    } < 0
    {
        return Err(io::Error::last_os_error());
    }

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut buffer = [0_u8; 4096];
    let mut ready = libc::pollfd {
        fd: socket.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    while !interrupted() && Instant::now() < deadline {
        let result = unsafe { libc::poll(&mut ready, 1, 100) };
        if result == 0 {
            continue;
        }
        if result < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if ready.revents & libc::POLLIN == 0 {
            return Err(io::Error::other(
                "Monitor socket became unavailable during reception",
            ));
        }
        let length = unsafe {
            libc::recv(
                socket.as_raw_fd(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                libc::MSG_TRUNC,
            )
        };
        if length < 0 {
            let error = io::Error::last_os_error();
            if matches!(
                error.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            ) {
                continue;
            }
            return Err(error);
        }
        let wire_length = length as usize;
        if found(&buffer[..wire_length.min(buffer.len())], wire_length) {
            break;
        }
    }
    let mut stats = libc::tpacket_stats {
        tp_packets: 0,
        tp_drops: 0,
    };
    let mut length = size_of_val(&stats) as libc::socklen_t;
    let status = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_PACKET,
            libc::PACKET_STATISTICS,
            (&raw mut stats).cast(),
            &mut length,
        )
    };
    Ok(
        (status == 0 && length as usize == size_of_val(&stats)).then_some(SocketStats {
            packets: stats.tp_packets,
            drops: stats.tp_drops,
        }),
    )
}

#[derive(Clone, Copy)]
struct Radiotap {
    length: usize,
    flags: u8,
    tsft: Option<u64>,
    frequency_mhz: Option<u16>,
    signal_dbm: Option<i8>,
}

impl Radiotap {
    fn parse(packet: &[u8]) -> Result<Self, ParseError> {
        let fixed = packet.get(..8).ok_or(ParseError::Truncated)?;
        let length = usize::from(u16::from_le_bytes([fixed[2], fixed[3]]));
        if fixed[0] != 0 || length < 8 {
            return Err(ParseError::Malformed);
        }
        let radio = packet.get(..length).ok_or(ParseError::Truncated)?;
        let first = u32::from_le_bytes(fixed[4..8].try_into().unwrap());
        let mut present = first;
        let mut offset = 8;
        while present & (1 << 31) != 0 {
            present = u32::from_le_bytes(read_field(radio, &mut offset)?);
        }
        let tsft = if first & 1 != 0 {
            offset = offset.next_multiple_of(8);
            Some(u64::from_le_bytes(read_field(radio, &mut offset)?))
        } else {
            None
        };
        let flags = if first & (1 << 1) != 0 {
            read_field::<1>(radio, &mut offset)?[0]
        } else {
            0
        };
        if first & (1 << 2) != 0 {
            read_field::<1>(radio, &mut offset)?;
        }
        let frequency_mhz = if first & (1 << 3) != 0 {
            offset = offset.next_multiple_of(2);
            let [low, high, _, _] = read_field(radio, &mut offset)?;
            Some(u16::from_le_bytes([low, high]))
        } else {
            None
        };
        if first & (1 << 4) != 0 {
            offset = offset.next_multiple_of(2);
            read_field::<2>(radio, &mut offset)?;
        }
        let signal_dbm = if first & (1 << 5) != 0 {
            Some(read_field::<1>(radio, &mut offset)?[0] as i8)
        } else {
            None
        };
        Ok(Self {
            length,
            flags,
            tsft,
            frequency_mhz,
            signal_dbm,
        })
    }

    fn packet(self, bytes: &[u8], wire_length: usize) -> Result<Packet, ParseError> {
        let fcs_len = if self.flags & 0x10 != 0 { 4 } else { 0 };
        let frame_length = wire_length
            .checked_sub(self.length)
            .ok_or(ParseError::Truncated)?;
        let end = wire_length
            .checked_sub(fcs_len)
            .ok_or(ParseError::Truncated)?;
        let frame = Frame::parse(
            bytes
                .get(self.length..end.min(bytes.len()))
                .ok_or(ParseError::Truncated)?,
        )?;
        let header_len = if self.flags & 0x20 != 0 {
            frame.header_len.next_multiple_of(4)
        } else {
            frame.header_len
        };
        let body_bytes_present = frame_length > header_len + fcs_len;
        Ok(Packet {
            frame,
            radio: self,
            frame_length,
            body_bytes_present,
        })
    }
}

// Bytes missing inside the declared Radiotap region are malformed. A region
// extending past the available packet is classified separately as truncated.
fn read_field<const N: usize>(radio: &[u8], offset: &mut usize) -> Result<[u8; N], ParseError> {
    let bytes = radio
        .get(*offset..*offset + N)
        .ok_or(ParseError::Malformed)?;
    *offset += N;
    Ok(bytes.try_into().unwrap())
}

struct Packet {
    frame: Frame,
    radio: Radiotap,
    frame_length: usize,
    body_bytes_present: bool,
}

impl Packet {
    fn sample(&self) -> Value {
        let frame = self.frame;
        json!({
            "link_type": "IEEE802_11_RADIOTAP",
            "radiotap_fixed_header_and_selected_fields_valid": true,
            "radiotap_length": self.radio.length,
            "frame_length": self.frame_length,
            "matched_transmitter": true,
            "frequency_mhz": self.radio.frequency_mhz,
            "signal_dbm": self.radio.signal_dbm,
            "tsft_us": self.radio.tsft,
            "bad_fcs_reported": self.radio.flags & 0x40 != 0,
            "frame_type": frame.kind,
            "frame_subtype": frame.subtype,
            "subtype_name": frame::subtype_name(frame.kind, frame.subtype),
            "protected": frame.protected,
            "to_ds": frame.to_ds,
            "from_ds": frame.from_ds,
            "receiver_is_group": frame.receiver[0] & 1 != 0,
            "source_address_present": frame.source.is_some(),
            "destination_address_present": frame.destination.is_some(),
            "bssid_present": frame.bssid.is_some(),
            "payload_capable_subtype": frame.payload_capable(),
            "body_bytes_present": self.body_bytes_present,
        })
    }
}
