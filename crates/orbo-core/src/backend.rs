//! What Orbo needs from a PC. `demo` and the app's Windows module both provide it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// The ID of the volume that covers the whole PC.
pub const MASTER: &str = "master";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume {
    pub id: String,
    pub name: String,
    pub level: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Media {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub position: u32,
    pub duration: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub name: String,
    pub text: String,
    pub percent: u8,
    pub is_temperature: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Live {
    pub volumes: Vec<Volume>,
    pub muted: bool,
    pub media: Option<Media>,
    pub readings: Vec<Reading>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    SetVolume { id: String, level: u8 },
    SetMute(bool),
    PlayPause,
    Launch(String),
}

pub type Result<T> = std::result::Result<T, String>;

pub trait Backend {
    /// The current values, and a message for anything that couldn't be read.
    fn live(&mut self) -> (Live, Option<String>);
    fn set_volume(&mut self, id: &str, level: u8) -> Result<()>;
    fn set_mute(&mut self, on: bool) -> Result<()>;
    fn play_pause(&mut self) -> Result<()>;
}

/// "discord.exe" becomes "Discord".
pub fn friendly_name(exe: &str) -> String {
    let known = [
        ("msedge.exe", "Edge"),
        ("wow.exe", "WoW"),
        ("vlc.exe", "VLC"),
        ("obs64.exe", "OBS"),
        ("steamwebhelper.exe", "Steam"),
    ];
    if let Some((_, name)) = known.iter().find(|(id, _)| *id == exe) {
        return (*name).to_owned();
    }
    let stem = exe.strip_suffix(".exe").unwrap_or(exe);
    let mut letters = stem.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// First seen, first listed, so moons don't swap places while the dial turns.
pub fn keep_order(before: &[String], found: &BTreeSet<String>) -> Vec<String> {
    let stayed = before.iter().filter(|id| found.contains(*id));
    let arrived = found.iter().filter(|id| !before.contains(id));
    stayed.chain(arrived).cloned().collect()
}

/// Orbo opens a program only when it's in the launcher and the PC still lists it.
pub fn check_launch(id: &str, launcher: &[Program], installed: &[Program]) -> Result<()> {
    if !launcher.iter().any(|p| p.id == id) {
        return Err("That program is not in your launcher.".to_owned());
    }
    if !installed.iter().any(|p| p.id == id) {
        return Err("Windows no longer lists that program. Remove it and add it again.".to_owned());
    }
    Ok(())
}

/// Keeps only the last level for each volume, so a fast dial can't build up a queue.
pub fn coalesce(commands: Vec<Command>) -> Vec<Command> {
    let is_stale = |i: usize, c: &Command| {
        let Command::SetVolume { id, .. } = c else { return false };
        commands[i + 1..]
            .iter()
            .any(|later| matches!(later, Command::SetVolume { id: other, .. } if other == id))
    };
    commands.iter().enumerate().filter(|(i, c)| !is_stale(*i, c)).map(|(_, c)| c.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_launcher_programs_open() {
        let steam = Program { id: "steam".into(), name: "Steam".into() };
        let bad = Program { id: "C:\\bad.exe".into(), name: "Bad".into() };
        let installed = [steam.clone()];
        assert!(check_launch("steam", &[], &installed).is_err());
        assert!(check_launch("C:\\bad.exe", &[bad], &installed).is_err());
        assert!(check_launch("steam", &[steam], &installed).is_ok());
    }

    #[test]
    fn a_fast_dial_sends_only_the_last_level() {
        let set = |id: &str, level| Command::SetVolume { id: id.into(), level };
        let sent = coalesce(vec![set("a", 1), set("b", 5), Command::PlayPause, set("a", 2), set("a", 3)]);
        assert_eq!(sent, [set("b", 5), Command::PlayPause, set("a", 3)]);
    }

    #[test]
    fn program_names_read_well() {
        assert_eq!(["discord.exe", "vlc.exe", "tool", ""].map(friendly_name), ["Discord", "VLC", "Tool", ""]);
    }

    #[test]
    fn moons_keep_their_places() {
        let found = |ids: &[&str]| ids.iter().map(|s| (*s).to_owned()).collect::<BTreeSet<_>>();
        let first = keep_order(&[], &found(&["b", "c"]));
        assert_eq!(keep_order(&first, &found(&["a", "b", "c"])), ["b", "c", "a"]);
        assert_eq!(keep_order(&first, &found(&["c"])), ["c"]);
    }
}
