use std::io;

const HEADER_LEN: usize = 16;
const GENERIC_HEADER_LEN: usize = 4;
const CONTROLLER_ID: u16 = 0x10;
const SEQUENCE: u32 = 1;

// Query the Generic Netlink controller. This opens no nl80211 subscriptions.
#[cfg(target_os = "linux")]
pub fn nl80211_family(socket: &std::os::fd::OwnedFd) -> io::Result<u16> {
    use std::os::fd::AsRawFd;

    const FAMILY_NAME: &[u8] = b"nl80211\0";
    const REQUEST_LEN: u32 = (HEADER_LEN + GENERIC_HEADER_LEN + 4 + FAMILY_NAME.len()) as u32;
    let mut request = Vec::with_capacity(REQUEST_LEN as usize);
    request.extend(REQUEST_LEN.to_ne_bytes());
    request.extend(CONTROLLER_ID.to_ne_bytes());
    request.extend((libc::NLM_F_REQUEST as u16).to_ne_bytes());
    request.extend(SEQUENCE.to_ne_bytes());
    request.extend(0_u32.to_ne_bytes()); // Port ID assigned by the kernel on send.
    request.extend([3, 1, 0, 0]); // CTRL_CMD_GETFAMILY, version 1.
    request.extend(((4 + FAMILY_NAME.len()) as u16).to_ne_bytes());
    request.extend(2_u16.to_ne_bytes()); // CTRL_ATTR_FAMILY_NAME.
    request.extend(FAMILY_NAME);

    let timeout = libc::timeval {
        tv_sec: 2,
        tv_usec: 0,
    };
    // The fd is live and the option value has the kernel's timeval layout.
    let result = unsafe {
        libc::setsockopt(
            socket.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            (&raw const timeout).cast(),
            size_of::<libc::timeval>() as _,
        )
    };
    if result < 0 {
        return Err(io::Error::last_os_error());
    }

    // A zero-initialized Netlink address with no port ID or groups targets the kernel.
    let mut kernel: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    kernel.nl_family = libc::AF_NETLINK as _;
    let sent = unsafe {
        libc::sendto(
            socket.as_raw_fd(),
            request.as_ptr().cast(),
            request.len(),
            0,
            (&raw const kernel).cast(),
            size_of::<libc::sockaddr_nl>() as _,
        )
    };
    if sent < 0 {
        return Err(io::Error::last_os_error());
    }
    if sent as usize != request.len() {
        return Err(invalid("Incomplete Generic Netlink request"));
    }

    let mut response = vec![0_u8; 64 * 1024];
    let mut sender: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    let mut sender_len = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
    // recvfrom writes at most response.len() bytes. MSG_TRUNC reports the full datagram length.
    let len = unsafe {
        libc::recvfrom(
            socket.as_raw_fd(),
            response.as_mut_ptr().cast(),
            response.len(),
            libc::MSG_TRUNC,
            (&raw mut sender).cast(),
            &mut sender_len,
        )
    };
    if len < 0 {
        return Err(io::Error::last_os_error());
    }
    if sender_len as usize != size_of::<libc::sockaddr_nl>()
        || sender.nl_family != libc::AF_NETLINK as libc::sa_family_t
        || sender.nl_pid != 0
        || len as usize > response.len()
    {
        return Err(invalid("Invalid Generic Netlink datagram"));
    }
    parse_family(&response[..len as usize])
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn parse_family(datagram: &[u8]) -> io::Result<u16> {
    fn u16_at(bytes: &[u8], offset: usize) -> u16 {
        u16::from_ne_bytes(bytes[offset..offset + 2].try_into().unwrap())
    }
    fn u32_at(bytes: &[u8], offset: usize) -> u32 {
        u32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap())
    }

    if datagram.len() < HEADER_LEN || u32_at(datagram, 8) != SEQUENCE {
        return Err(invalid("Invalid Generic Netlink message header"));
    }
    let length = u32_at(datagram, 0) as usize;
    if length < HEADER_LEN + GENERIC_HEADER_LEN || length > datagram.len() {
        return Err(invalid("Truncated Generic Netlink message"));
    }
    let payload = &datagram[HEADER_LEN..length];
    let message_type = u16_at(datagram, 4);
    if message_type == 2 {
        // NLMSG_ERROR carries a negative errno from the kernel.
        let errno = (u32_at(payload, 0) as i32)
            .checked_neg()
            .filter(|errno| *errno > 0)
            .ok_or_else(|| invalid("Unexpected Generic Netlink acknowledgement"))?;
        return Err(io::Error::from_raw_os_error(errno));
    }
    if message_type != CONTROLLER_ID || payload[0] != 1 {
        return Err(invalid("Unexpected Generic Netlink controller reply"));
    }

    let mut attrs = &payload[GENERIC_HEADER_LEN..];
    while attrs.len() >= 4 {
        let attr_len = u16_at(attrs, 0) as usize;
        if attr_len < 4 || attrs.len() < attr_len.next_multiple_of(4) {
            return Err(invalid("Truncated Generic Netlink attribute"));
        }
        if u16_at(attrs, 2) & 0x3fff == 1 && attr_len == 6 {
            return Ok(u16_at(attrs, 4)); // CTRL_ATTR_FAMILY_ID.
        }
        attrs = &attrs[attr_len.next_multiple_of(4)..];
    }
    Err(invalid("Generic Netlink reply lacks a family ID"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(kind: u16, payload: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(((HEADER_LEN + payload.len()) as u32).to_ne_bytes());
        bytes.extend(kind.to_ne_bytes());
        bytes.extend(0_u16.to_ne_bytes());
        bytes.extend(SEQUENCE.to_ne_bytes());
        bytes.extend(0_u32.to_ne_bytes());
        bytes.extend(payload);
        bytes
    }

    #[test]
    fn decodes_family_id_and_rejects_truncation() {
        let mut payload = vec![1, 2, 0, 0];
        payload.extend(6_u16.to_ne_bytes());
        payload.extend(1_u16.to_ne_bytes());
        payload.extend(27_u16.to_ne_bytes());
        payload.extend([0, 0]);
        let bytes = message(CONTROLLER_ID, &payload);
        assert_eq!(parse_family(&bytes).unwrap(), 27);
        for end in 0..bytes.len() {
            assert_eq!(
                parse_family(&bytes[..end]).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }

    #[test]
    fn preserves_kernel_errno() {
        let bytes = message(2, &(-2_i32).to_ne_bytes());
        assert_eq!(parse_family(&bytes).unwrap_err().raw_os_error(), Some(2));
    }
}
