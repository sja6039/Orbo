//! Finds the Car Thing on the USB cable and keeps talking to it, even while the window is minimized.

use std::io::{BufReader, Result, Write as _};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpStream};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use orbo_core::backend::Command;
use orbo_core::wire::{PORT, SILENCE, Update, command_from_line, read_line};

const BEAT: Duration = Duration::from_secs(1);
const RETRY: Duration = Duration::from_secs(2);

/// Only the Car Thing's own USB network counts, so nothing else on the home network can
/// answer to its name and control this PC.
#[cfg(any(windows, test))]
fn is_usb(address: &SocketAddr) -> bool {
    matches!(address.ip(), std::net::IpAddr::V4(ip) if ip.octets()[..3] == [10, 42, 1])
}

#[cfg(windows)]
pub fn on_usb() -> Result<SocketAddr> {
    use std::io::{Error, ErrorKind};
    use std::net::ToSocketAddrs as _;

    let missing = || Error::new(ErrorKind::NotFound, "no Car Thing on USB");
    ("orbo.local", PORT).to_socket_addrs()?.find(is_usb).ok_or_else(missing)
}

/// The demo talks to `orbo-device` running on the same computer.
pub fn on_this_computer() -> Result<SocketAddr> {
    Ok((Ipv4Addr::LOCALHOST, PORT).into())
}

fn listen(stream: &TcpStream, on_command: &impl Fn(Command)) -> Result<()> {
    let mut lines = BufReader::new(stream);
    loop {
        if let Some(command) = command_from_line(&read_line(&mut lines)?)? {
            on_command(command);
        }
    }
}

/// Sends an update every second and after every change. Returns when the Car Thing is gone,
/// with `false` when Orbo itself is closing.
fn talk(
    mut stream: &TcpStream,
    update: &impl Fn() -> Update,
    changes: &Receiver<()>,
    on_command: &(impl Fn(Command) + Sync),
) -> bool {
    std::thread::scope(|threads| {
        threads.spawn(|| {
            // Any error means the Car Thing is gone, and closing makes the sender below notice.
            let _ = listen(stream, on_command);
            let _ = stream.shutdown(Shutdown::Both);
        });
        let open = loop {
            if stream.write_all(update().to_line().as_bytes()).is_err() {
                break true;
            }
            if changes.recv_timeout(BEAT) == Err(RecvTimeoutError::Disconnected) {
                break false;
            }
            changes.try_iter().for_each(drop);
        };
        let _ = stream.shutdown(Shutdown::Both);
        open
    })
}

fn connect(find: fn() -> Result<SocketAddr>) -> Result<TcpStream> {
    let stream = TcpStream::connect_timeout(&find()?, RETRY)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(SILENCE))?;
    stream.set_write_timeout(Some(SILENCE))?;
    Ok(stream)
}

pub fn run(
    find: fn() -> Result<SocketAddr>,
    update: impl Fn() -> Update,
    changes: &Receiver<()>,
    on_command: impl Fn(Command) + Sync,
    on_connected: impl Fn(bool),
) {
    loop {
        // Not being plugged in is normal, so it isn't reported as a problem.
        if let Ok(stream) = connect(find) {
            on_connected(true);
            let still_open = talk(&stream, &update, changes, &on_command);
            on_connected(false);
            if !still_open {
                return;
            }
        }
        changes.try_iter().for_each(drop);
        if changes.recv_timeout(RETRY) == Err(RecvTimeoutError::Disconnected) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_usb_network_is_trusted() {
        let at = |ip: [u8; 4]| SocketAddr::from((ip, PORT));
        assert!(is_usb(&at([10, 42, 1, 2])));
        assert!(!is_usb(&at([192, 168, 1, 20])));
        assert!(!is_usb(&at([10, 42, 2, 2])));
    }
}
