//! The 800 x 480 Car Thing screen: the planet, with text and tiles over it.

mod hud;
mod planet;
mod text;

use std::f32::consts::TAU;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use eframe::egui::PaintCallback;
use eframe::egui::{Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};
use eframe::egui_glow::{self, glow};
use glam::Vec3;
use orbo_core::controls::{Controls, Input};
use orbo_core::look::{Kind, Planet, Rgb};
use orbo_core::settings::Settings;
use orbo_core::surface::{Maps, maps};

use planet::{Moon, PlanetPainter, Scene};
pub use text::fonts;

pub const SIZE: Vec2 = vec2(800.0, 480.0);
const PREVIEW_WIDTH: usize = 256;
const FULL_WIDTH: usize = 1024;

/// The time on the wall, passed in so this crate never reads a clock.
#[derive(Clone, Debug, PartialEq)]
pub struct WallClock {
    pub hour: u32,
    pub minute: u32,
    pub short_date: String,
    pub long_date: String,
}

/// Values that glide toward their targets.
#[derive(Clone, Copy, Debug)]
struct Motion {
    ring: (f32, f32),
    scale: f32,
    lift: f32,
    spin: f32,
    orbit: f32,
}

pub struct Screen {
    painter: Arc<PlanetPainter>,
    waiting: Arc<Mutex<Option<Maps>>>,
    painted: Option<(Planet, usize)>,
    job: Option<Receiver<Maps>>,
    motion: Motion,
}

fn color(c: Rgb) -> Vec3 {
    Vec3::from_array(c.map(|v| f32::from(v) / 255.0))
}

fn surface_only(p: &Planet) -> Planet {
    Planet { ring: 0, tilt: 0, bump: 0, ..p.clone() }
}

impl Screen {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        Ok(Self {
            painter: Arc::new(PlanetPainter::new(gl)?),
            waiting: Arc::default(),
            painted: None,
            job: None,
            motion: Motion { ring: (0.0, 0.0), scale: 0.9, lift: 0.0, spin: 0.0, orbit: 0.0 },
        })
    }

    pub fn destroy(&self, gl: &glow::Context) {
        self.painter.destroy(gl);
    }

    /// Paints a rough surface at once and a detailed one in the background.
    fn refresh_surface(&mut self, planet: &Planet, still_editing: bool, ui: &Ui) {
        if let Some(done) = self.job.as_ref().and_then(|job| job.try_recv().ok()) {
            self.store(done);
            self.job = None;
        }
        let planet = surface_only(planet);
        let changed = self.painted.as_ref().is_none_or(|(p, _)| *p != planet);
        if changed {
            self.job = None;
            self.store(maps(&planet, PREVIEW_WIDTH));
            self.painted = Some((planet.clone(), PREVIEW_WIDTH));
        }
        let rough = self.painted.as_ref().is_some_and(|(_, width)| *width == PREVIEW_WIDTH);
        if rough && !still_editing {
            let (send, receive) = channel();
            let ctx = ui.ctx().clone();
            self.job = Some(receive);
            self.painted = Some((planet.clone(), FULL_WIDTH));
            std::thread::spawn(move || {
                if send.send(maps(&planet, FULL_WIDTH)).is_ok() {
                    ctx.request_repaint();
                }
            });
        }
    }

    fn store(&self, maps: Maps) {
        *self.waiting.lock().unwrap_or_else(|e| e.into_inner()) = Some(maps);
    }

    fn scene(&self, controls: &Controls, settings: &Settings, now: f64, clock: &WallClock) -> Scene {
        let planet = &settings.look.planet;
        let ring_width = 0.12 + planet.ring as f32 * 0.006;
        let on_volume = !controls.idle && controls.view(now) == orbo_core::controls::Page::Volume;
        let count = controls.volumes.len().max(1) as f32;
        let moons = controls.volumes.iter().enumerate().map(|(i, v)| {
            let selected = on_volume && i == controls.channel;
            Moon {
                turn: self.motion.orbit + i as f32 * TAU / count,
                radius: 0.045 + f32::from(v.level) * 0.0008 + if selected { 0.03 } else { 0.0 },
                selected,
            }
        });
        let sun = if controls.idle {
            let hour = clock.hour as f32 + clock.minute as f32 / 60.0;
            let angle = (hour - 12.0) / 24.0 * TAU;
            Vec3::new(-angle.sin() * 5.0, 1.6, angle.cos() * 5.0)
        } else {
            Vec3::new(-4.4, 2.3, 2.1)
        };
        let hot = on_page_pc(controls, now) && controls.is_hot();
        Scene {
            position: Vec3::new(1.27, self.motion.lift, 0.0),
            scale: self.motion.scale,
            tilt: planet.tilt as f32,
            spin: self.motion.spin,
            sun,
            sun_color: if hot { Vec3::new(1.0, 0.254, 0.102) } else { Vec3::new(1.0, 0.880, 0.723) },
            bump: if planet.kind == Kind::Gas { 0.0 } else { 0.4 + planet.bump as f32 * 0.03 },
            ring_width,
            ring_lit: self.motion.ring,
            ring_color: color(planet.rings),
            air_color: color(planet.air),
            lava_color: color(planet.hot),
            moons: moons.collect(),
        }
    }

    fn glide(&self, controls: &Controls, settings: &Settings, now: f64, seconds: f32) -> Motion {
        let dashboard = settings.look.dashboard && !controls.idle;
        let quick = 1.0 - 0.001_f32.powf(seconds);
        let slow = quick * 0.6;
        let toward = |from: f32, to: f32, by: f32| from + (to - from) * by;
        let ring = controls.ring(settings, now);
        let grow = if controls.is_opening(now) { 1.5 } else { 1.0 };
        Motion {
            ring: (toward(self.motion.ring.0, ring.0, quick), toward(self.motion.ring.1, ring.1, quick)),
            scale: toward(self.motion.scale, if dashboard { 0.79 } else { 0.9 } * grow, slow),
            lift: toward(self.motion.lift, if dashboard { 0.4 } else { 0.0 }, slow),
            spin: (self.motion.spin + seconds * 0.15) % (TAU * 10.0),
            orbit: (self.motion.orbit + seconds * 0.22) % TAU,
        }
    }

    /// Draws the screen inside `rect` and returns what was touched.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        controls: &Controls,
        settings: &Settings,
        clock: &WallClock,
        still_editing: bool,
    ) -> Option<Input> {
        let now = ui.input(|i| i.time);
        let seconds = ui.input(|i| i.stable_dt).min(0.05);
        let touch = ui.interact(rect, ui.scope_id().with("device screen"), Sense::click_and_drag());
        let scale = rect.width() / SIZE.x;

        self.refresh_surface(&settings.look.planet, still_editing, ui);
        self.motion = self.glide(controls, settings, now, seconds);
        if touch.dragged() {
            self.motion.spin += touch.drag_delta().x / scale * 0.01;
        }
        let scene = self.scene(controls, settings, now, clock);

        let (painter, waiting, drawn) = (self.painter.clone(), self.waiting.clone(), scene.clone());
        ui.painter().add(PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, egui_painter| {
                let gl = egui_painter.gl();
                if let Some(maps) = waiting.lock().unwrap_or_else(|e| e.into_inner()).take() {
                    painter.upload(gl, &maps);
                }
                painter.paint(gl, &drawn, info.viewport_in_pixels().height_px as f32);
            })),
        });

        let canvas = text::Canvas {
            painter: ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())),
            origin: rect.min,
            scale,
            lettering: settings.look.lettering,
        };
        hud::draw(&canvas, controls, settings, clock, &scene, now);
        ui.ctx().request_repaint();

        let place = |p: Pos2| pos2((p.x - rect.min.x) / scale, (p.y - rect.min.y) / scale);
        if touch.clicked() {
            let tile = touch.interact_pointer_pos().and_then(|p| hud::tile_at(place(p)));
            let dashboard = settings.look.dashboard && !controls.idle;
            return Some(tile.filter(|_| dashboard).map_or(Input::Wake, Input::Tile));
        }
        touch.drag_started().then_some(Input::Wake)
    }
}

fn on_page_pc(controls: &Controls, now: f64) -> bool {
    !controls.idle && controls.view(now) == orbo_core::controls::Page::Pc
}
