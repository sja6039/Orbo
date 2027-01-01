//! What the PC and the Car Thing say to each other: one JSON value per line.

use std::io::{BufRead, Error, ErrorKind, Read as _, Result};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::backend::{Command, Live};
use crate::settings::Settings;

pub const PORT: u16 = 7276;
/// Both sides talk every second, so this much silence means the other one is gone.
pub const SILENCE: Duration = Duration::from_secs(5);
/// More than the largest settings file, so a broken sender can't fill the memory.
const MAX_LINE: u64 = 256 * 1024;

/// The time on the PC's wall. The Car Thing has no clock that survives being unplugged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallClock {
    pub hour: u32,
    pub minute: u32,
    pub short_date: String,
    pub long_date: String,
}

/// Everything the Car Thing shows, sent by the PC every second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub settings: Settings,
    pub live: Live,
    pub clock: WallClock,
}

impl Update {
    pub fn to_line(&self) -> String {
        format!("{}\n", json!({"settings": self.settings.to_json(), "live": self.live, "clock": self.clock}))
    }

    pub fn from_line(line: &str) -> Result<Self> {
        let v: Value = serde_json::from_str(line)?;
        Ok(Self {
            settings: Settings::from_json(&v["settings"]),
            live: Live::deserialize(&v["live"])?,
            clock: WallClock::deserialize(&v["clock"])?,
        })
    }
}

pub fn command_to_line(command: &Command) -> String {
    format!("{}\n", json!(command))
}

/// An empty line only says "still here".
pub fn command_from_line(line: &str) -> Result<Option<Command>> {
    let text = line.trim();
    if text.is_empty() { Ok(None) } else { Ok(Some(serde_json::from_str(text)?)) }
}

/// Reads one whole line, and fails when the other side hangs up or never ends it.
pub fn read_line(from: &mut impl BufRead) -> Result<String> {
    let mut line = String::new();
    from.by_ref().take(MAX_LINE).read_line(&mut line)?;
    if line.ends_with('\n') {
        Ok(line)
    } else if line.len() as u64 == MAX_LINE {
        Err(Error::new(ErrorKind::InvalidData, "the line is too long"))
    } else {
        Err(ErrorKind::UnexpectedEof.into())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::backend::{Backend as _, Program};
    use crate::demo::Demo;

    #[test]
    fn an_update_arrives_unchanged() {
        let settings = Settings {
            apps: vec![Program { id: "a\nb".into(), name: "Caf\u{e9}".into() }],
            ..Settings::default()
        };
        let clock = WallClock { hour: 9, minute: 5, short_date: "Fri".into(), long_date: "Friday".into() };
        let update = Update { settings, live: Demo::new(|| 0.0).live().0, clock };
        let line = update.to_line();
        assert_eq!(line.matches('\n').count(), 1);
        assert_eq!(Update::from_line(&line).unwrap(), update);
    }

    #[test]
    fn commands_arrive_unchanged_and_junk_does_not() {
        let all = [
            Command::SetVolume { id: "master".into(), level: 40 },
            Command::SetMute(true),
            Command::PlayPause,
            Command::Launch("steam".into()),
        ];
        for command in all {
            assert_eq!(command_from_line(&command_to_line(&command)).unwrap(), Some(command));
        }
        assert_eq!(command_from_line("\n").unwrap(), None);
        for junk in
            ["GET / HTTP/1.1\r\n", "{\"Run\":\"cmd\"}\n", "{\"SetVolume\":{\"id\":\"a\",\"level\":900}}\n"]
        {
            assert!(command_from_line(junk).is_err());
        }
    }

    #[test]
    fn half_lines_and_endless_lines_are_errors() {
        let mut two = &b"one\ntwo"[..];
        assert_eq!(read_line(&mut two).unwrap(), "one\n");
        assert_eq!(read_line(&mut two).unwrap_err().kind(), ErrorKind::UnexpectedEof);
        let endless = vec![b'x'; MAX_LINE as usize + 1];
        assert_eq!(read_line(&mut &endless[..]).unwrap_err().kind(), ErrorKind::InvalidData);
    }
}
