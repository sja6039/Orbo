//! The window: device preview on the left, editor on the right.

use std::path::PathBuf;

use chrono::{Local, Timelike as _};
use eframe::egui::{
    self, CentralPanel, Color32, CornerRadius, Frame, Key, Margin, Panel, RichText, ScrollArea, Stroke,
    Theme, Ui, Visuals, vec2,
};
use eframe::glow;
use orbo_core::controls::{Controls, Input};
use orbo_core::look::Look;
use orbo_core::settings::{self, Settings};
use orbo_screen::{Screen, WallClock};

use crate::device::{self, Layout};
use crate::editor::{Edit, Editor};
use crate::link::Link;

const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
const DESK: Color32 = Color32::from_rgb(0xdf, 0xde, 0xdb);
const ALERT: Color32 = Color32::from_rgb(0xa1, 0x2d, 0x05);
const EDITOR_WIDTH: f32 = 372.0;
const UNDO_STEPS: usize = 60;
const MESSAGE_SECONDS: f64 = 6.0;

pub struct App {
    screen: Screen,
    controls: Controls,
    settings: Settings,
    /// What's on disk, and the look that undo goes back to.
    saved: Settings,
    history: Vec<Look>,
    editor: Editor,
    link: Link,
    path: Option<PathBuf>,
    file_problem: Option<String>,
    message: Option<(String, f64)>,
}

fn wall_clock() -> WallClock {
    let now = Local::now();
    WallClock {
        hour: now.hour(),
        minute: now.minute(),
        short_date: now.format("%a, %b %-d").to_string(),
        long_date: now.format("%a, %B %-d").to_string(),
    }
}

fn style(ctx: &egui::Context) {
    ctx.set_theme(Theme::Light);
    let mut visuals = Visuals::light();
    let round = CornerRadius::same(8);
    let line = Stroke::new(1.0, Color32::from_rgb(0xc9, 0xc9, 0xc6));
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    visuals.panel_fill = Color32::WHITE;
    visuals.selection.bg_fill = INK;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.slider_trailing_fill = true;
    for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active] {
        widget.corner_radius = round;
        widget.expansion = 0.0;
        widget.fg_stroke = Stroke::new(1.0, INK);
    }
    visuals.widgets.inactive.weak_bg_fill = Color32::WHITE;
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(0xe4, 0xe4, 0xe1);
    visuals.widgets.inactive.bg_stroke = line;
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xf4, 0xf4, 0xf2);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, INK);
    ctx.set_visuals_of(Theme::Light, visuals);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        for font in s.text_styles.values_mut() {
            font.size = font.size.max(14.0);
        }
    });
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, link: Link, path: Option<PathBuf>) -> Result<Self, String> {
        style(&cc.egui_ctx);
        let gl = cc.gl.as_ref().ok_or("Orbo needs OpenGL 3.3. Update your graphics driver.")?;
        let (settings, file_problem) = path.as_deref().map_or_else(Default::default, settings::load);
        Ok(Self {
            screen: Screen::new(gl)?,
            controls: Controls::new(cc.egui_ctx.input(|i| i.time)).with_settings(&settings),
            editor: Editor::new(&settings),
            saved: settings.clone(),
            settings,
            history: vec![],
            link,
            path,
            file_problem,
            message: None,
        })
    }

    fn act(&mut self, input: Input, now: f64) {
        let (controls, commands) = self.controls.step(input, &self.settings, now);
        self.controls = controls;
        for command in commands {
            self.link.send(command, &self.settings.apps);
        }
    }

    fn take_news(&mut self, now: f64) {
        let (live, failed) = {
            let mut news = self.link.news();
            (news.live.take(), news.failed.take())
        };
        if let Some(live) = live {
            self.controls = self.controls.with_live(live, &self.settings, now);
        }
        if let Some(message) = failed {
            self.message = Some((message, now + MESSAGE_SECONDS));
        }
    }

    /// Saves once a slider or text box is let go, which is also one undo step.
    fn save(&mut self, still_editing: bool) {
        if still_editing || self.settings == self.saved {
            return;
        }
        if self.settings.look != self.saved.look {
            let skip = (self.history.len() + 1).saturating_sub(UNDO_STEPS);
            self.history = self.history.iter().skip(skip).cloned().chain([self.saved.look.clone()]).collect();
        }
        self.keep_on_disk();
    }

    fn keep_on_disk(&mut self) {
        self.file_problem = self.path.as_deref().and_then(|path| {
            let problem = settings::save(path, &self.settings).err()?;
            Some(format!("Your changes are not saved. Orbo could not write {}: {problem}", path.display()))
        });
        self.saved = self.settings.clone();
    }

    fn undo(&mut self) {
        if let Some(look) = self.history.pop() {
            self.settings.look = look;
            self.keep_on_disk();
            self.editor.refresh(&self.settings);
        }
    }

    fn keys(&mut self, ui: &Ui, now: f64) {
        if ui.memory(|m| m.focused().is_some()) {
            return;
        }
        let pressed = ui.input(|i| {
            let plain = i.modifiers.is_none();
            let keys = [
                (Key::ArrowRight, Input::Turn(1)),
                (Key::ArrowLeft, Input::Turn(-1)),
                (Key::Enter, Input::Press),
                (Key::Escape, Input::Back),
                (Key::Num1, Input::Button(0)),
                (Key::Num2, Input::Button(1)),
                (Key::Num3, Input::Button(2)),
                (Key::Num4, Input::Button(3)),
            ];
            keys.into_iter()
                .filter(|(key, _)| plain && i.key_pressed(*key))
                .map(|(_, input)| input)
                .collect::<Vec<_>>()
        });
        for input in pressed {
            self.act(input, now);
        }
    }

    fn notice(&self, now: f64) -> Option<String> {
        let message = self.message.as_ref().filter(|(_, until)| *until > now).map(|(m, _)| m.clone());
        message.or_else(|| self.file_problem.clone()).or_else(|| self.link.news().problem.clone())
    }

    fn preview(&mut self, ui: &mut Ui, now: f64, still_editing: bool) {
        ui.label(RichText::new("Orbo").size(40.0));
        let notice = self.notice(now);
        let about = if self.path.is_none() {
            "Demo: these are sample readings. Nothing on this PC changes and nothing is saved."
        } else {
            "A preview of your Car Thing. Everything here already controls this PC."
        };
        match notice {
            Some(text) => ui.label(RichText::new(text).color(ALERT)),
            None => ui.label(about),
        };
        ui.add_space(8.0);
        let help = 64.0;
        let width = ui.available_width();
        let height = device::aspect_height(width).min(ui.available_height() - help).max(120.0);
        let (room, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        let layout = Layout::fit(room);
        device::draw_body(ui, &layout);
        let look = &self.settings.look;
        let pressed =
            device::controls(ui, &layout, look.buttons, self.controls.steps_turned, look.planet.rings);
        let touched =
            self.screen.show(ui, layout.screen, &self.controls, &self.settings, &wall_clock(), still_editing);
        for input in pressed.into_iter().chain(touched) {
            self.act(input, now);
        }
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("Arrow keys turn, Enter presses, Esc goes back, 1 to 4 are the top buttons. Drag the planet to spin it.");
            if ui.button("Show clock").clicked() {
                self.act(Input::Rest, now);
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = ui.input(|i| i.time);
        let still_editing = ui.input(|i| i.pointer.any_down()) || ui.ctx().text_edit_focused();
        self.take_news(now);
        self.controls = self.controls.tick(now);
        self.keys(ui, now);

        let side = Frame::new().fill(Color32::WHITE).inner_margin(Margin::symmetric(20, 16));
        Panel::right("editor").exact_size(EDITOR_WIDTH).resizable(false).frame(side).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                let programs = self.link.news().programs.clone();
                let sounds = &self.controls.live.volumes;
                match self.editor.show(
                    ui,
                    &mut self.settings,
                    sounds,
                    programs.as_ref(),
                    !self.history.is_empty(),
                ) {
                    Some(Edit::Undo) => self.undo(),
                    Some(Edit::Changed) => self.controls = self.controls.with_settings(&self.settings),
                    None => {}
                }
            });
        });
        self.save(still_editing);

        let desk = Frame::new().fill(DESK).inner_margin(Margin::symmetric(28, 20));
        CentralPanel::default().frame(desk).show(ui, |ui| self.preview(ui, now, still_editing));
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        if self.settings != self.saved {
            self.keep_on_disk();
        }
        if let Some(gl) = gl {
            self.screen.destroy(gl);
        }
    }
}
