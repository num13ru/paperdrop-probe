use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixDatagram;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::{
    IwRequest32, MonitorConfig, Operation, WEXT_BUFFER_BYTES, WEXT_DRIVER_REQUEST, decode, hex,
};

const HEADER_BYTES: usize = 22;
const IOCTL_DEADLINE: Duration = Duration::from_secs(35);

pub enum ResultState {
    Returned(Value),
    Unconfirmed(Value),
}

pub fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn issue(channel: u8, enable: bool, mut observe: impl FnMut()) -> io::Result<ResultState> {
    let command = MonitorConfig {
        operation: if enable {
            Operation::Enable
        } else {
            Operation::Disable
        },
        channel,
        bandwidth_mhz: 20,
        secondary_above: false,
    }
    .command();
    let mut request = IwRequest32::for_command(command.as_bytes()).map_err(io::Error::other)?;
    let mut record = [0_u8; WEXT_BUFFER_BYTES + HEADER_BYTES];
    record[HEADER_BYTES..HEADER_BYTES + command.len()].copy_from_slice(command.as_bytes());
    request.point.pointer = record[HEADER_BYTES..].as_mut_ptr() as u32;

    // The ioctl only requires a socket descriptor. It never uses this socket to send traffic.
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let socket = unsafe { OwnedFd::from_raw_fd(fd) };
    let (parent, child) = UnixDatagram::pair()?;
    parent.set_nonblocking(true)?;
    let started = Instant::now();
    // The probe runs without other threads. The child shares no writable memory with
    // the parent and exits via _exit. An uninterruptible driver may outlive either process.
    let pid = unsafe { libc::fork() };
    if pid < 0 {
        return Err(io::Error::last_os_error());
    }
    if pid == 0 {
        unsafe {
            // Signals request recovery in the parent. Let the child finish its single ioctl.
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
            libc::signal(libc::SIGINT, libc::SIG_IGN);
            libc::signal(libc::SIGTERM, libc::SIG_IGN);
        }
        let invoked_at = unix_ms();
        let result =
            unsafe { libc::ioctl(socket.as_raw_fd(), WEXT_DRIVER_REQUEST as _, &mut request) };
        let status = if result < 0 {
            -io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EIO)
        } else {
            result
        };
        record[..4].copy_from_slice(&status.to_le_bytes());
        record[4..6].copy_from_slice(&request.point.length.to_le_bytes());
        record[6..14].copy_from_slice(&invoked_at.to_le_bytes());
        record[14..HEADER_BYTES].copy_from_slice(&unix_ms().to_le_bytes());
        let sent = unsafe {
            libc::send(
                child.as_raw_fd(),
                record.as_ptr().cast(),
                record.len(),
                libc::MSG_DONTWAIT,
            )
        };
        unsafe { libc::_exit(if sent as usize == record.len() { 0 } else { 1 }) };
    }
    drop(child);
    let mut status = 0;
    loop {
        observe();
        let wait = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
        if wait == pid {
            break;
        }
        if wait < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Ok(ResultState::Unconfirmed(
                json!({"outcome": "wait_failed", "error": io::Error::last_os_error().to_string()}),
            ));
        }
        if started.elapsed() >= IOCTL_DEADLINE {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
            let reaped = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) } == pid;
            return Ok(ResultState::Unconfirmed(
                json!({"outcome": "ioctl_deadline", "worker_reaped": reaped, "elapsed_ms": started.elapsed().as_millis()}),
            ));
        }
        thread::sleep(Duration::from_millis(25));
    }
    match parent.recv(&mut record) {
        Ok(length) if length == record.len() => {}
        _ => {
            return Ok(ResultState::Unconfirmed(
                json!({"outcome": "worker_returned_without_response", "elapsed_ms": started.elapsed().as_millis()}),
            ));
        }
    }
    let kernel_status = i32::from_le_bytes(record[..4].try_into().unwrap());
    let length = usize::from(u16::from_le_bytes(record[4..6].try_into().unwrap()));
    let bytes = &record[HEADER_BYTES..];
    let decoded = decode(kernel_status, length, bytes)
        .unwrap_or_else(|error| json!({"status": "invalid_response", "error": error}));
    Ok(ResultState::Returned(json!({
        "request": command,
        "invoked_unix_ms": u64::from_le_bytes(record[6..14].try_into().unwrap()),
        "completed_unix_ms": u64::from_le_bytes(record[14..HEADER_BYTES].try_into().unwrap()),
        "kernel_status": kernel_status,
        "errno": (kernel_status < 0).then(|| -kernel_status),
        "returned_length": length,
        "response_bytes_hex": (kernel_status == 0).then(|| hex(&bytes[..length.min(bytes.len())])),
        "elapsed_ms": started.elapsed().as_millis(),
        "decoded": decoded,
    })))
}
