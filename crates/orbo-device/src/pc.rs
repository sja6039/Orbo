//! Waits for the PC to connect, then shows what it sends and passes commands back.

use std::io::{BufReader, Result, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard};

use orbo_core::backend::Command;
use orbo_core::wire::{SILENCE, Update, command_to_line, read_line};

#[derive(Default)]
struct Shared {
    update: Option<Update>,
    stream: Option<TcpStream>,
}

pub struct Pc(Arc<Mutex<Shared>>);

fn open(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

fn listen(stream: TcpStream, shared: &Mutex<Shared>, wake: &impl Fn()) -> Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(SILENCE))?;
    stream.set_write_timeout(Some(SILENCE))?;
    let mut lines = BufReader::new(stream.try_clone()?);
    loop {
        let update = Update::from_line(&read_line(&mut lines)?)?;
        let mut shared = open(shared);
        shared.update = Some(update);
        shared.stream.get_or_insert(stream.try_clone()?).write_all(b"\n")?;
        drop(shared);
        wake();
    }
}

impl Pc {
    /// Talks to one PC at a time and waits for the next when it leaves.
    pub fn wait(listener: TcpListener, wake: impl Fn() + Send + 'static) -> Self {
        let shared = Arc::<Mutex<Shared>>::default();
        let ours = shared.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if let Err(e) = stream.and_then(|stream| listen(stream, &ours, &wake)) {
                    eprintln!("The PC left: {e}");
                }
                open(&ours).stream = None;
                wake();
            }
        });
        Self(shared)
    }

    pub fn is_connected(&self) -> bool {
        open(&self.0).stream.is_some()
    }

    /// The newest update, handed over once.
    pub fn news(&self) -> Option<Update> {
        open(&self.0).update.take()
    }

    pub fn send(&self, commands: &[Command]) {
        let mut shared = open(&self.0);
        let lines: String = commands.iter().map(command_to_line).collect();
        if let Some(Err(e)) = shared.stream.as_mut().map(|s| s.write_all(lines.as_bytes())) {
            eprintln!("Could not reach the PC: {e}");
            shared.stream = None;
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::{Duration, Instant};

    use orbo_core::backend::Live;
    use orbo_core::settings::Settings;
    use orbo_core::wire::{WallClock, command_from_line};

    use super::*;

    fn until(ready: impl Fn() -> bool) {
        let give_up = Instant::now() + Duration::from_secs(5);
        while !ready() {
            assert!(Instant::now() < give_up, "nothing happened");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn survives_junk_and_talks_to_each_pc_in_turn() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let pc = Pc::wait(listener, || {});
        TcpStream::connect(address).unwrap().write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();

        let clock = WallClock { hour: 1, minute: 2, short_date: String::new(), long_date: String::new() };
        let update = Update { settings: Settings::default(), live: Live::default(), clock };
        for _ in 0..2 {
            let mut stream = TcpStream::connect(address).unwrap();
            stream.write_all(update.to_line().as_bytes()).unwrap();
            until(|| pc.is_connected());
            assert_eq!(pc.news(), Some(update.clone()));
            pc.send(&[Command::PlayPause]);
            let mut lines = BufReader::new(stream);
            assert_eq!(command_from_line(&read_line(&mut lines).unwrap()).unwrap(), None);
            let command = command_from_line(&read_line(&mut lines).unwrap()).unwrap();
            assert_eq!(command, Some(Command::PlayPause));
            drop(lines);
            until(|| !pc.is_connected());
        }
    }
}
