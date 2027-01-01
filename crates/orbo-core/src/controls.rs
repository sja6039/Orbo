//! What the dial, buttons and touch do. Every step returns a new state and what to tell the PC.

use crate::backend::{Command, Live, Media, Volume};
use crate::look::Action;
use crate::settings::Settings;

const VOLUME_STEP: i32 = 4;
const PEEK_SECONDS: f64 = 1.6;
const OPENING_SECONDS: f64 = 1.5;
/// Ignore the PC's readings briefly after a change, or an old level flickers back.
const HOLD_SECONDS: f64 = 1.2;
const IDLE_SECONDS: f64 = 60.0;
const HISTORY: usize = 24;
const HOT_DEGREES: u8 = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Volume,
    Launch,
    Music,
    Pc,
}

impl Page {
    pub const ALL: [Self; 4] = [Self::Volume, Self::Launch, Self::Music, Self::Pc];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Turn(i32),
    Press,
    Button(usize),
    Tile(Page),
    Mute,
    Back,
    Wake,
    Rest,
}

#[derive(Clone, Debug)]
pub struct Controls {
    pub page: Page,
    pub channel: usize,
    pub app: usize,
    pub stat: usize,
    pub steps_turned: i32,
    pub idle: bool,
    pub volumes: Vec<Volume>,
    pub live: Live,
    pub cpu_history: Vec<u8>,
    peek_until: f64,
    opening_until: f64,
    held_until: f64,
    last_input: f64,
}

type Step = (Controls, Vec<Command>);

impl Controls {
    pub fn new(now: f64) -> Self {
        Self {
            page: Page::Volume,
            channel: 0,
            app: 0,
            stat: 0,
            steps_turned: 0,
            idle: false,
            volumes: vec![],
            live: Live::default(),
            cpu_history: vec![0; HISTORY],
            peek_until: 0.0,
            opening_until: 0.0,
            held_until: 0.0,
            last_input: now,
        }
    }

    /// The page on screen, which is volume for a moment after turning the dial elsewhere.
    pub fn view(&self, now: f64) -> Page {
        if self.peek_until > now { Page::Volume } else { self.page }
    }

    pub fn is_opening(&self, now: f64) -> bool {
        self.opening_until > now
    }

    pub fn is_hot(&self) -> bool {
        self.live.readings.iter().any(|r| r.is_temperature && r.percent >= HOT_DEGREES)
    }

    /// The lit part of the ring, as fractions of a full turn.
    pub fn ring(&self, settings: &Settings, now: f64) -> (f32, f32) {
        if self.idle {
            return (0.0, 0.0);
        }
        let full = |fraction: f32| (0.0, fraction.clamp(0.0, 1.0));
        match self.view(now) {
            Page::Volume if self.live.muted => (0.0, 0.0),
            Page::Volume => full(self.volumes.get(self.channel).map_or(0.0, |v| f32::from(v.level) / 100.0)),
            Page::Music => full(match &self.live.media {
                Some(Media { position, duration, .. }) if *duration > 0 => {
                    *position as f32 / *duration as f32
                }
                _ => 0.0,
            }),
            Page::Pc => full(self.live.readings.get(self.stat).map_or(0.0, |r| f32::from(r.percent) / 100.0)),
            Page::Launch => {
                let count = settings.apps.len().max(1) as f32;
                (self.app as f32 / count + 0.012, (self.app + 1) as f32 / count - 0.012)
            }
        }
    }

    pub fn tick(&self, now: f64) -> Self {
        Self { idle: self.idle || now - self.last_input > IDLE_SECONDS, ..self.clone() }
    }

    /// Takes fresh readings, keeping the same moon selected if it moved in the list.
    pub fn with_live(&self, live: Live, settings: &Settings, now: f64) -> Self {
        let cpu = live.readings.first().map_or(0, |r| r.percent);
        let cpu_history = self.cpu_history.iter().skip(1).copied().chain([cpu]).collect();
        let stat = self.stat.min(live.readings.len().saturating_sub(1));
        if now < self.held_until {
            let live = Live { readings: live.readings, ..self.live.clone() };
            return Self { live, stat, cpu_history, ..self.clone() };
        }
        let next = Self { live, stat, cpu_history, ..self.clone() };
        next.with_settings(settings)
    }

    /// Applies new names, hidden moons and launcher programs.
    pub fn with_settings(&self, settings: &Settings) -> Self {
        let volumes = settings.shown(&self.live.volumes);
        let selected = self.volumes.get(self.channel).map(|v| &v.id);
        let channel = volumes.iter().position(|v| Some(&v.id) == selected).unwrap_or(0);
        let app = self.app.min(settings.apps.len().saturating_sub(1));
        Self { volumes, channel, app, ..self.clone() }
    }

    pub fn step(&self, input: Input, settings: &Settings, now: f64) -> Step {
        let awake = Self { idle: false, last_input: now, ..self.clone() };
        match input {
            Input::Wake => (awake, vec![]),
            Input::Rest => (Self { idle: true, peek_until: 0.0, ..awake }, vec![]),
            Input::Back => (awake.open(Page::Volume), vec![]),
            Input::Turn(steps) => awake.turn(steps, settings, now),
            Input::Press if self.idle => (awake, vec![]),
            Input::Press => awake.press(settings, now),
            Input::Button(i) => match settings.look.buttons.get(i) {
                Some(action) => awake.act(*action, now),
                None => (awake, vec![]),
            },
            Input::Tile(page) if !self.idle && page == self.view(now) => awake.press(settings, now),
            Input::Tile(page) => (awake.open(page), vec![]),
            Input::Mute => awake.act(Action::Mute, now),
        }
    }

    fn open(self, page: Page) -> Self {
        Self { page, peek_until: 0.0, ..self }
    }

    fn act(self, action: Action, now: f64) -> Step {
        let page = match action {
            Action::Volume => Page::Volume,
            Action::Launch => Page::Launch,
            Action::Music => Page::Music,
            Action::Pc => Page::Pc,
            Action::Mute => {
                let muted = !self.live.muted;
                let live = Live { muted, ..self.live.clone() };
                let next = Self { live, held_until: now + HOLD_SECONDS, peek_until: 0.0, ..self };
                return (next, vec![Command::SetMute(muted)]);
            }
        };
        (self.open(page), vec![])
    }

    fn peek(&self, now: f64) -> f64 {
        if self.page == Page::Volume { self.peek_until } else { now + PEEK_SECONDS }
    }

    fn turn(self, steps: i32, settings: &Settings, now: f64) -> Step {
        let steps_turned = self.steps_turned + steps;
        if self.view(now) == Page::Launch {
            let count = settings.apps.len() as i32;
            let app = if count == 0 { 0 } else { (self.app as i32 + steps).rem_euclid(count) as usize };
            return (Self { app, steps_turned, ..self }, vec![]);
        }
        let Some(current) = self.volumes.get(self.channel) else {
            return (Self { steps_turned, ..self }, vec![]);
        };
        let id = current.id.clone();
        let level = (i32::from(current.level) + steps * VOLUME_STEP).clamp(0, 100) as u8;
        let set = |all: &[Volume]| -> Vec<Volume> {
            all.iter().map(|v| if v.id == id { Volume { level, ..v.clone() } } else { v.clone() }).collect()
        };
        let unmute = self.live.muted.then_some(Command::SetMute(false));
        let next = Self {
            volumes: set(&self.volumes),
            live: Live { muted: false, volumes: set(&self.live.volumes), ..self.live.clone() },
            peek_until: self.peek(now),
            held_until: now + HOLD_SECONDS,
            steps_turned,
            ..self
        };
        (next, unmute.into_iter().chain([Command::SetVolume { id, level }]).collect())
    }

    fn press(self, settings: &Settings, now: f64) -> Step {
        let after = |current: usize, count: usize| (current + 1) % count.max(1);
        match self.view(now) {
            Page::Volume => {
                let channel = after(self.channel, self.volumes.len());
                (Self { channel, peek_until: self.peek(now), ..self }, vec![])
            }
            Page::Pc => (Self { stat: after(self.stat, self.live.readings.len()), ..self }, vec![]),
            Page::Launch => match settings.apps.get(self.app) {
                Some(app) => (
                    Self { opening_until: now + OPENING_SECONDS, ..self },
                    vec![Command::Launch(app.id.clone())],
                ),
                None => (self, vec![]),
            },
            Page::Music => match &self.live.media {
                Some(media) => {
                    let media = Some(Media { playing: !media.playing, ..media.clone() });
                    let live = Live { media, ..self.live.clone() };
                    (Self { live, held_until: now + HOLD_SECONDS, ..self }, vec![Command::PlayPause])
                }
                None => (self, vec![]),
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::backend::{Backend, Program};
    use crate::demo::Demo;

    fn start() -> (Controls, Settings, Live) {
        let app = |n: &str| Program { id: n.into(), name: n.into() };
        let settings = Settings { apps: vec![app("a"), app("b"), app("c")], ..Settings::default() };
        let live = Demo::new(|| 0.0).live().0;
        (Controls::new(0.0).with_live(live.clone(), &settings, 0.0), settings, live)
    }

    fn run(c: &Controls, s: &Settings, inputs: &[Input], now: f64) -> Step {
        inputs.iter().fold((c.clone(), vec![]), |(c, sent), i| {
            let (next, more) = c.step(*i, s, now);
            (next, sent.into_iter().chain(more).collect())
        })
    }

    #[test]
    fn turning_changes_the_selected_volume_and_unmutes() {
        let (c, s, _) = start();
        let (c, sent) = run(&c, &s, &[Input::Press, Input::Turn(2)], 1.0);
        assert_eq!(sent, [Command::SetVolume { id: "game.exe".into(), level: 78 }]);
        let (c, sent) = run(
            &Controls { live: Live { muted: true, ..c.live.clone() }, ..c },
            &s,
            &[Input::Turn(-50)],
            1.0,
        );
        assert_eq!(sent, [Command::SetMute(false), Command::SetVolume { id: "game.exe".into(), level: 0 }]);
        assert!(!c.live.muted);
    }

    #[test]
    fn old_readings_do_not_flicker_back() {
        let (c, s, live) = start();
        let (c, _) = c.step(Input::Turn(1), &s, 10.0);
        assert_eq!(c.with_live(live.clone(), &s, 10.5).volumes[0].level, 68);
        assert_eq!(c.with_live(live, &s, 12.0).volumes[0].level, 64);
    }

    #[test]
    fn turning_on_another_page_shows_volume_briefly() {
        let (c, s, _) = start();
        let (c, _) = run(&c, &s, &[Input::Tile(Page::Music), Input::Turn(1)], 5.0);
        assert_eq!((c.view(5.1), c.view(7.0)), (Page::Volume, Page::Music));
    }

    #[test]
    fn the_launcher_wraps_and_opens() {
        let (c, s, _) = start();
        let (c, sent) = run(&c, &s, &[Input::Button(1), Input::Turn(-1), Input::Press], 1.0);
        assert_eq!(sent, [Command::Launch("c".into())]);
        assert!(c.is_opening(2.0) && !c.is_opening(3.0));
        let (_, sent) = run(&c, &Settings::default(), &[Input::Turn(1), Input::Press], 1.0);
        assert!(sent.is_empty());
    }

    #[test]
    fn the_same_tile_twice_presses() {
        let (c, s, _) = start();
        let (c, sent) = run(&c, &s, &[Input::Tile(Page::Music), Input::Tile(Page::Music)], 1.0);
        assert_eq!(sent, [Command::PlayPause]);
        assert!(!c.live.media.unwrap().playing);
    }

    #[test]
    fn the_first_press_only_wakes_the_clock() {
        let (c, s, _) = start();
        let c = c.tick(61.0);
        assert!(c.idle);
        let (c, _) = c.step(Input::Press, &s, 62.0);
        assert_eq!((c.idle, c.channel), (false, 0));
        assert!(!c.tick(63.0).idle);
    }

    #[test]
    fn the_selected_moon_stays_selected_when_the_list_changes() {
        let (c, s, live) = start();
        let (c, _) = run(&c, &s, &[Input::Press, Input::Press], 1.0);
        let fewer = Live {
            volumes: live.volumes.iter().filter(|v| v.id != "game.exe").cloned().collect(),
            ..live.clone()
        };
        let c = c.with_live(fewer, &s, 5.0);
        assert_eq!(c.volumes[c.channel].id, "spotify.exe");
        let gone = c.with_live(Live::default(), &s, 6.0);
        assert_eq!(gone.step(Input::Turn(1), &s, 6.0).1, []);
        assert_eq!(gone.step(Input::Press, &s, 6.0).0.channel, 0);
    }
}
