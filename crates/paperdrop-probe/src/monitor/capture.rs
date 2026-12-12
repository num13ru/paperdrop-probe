use std::ffi::CString;
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{INTERFACE, interrupted};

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

pub fn receive(transmitter: [u8; 6]) -> io::Result<Option<Value>> {
    let mut frame = None;
    observe(INTERFACE, transmitter, |metadata| {
        frame = Some(metadata);
        true
    })?;
    Ok(frame)
}

pub fn observe(
    interface: &str,
    transmitter: [u8; 6],
    mut found: impl FnMut(Value) -> bool,
) -> io::Result<()> {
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
        if let Some(metadata) = metadata(
            &buffer[..(length as usize).min(buffer.len())],
            length as usize,
            transmitter,
        ) && found(metadata)
        {
            return Ok(());
        }
    }
    Ok(())
}

fn metadata(packet: &[u8], wire_length: usize, transmitter: [u8; 6]) -> Option<Value> {
    let fixed = packet.get(..8)?;
    let length = u16::from_le_bytes([fixed[2], fixed[3]]) as usize;
    if fixed[0] != 0 || length < 8 {
        return None;
    }
    let radio = packet.get(..length)?;
    let frame = packet.get(length..)?.get(..24)?;
    let frame_type = (frame[0] >> 2) & 3;
    if frame[0] & 3 != 0 || !matches!(frame_type, 0 | 2) || frame[10..16] != transmitter {
        return None;
    }

    let first = u32::from_le_bytes(fixed[4..8].try_into().ok()?);
    let mut present = first;
    let mut offset = 8_usize;
    while present & (1 << 31) != 0 {
        present = u32::from_le_bytes(radio.get(offset..offset + 4)?.try_into().ok()?);
        offset += 4;
    }
    let tsft = if first & 1 == 0 {
        None
    } else {
        let offset = offset.next_multiple_of(8);
        Some(u64::from_le_bytes(
            radio.get(offset..offset + 8)?.try_into().ok()?,
        ))
    };
    let mut field = if tsft.is_some() {
        offset.next_multiple_of(8) + 8
    } else {
        offset
    };
    for bit in [1, 2] {
        if first & (1 << bit) != 0 {
            radio.get(field)?;
            field += 1;
        }
    }
    let frequency_mhz = if first & (1 << 3) != 0 {
        field = field.next_multiple_of(2);
        let channel = radio.get(field..field + 4)?;
        field += 4;
        Some(u16::from_le_bytes([channel[0], channel[1]]))
    } else {
        None
    };
    if first & (1 << 4) != 0 {
        field = field.next_multiple_of(2);
        radio.get(field..field + 2)?;
        field += 2;
    }
    let signal_dbm = if first & (1 << 5) != 0 {
        Some(*radio.get(field)? as i8)
    } else {
        None
    };
    Some(json!({
        "link_type": "IEEE802_11_RADIOTAP",
        "radiotap_fixed_header_and_selected_fields_valid": true,
        "radiotap_length": length,
        "frame_length": wire_length.checked_sub(length)?,
        "matched_transmitter": true,
        "frequency_mhz": frequency_mhz,
        "signal_dbm": signal_dbm,
        "tsft_us": tsft,
        "frame_type": frame_type,
        "frame_subtype": frame[0] >> 4,
    }))
}
