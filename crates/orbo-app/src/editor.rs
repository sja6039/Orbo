//! The panel that changes the planet, screen, moons and launcher.

use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::{ComboBox, Grid, RichText, Slider, TextEdit, Ui};
use orbo_core::backend::{MASTER, Program, Result, Volume};
use orbo_core::look::{Action, Kind, Lettering, Look, PRESETS, Planet, Rgb, SLIDERS, SWATCHES};
use orbo_core::settings::{MAX_SHOWN, Settings};

const MATCHES_SHOWN: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Changed,
    Undo,
}

pub struct Editor {
    find: String,
    code: String,
    code_note: &'static str,
    random: u64,
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(18.0);
    ui.label(RichText::new(text).size(20.0));
    ui.add_space(2.0);
}

fn choose<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    all: &[T],
    label: fn(T) -> &'static str,
) {
    ComboBox::from_id_salt(id).width(180.0).selected_text(label(*value)).show_ui(ui, |ui| {
        for option in all {
            ui.selectable_value(value, *option, label(*option));
        }
    });
}

/// A small repeatable generator, enough for picking planets.
fn next_random(state: u64) -> u64 {
    let mut x = state.max(1);
    x ^= x << 13;
    x ^= x >> 7;
    x ^ (x << 17)
}

fn from_hsl(hue: i32, saturation: f32, lightness: f32) -> Rgb {
    let hue = hue.rem_euclid(360) as f32 / 30.0;
    let strength = saturation * lightness.min(1.0 - lightness);
    [0.0, 8.0, 4.0].map(|n: f32| {
        let k = (n + hue) % 12.0;
        let v = lightness - strength * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (v * 255.0).round() as u8
    })
}

fn surprise(seed: u64) -> (Planet, u64) {
    let mut state = seed;
    let mut pick = |low: i32, high: i32| {
        state = next_random(state);
        low + (state >> 33) as i32 % (high - low + 1).max(1)
    };
    let (gas, lava) = (pick(0, 9) < 4, pick(0, 99) < 35);
    let lava = lava && !gas;
    let hue = pick(0, 359);
    let near = hue + pick(25, 70);
    let far = hue + pick(140, 220);
    let mut unless = |off: bool, low, high| {
        let value = pick(low, high);
        if off { 0 } else { value }
    };
    let planet = Planet {
        kind: if gas { Kind::Gas } else { Kind::Rock },
        seed: unless(false, 1, 999),
        water: unless(lava, 0, 90),
        ice: unless(lava, 0, 75),
        glow: unless(!lava, 40, 85),
        bump: unless(false, 35, 100),
        city: unless(lava, 0, 90),
        stripes: unless(false, 12, 80),
        swirl: unless(false, 15, 90),
        clouds: unless(gas, 0, 75),
        ring: unless(false, 35, 100),
        tilt: unless(false, 25, 75),
        low: from_hsl(hue, 0.5, 0.27),
        mid: from_hsl(near, 0.4, 0.47),
        high: from_hsl(near, 0.4, 0.86),
        hot: from_hsl(far, 0.9, 0.58),
        air: from_hsl(hue, 0.9, 0.75),
        rings: from_hsl(far, 0.85, 0.68),
    };
    (planet, state)
}

/// Programs whose name contains the text and that aren't in the launcher yet.
fn matching<'a>(find: &str, programs: &'a [Program], chosen: &[Program]) -> Vec<&'a Program> {
    let find = find.trim().to_lowercase();
    programs
        .iter()
        .filter(|p| p.name.to_lowercase().contains(&find) && !chosen.iter().any(|c| c.id == p.id))
        .take(MATCHES_SHOWN)
        .collect()
}

impl Editor {
    pub fn new(settings: &Settings) -> Self {
        let random = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        Self { find: String::new(), code: settings.look.planet.share_code(), code_note: "", random }
    }

    pub fn refresh(&mut self, settings: &Settings) {
        self.code = settings.look.planet.share_code();
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        settings: &mut Settings,
        sounds: &[Volume],
        programs: Option<&Result<Vec<Program>>>,
        can_undo: bool,
    ) -> Option<Edit> {
        let before = settings.clone();
        ui.label(RichText::new("Design your planet").size(26.0));
        let undo = self.starting_points(ui, settings, can_undo);
        surface(ui, &mut settings.look.planet);
        colors(ui, &mut settings.look.planet);
        screen(ui, &mut settings.look);
        moons(ui, settings, sounds);
        self.launcher(ui, settings, programs);
        self.share(ui, &mut settings.look.planet);
        ui.add_space(24.0);

        if undo {
            return Some(Edit::Undo);
        }
        if settings.look.planet != before.look.planet {
            self.refresh(settings);
        }
        (*settings != before).then_some(Edit::Changed)
    }

    fn starting_points(&mut self, ui: &mut Ui, settings: &mut Settings, can_undo: bool) -> bool {
        ui.horizontal_wrapped(|ui| {
            for (name, planet) in &PRESETS {
                if ui.button(*name).clicked() {
                    settings.look.planet = planet.clone();
                }
            }
            if ui.button("Surprise me").clicked() {
                (settings.look.planet, self.random) = surprise(self.random);
            }
        });
        ui.horizontal(|ui| {
            let undo = ui.add_enabled(can_undo, eframe::egui::Button::new("Undo")).clicked();
            if ui.button("Start over").clicked() {
                settings.look = Look::default();
            }
            undo
        })
        .inner
    }

    fn launcher(&mut self, ui: &mut Ui, settings: &mut Settings, programs: Option<&Result<Vec<Program>>>) {
        heading(ui, "Launcher");
        let mut remove = None;
        let mut raise = None;
        for (i, app) in settings.apps.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut app.name).char_limit(40).desired_width(190.0));
                if ui.add_enabled(i > 0, eframe::egui::Button::new("Up")).clicked() {
                    raise = Some(i);
                }
                if ui.button("Remove").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = raise {
            settings.apps.swap(i - 1, i);
        }
        if let Some(i) = remove {
            settings.apps.remove(i);
        }
        if settings.apps.len() >= MAX_SHOWN {
            ui.label("Six is the most that fits on the screen.");
            return;
        }
        match programs {
            None => _ = ui.label("Reading your Start menu."),
            Some(Err(message)) => _ = ui.label(message),
            Some(Ok(programs)) => {
                ui.add(
                    TextEdit::singleline(&mut self.find)
                        .hint_text("Find a program to add")
                        .desired_width(f32::INFINITY),
                );
                if self.find.trim().is_empty() {
                    return;
                }
                let found = matching(&self.find, programs, &settings.apps);
                if found.is_empty() {
                    ui.label("No other program in your Start menu has that name.");
                }
                for program in found {
                    if ui.button(format!("Add {}", program.name)).clicked() {
                        settings.apps.push(program.clone());
                        self.find.clear();
                    }
                }
            }
        }
    }

    fn share(&mut self, ui: &mut Ui, planet: &mut Planet) {
        heading(ui, "Share");
        ui.label("This text is your planet. Copy it, or paste someone else's and load it. It never includes your programs or buttons.");
        ui.add(
            TextEdit::multiline(&mut self.code).code_editor().desired_rows(6).desired_width(f32::INFINITY),
        );
        ui.horizontal(|ui| {
            if ui.button("Copy").clicked() {
                ui.ctx().copy_text(planet.share_code());
                self.code_note = "Copied.";
            }
            if ui.button("Load").clicked() {
                self.code_note = match Planet::from_share_code(&self.code) {
                    Some(loaded) => {
                        *planet = loaded;
                        "Loaded."
                    }
                    None => "That text is not an Orbo planet.",
                };
            }
            ui.label(self.code_note);
        });
    }
}

fn surface(ui: &mut Ui, planet: &mut Planet) {
    heading(ui, "Surface");
    Grid::new("surface").num_columns(2).min_col_width(96.0).show(ui, |ui| {
        ui.label("Kind");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut planet.kind, Kind::Rock, "Rocky");
            ui.selectable_value(&mut planet.kind, Kind::Gas, "Gas giant");
        });
        ui.end_row();
        let kind = planet.kind;
        for slider in SLIDERS.iter().filter(|s| s.only.is_none_or(|only| only == kind)) {
            let label = ui.label(slider.label);
            ui.spacing_mut().slider_width = 160.0;
            ui.add(Slider::new((slider.set)(planet), slider.min..=slider.max)).labelled_by(label.id);
            ui.end_row();
        }
    });
}

fn colors(ui: &mut Ui, planet: &mut Planet) {
    heading(ui, "Colors");
    let gas = planet.kind == Kind::Gas;
    Grid::new("colors").num_columns(4).min_col_width(72.0).show(ui, |ui| {
        for (i, swatch) in SWATCHES.iter().enumerate() {
            let label = ui.label(if gas { swatch.gas_label } else { swatch.rock_label });
            ui.color_edit_button_srgb((swatch.set)(planet)).labelled_by(label.id);
            if i % 2 == 1 {
                ui.end_row();
            }
        }
    });
}

fn screen(ui: &mut Ui, look: &mut Look) {
    heading(ui, "Screen and buttons");
    Grid::new("screen").num_columns(2).min_col_width(96.0).show(ui, |ui| {
        for (i, action) in look.buttons.iter_mut().enumerate() {
            ui.label(format!("Button {}", i + 1));
            choose(ui, &format!("button {i}"), action, &Action::ALL, Action::label);
            ui.end_row();
        }
        ui.label("Layout");
        choose(
            ui,
            "layout",
            &mut look.dashboard,
            &[true, false],
            |on| if on { "Dashboard" } else { "Simple" },
        );
        ui.end_row();
        ui.label("Lettering");
        choose(ui, "lettering", &mut look.lettering, &Lettering::ALL, Lettering::label);
        ui.end_row();
        ui.label("Clock");
        choose(ui, "clock", &mut look.clock_24h, &[false, true], |on| if on { "24 hour" } else { "12 hour" });
        ui.end_row();
    });
}

fn moons(ui: &mut Ui, settings: &mut Settings, sounds: &[Volume]) {
    heading(ui, "Volume moons");
    ui.label("Programs show up here once they play sound.");
    let shown = sounds.iter().filter(|v| v.id == MASTER || !settings.hidden.contains(&v.id));
    let mut hide = None;
    for volume in shown {
        ui.horizontal(|ui| {
            let mut name = settings.names.get(&volume.id).cloned().unwrap_or_default();
            let edit =
                TextEdit::singleline(&mut name).hint_text(&volume.name).char_limit(20).desired_width(190.0);
            if ui.add(edit).changed() {
                if name.trim().is_empty() {
                    settings.names.remove(&volume.id);
                } else {
                    settings.names.insert(volume.id.clone(), name);
                }
            }
            if volume.id != MASTER && ui.button("Hide").clicked() {
                hide = Some(volume.id.clone());
            }
        });
    }
    settings.hidden.extend(hide);
    if !settings.hidden.is_empty() && ui.button("Show hidden").clicked() {
        settings.hidden.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surprises_are_valid_and_different() {
        let (first, state) = surprise(42);
        let (second, _) = surprise(state);
        assert_ne!(first, second);
        for planet in [first, second] {
            assert_eq!(Planet::from_share_code(&planet.share_code()), Some(planet));
        }
    }

    #[test]
    fn finding_programs_skips_ones_already_added() {
        let program = |name: &str| Program { id: name.to_owned(), name: name.to_owned() };
        let all = ["Steam", "Steam Link", "Notepad"].map(program);
        let names = |find, chosen: &[Program]| -> Vec<String> {
            matching(find, &all, chosen).into_iter().map(|p| p.name.clone()).collect()
        };
        assert_eq!(names(" steam", &[]), ["Steam", "Steam Link"]);
        assert_eq!(names("steam", &all[..1]), ["Steam Link"]);
    }

    #[test]
    fn hues_become_colors() {
        assert_eq!(
            [from_hsl(0, 1.0, 0.5), from_hsl(120, 1.0, 0.5), from_hsl(600, 1.0, 0.5)],
            [[255, 0, 0], [0, 255, 0], [0, 0, 255]]
        );
    }
}
