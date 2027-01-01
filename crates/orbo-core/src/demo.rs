//! Sample data, so Orbo can be tried or worked on without Windows.

use crate::backend::{Backend, Live, MASTER, Media, Program, Reading, Result, Volume};

const SONG_SECONDS: f64 = 212.0;

/// `clock` returns seconds and is passed in so tests control the time.
pub struct Demo<C: Fn() -> f64> {
    clock: C,
    volumes: Vec<Volume>,
    muted: bool,
    playing: bool,
    position: f64,
    checked_at: f64,
}

pub fn programs() -> Vec<Program> {
    ["Browser", "Calculator", "Notepad", "Spotify", "Steam", "VS Code"]
        .map(|name| Program { id: format!("demo.{}", name.to_lowercase()), name: name.to_owned() })
        .to_vec()
}

impl<C: Fn() -> f64> Demo<C> {
    pub fn new(clock: C) -> Self {
        let volumes = [
            (MASTER, "Everything", 64),
            ("game.exe", "Game", 70),
            ("spotify.exe", "Spotify", 45),
            ("chrome.exe", "Chrome", 30),
            ("discord.exe", "Discord", 55),
        ]
        .map(|(id, name, level)| Volume { id: id.to_owned(), name: name.to_owned(), level })
        .to_vec();
        let checked_at = clock();
        Self { clock, volumes, muted: false, playing: true, position: 74.0, checked_at }
    }

    fn advance_song(&mut self) {
        let now = (self.clock)();
        if self.playing {
            self.position = (self.position + now - self.checked_at) % SONG_SECONDS;
        }
        self.checked_at = now;
    }
}

impl<C: Fn() -> f64> Backend for Demo<C> {
    fn live(&mut self) -> (Live, Option<String>) {
        self.advance_song();
        let now = self.checked_at;
        let wave =
            |middle: f64, swing: f64, seconds: f64| (middle + swing * (now / seconds).sin()).round() as u8;
        let reading = |name: &str, percent, unit, is_temperature| Reading {
            name: name.to_owned(),
            text: format!("{percent}{unit}"),
            percent,
            is_temperature,
        };
        let live = Live {
            volumes: self.volumes.clone(),
            muted: self.muted,
            media: Some(Media {
                title: "Night Bus Home".to_owned(),
                artist: "The Soft Errors".to_owned(),
                playing: self.playing,
                position: self.position as u32,
                duration: SONG_SECONDS as u32,
            }),
            readings: vec![
                reading("CPU", wave(34.0, 18.0, 5.0), "%", false),
                reading("GPU", wave(60.0, 25.0, 7.0), "%", false),
                reading("GPU temp", wave(66.0, 6.0, 11.0), "\u{b0}", true),
                reading("Memory", wave(47.0, 3.0, 20.0), "%", false),
            ],
        };
        (live, None)
    }

    fn set_volume(&mut self, id: &str, level: u8) -> Result<()> {
        let missing = || format!("{id} is not playing sound.");
        self.volumes.iter_mut().find(|v| v.id == id).ok_or_else(missing)?.level = level;
        Ok(())
    }

    fn set_mute(&mut self, on: bool) -> Result<()> {
        self.muted = on;
        Ok(())
    }

    fn play_pause(&mut self) -> Result<()> {
        self.advance_song();
        self.playing = !self.playing;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn commands_change_the_sample_pc() {
        let time = Cell::new(0.0);
        let mut demo = Demo::new(|| time.get());
        demo.set_volume("spotify.exe", 12).unwrap();
        demo.set_mute(true).unwrap();
        assert!(demo.set_volume("gone.exe", 1).is_err());
        time.set(10.0);
        demo.play_pause().unwrap();
        time.set(60.0);
        let (live, _) = demo.live();
        assert_eq!(live.volumes[2].level, 12);
        assert!(live.muted);
        let media = live.media.unwrap();
        assert_eq!((media.playing, media.position), (false, 84));
    }
}
