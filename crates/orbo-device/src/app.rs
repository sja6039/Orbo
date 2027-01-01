//! The Car Thing's only window. The PC owns the settings; this shows them and sends commands.

use eframe::egui::{CentralPanel, Event, Frame, Key, MouseWheelUnit, Ui};
use eframe::glow;
use orbo_core::controls::{Controls, Input};
use orbo_core::settings::Settings;
use orbo_core::wire::WallClock;
use orbo_screen::{SIZE, Screen};

use crate::pc::Pc;

/// How far a trackpad scrolls for one click of the dial, when trying this on a computer.
const POINTS_PER_CLICK: f32 = 40.0;

/// The Linux for the Car Thing reports its buttons as these keys.
const BUTTONS: [(Key, Input); 7] = [
    (Key::Num1, Input::Button(0)),
    (Key::Num2, Input::Button(1)),
    (Key::Num3, Input::Button(2)),
    (Key::Num4, Input::Button(3)),
    (Key::M, Input::Mute),
    (Key::Escape, Input::Back),
    (Key::Enter, Input::Press),
];

pub struct App {
    screen: Screen,
    controls: Controls,
    settings: Settings,
    clock: Option<WallClock>,
    pc: Pc,
    /// The part of a dial click that hasn't added up to a whole one.
    partial_click: f32,
    frames: Option<Frames>,
}

struct Frames {
    count: u32,
    since: f64,
}

/// Whole clicks to act on, and what's left over.
fn clicks(events: &[Event], partial: f32) -> (i32, f32) {
    let turned: f32 = events
        .iter()
        .filter_map(|event| match event {
            Event::MouseWheel { unit, delta, .. } => {
                let amount = delta.x + delta.y;
                Some(if *unit == MouseWheelUnit::Point { amount / POINTS_PER_CLICK } else { amount })
            }
            _ => None,
        })
        .sum();
    let total = partial + turned;
    (total.trunc() as i32, total.fract())
}

fn buttons(events: &[Event]) -> Vec<Input> {
    let pressed = |event: &Event| match event {
        Event::Key { key, pressed: true, repeat: false, .. } => {
            BUTTONS.iter().find(|(button, _)| button == key).map(|(_, input)| *input)
        }
        _ => None,
    };
    events.iter().filter_map(pressed).collect()
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, pc: Pc, show_fps: bool) -> Result<Self, String> {
        let gl = cc.gl.as_ref().ok_or("This device has no OpenGL.")?;
        let settings = Settings::default();
        Ok(Self {
            screen: Screen::new(gl)?,
            controls: Controls::new(0.0).with_settings(&settings),
            settings,
            clock: None,
            pc,
            partial_click: 0.0,
            frames: show_fps.then_some(Frames { count: 0, since: 0.0 }),
        })
    }

    fn act(&mut self, input: Input, now: f64) {
        let (controls, commands) = self.controls.step(input, &self.settings, now);
        self.controls = controls;
        self.pc.send(&commands);
    }

    fn take_news(&mut self, now: f64) {
        if let Some(update) = self.pc.news() {
            self.settings = update.settings;
            self.clock = Some(update.clock);
            self.controls = self.controls.with_live(update.live, &self.settings, now);
        }
        if !self.pc.is_connected() {
            self.clock = None;
        }
    }

    fn count_frame(&mut self, now: f64) {
        let Some(frames) = &mut self.frames else { return };
        frames.count += 1;
        let seconds = now - frames.since;
        if seconds >= 5.0 {
            println!("{:.1} frames a second", f64::from(frames.count) / seconds);
            *frames = Frames { count: 0, since: now };
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = ui.input(|i| i.time);
        self.count_frame(now);
        self.take_news(now);
        self.controls = self.controls.tick(now);

        let (turned, pressed) = ui.input(|i| (clicks(&i.events, self.partial_click), buttons(&i.events)));
        self.partial_click = turned.1;
        let turn = (turned.0 != 0).then_some(Input::Turn(turned.0));
        let touched = CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let room = ui.max_rect();
            let scale = (room.width() / SIZE.x).min(room.height() / SIZE.y);
            let rect = eframe::egui::Rect::from_center_size(room.center(), SIZE * scale);
            self.screen.show(ui, rect, &self.controls, &self.settings, self.clock.as_ref(), false)
        });
        for input in turn.into_iter().chain(pressed).chain(touched.inner) {
            self.act(input, now);
        }
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        if let Some(gl) = gl {
            self.screen.destroy(gl);
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Modifiers, MouseWheelSource, TouchPhase, Vec2, vec2};

    use super::*;

    fn wheel(unit: MouseWheelUnit, delta: Vec2) -> Event {
        let (phase, source) = (TouchPhase::Move, MouseWheelSource::Wheel);
        Event::MouseWheel { unit, delta, phase, source, modifiers: Modifiers::NONE }
    }

    #[test]
    fn dial_clicks_add_up() {
        let click = wheel(MouseWheelUnit::Line, vec2(1.0, 0.0));
        assert_eq!(clicks(&[click.clone(), click], 0.0), (2, 0.0));
        let half = [wheel(MouseWheelUnit::Line, vec2(-0.5, 0.0))];
        assert_eq!(clicks(&half, 0.0), (0, -0.5));
        assert_eq!(clicks(&half, -0.5), (-1, 0.0));
    }

    #[test]
    fn holding_a_button_counts_once() {
        let key = |pressed, repeat| Event::Key {
            key: Key::M,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(buttons(&[key(true, false), key(true, true), key(false, false)]), [Input::Mute]);
    }
}
