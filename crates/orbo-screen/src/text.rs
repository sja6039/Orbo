//! The screen's own lettering, bundled so it never needs the internet.

use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Galley, Painter, Pos2, Rect, Vec2, pos2,
    vec2,
};
use orbo_core::look::Lettering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Light,
    Medium,
}

const FONTS: [(Lettering, Weight, &[u8]); 6] = [
    (Lettering::InterTight, Weight::Light, include_bytes!("../fonts/inter-tight-300.ttf")),
    (Lettering::InterTight, Weight::Medium, include_bytes!("../fonts/inter-tight-500.ttf")),
    (Lettering::Jost, Weight::Light, include_bytes!("../fonts/jost-300.ttf")),
    (Lettering::Jost, Weight::Medium, include_bytes!("../fonts/jost-500.ttf")),
    (Lettering::PlexMono, Weight::Light, include_bytes!("../fonts/ibm-plex-mono-300.ttf")),
    (Lettering::PlexMono, Weight::Medium, include_bytes!("../fonts/ibm-plex-mono-500.ttf")),
];

pub fn family(lettering: Lettering, weight: Weight) -> FontFamily {
    FontFamily::Name(format!("{} {weight:?}", lettering.label()).into())
}

/// `extra` fonts fill in letters the bundled ones lack, like Japanese song titles.
pub fn fonts(extra: Vec<Vec<u8>>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (i, bytes) in extra.into_iter().enumerate() {
        let name = format!("system {i}");
        fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
        fallback.push(name);
    }
    for (lettering, weight, bytes) in FONTS {
        let name = format!("{} {weight:?}", lettering.label());
        fonts.font_data.insert(name.clone(), Arc::new(FontData::from_static(bytes)));
        let chain = std::iter::once(name).chain(fallback.iter().cloned()).collect();
        fonts.families.insert(family(lettering, weight), chain);
    }
    let main = [format!("{} {:?}", Lettering::InterTight.label(), Weight::Medium)];
    fonts.families.insert(FontFamily::Proportional, main.into_iter().chain(fallback).collect());
    fonts
}

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    pub size: f32,
    pub weight: Weight,
    pub color: Color32,
}

impl Line {
    pub fn new(text: impl Into<String>, size: f32, weight: Weight, color: Color32) -> Self {
        Self { text: text.into(), size, weight, color }
    }
}

/// Draws in the device's 800 x 480 coordinates at whatever size the preview is.
#[derive(Clone)]
pub struct Canvas {
    pub painter: Painter,
    pub origin: Pos2,
    pub scale: f32,
    pub lettering: Lettering,
}

impl Canvas {
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(w, h) * self.scale)
    }

    fn lay_out(&self, line: &Line, width: f32, rows: usize) -> Arc<Galley> {
        let font = FontId::new(line.size * self.scale, family(self.lettering, line.weight));
        let mut job = LayoutJob::simple(line.text.clone(), font, line.color, width * self.scale);
        job.wrap = TextWrapping {
            max_width: width * self.scale,
            max_rows: rows,
            break_anywhere: rows == 1,
            ..Default::default()
        };
        self.painter.layout_job(job)
    }

    /// The size a line takes up, in device pixels.
    pub fn measure(&self, line: &Line, width: f32, rows: usize) -> Vec2 {
        self.lay_out(line, width, rows).size() / self.scale
    }

    /// Text that wraps to `rows` and ends in an ellipsis when it doesn't fit.
    pub fn text(&self, line: &Line, anchor: Align2, x: f32, y: f32, width: f32, rows: usize) {
        let galley = self.lay_out(line, width, rows);
        let place = anchor.anchor_size(self.at(x, y), galley.size());
        self.painter.galley(pos2(place.min.x, place.min.y), galley, line.color);
    }
}
