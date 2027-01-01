//! Text and tiles over the planet.

use eframe::egui::{Align2, Color32, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use orbo_core::controls::{Controls, Page};
use orbo_core::settings::Settings;
use orbo_core::wire::WallClock;

use crate::planet::Scene;
use crate::text::{Canvas, Line, Weight};

const INK: Color32 = Color32::from_rgb(0xf5, 0xf2, 0xeb);
const SOFT: Color32 = Color32::from_rgb(0xb0, 0xb1, 0xb6);
const DIM: Color32 = Color32::from_rgb(0x9a, 0x9b, 0xa1);
const TRACK: Color32 = Color32::from_rgb(0x30, 0x34, 0x3f);
const BAR: Color32 = Color32::from_rgb(0x8f, 0x92, 0x9b);

const TILE_TOP: f32 = 350.0;
const TILE_HEIGHT: f32 = 112.0;
const TILE_WIDTH: f32 = 181.0;
const TILE_STEP: f32 = 193.0;
const TILE_LEFT: f32 = 20.0;

pub fn tile_at(p: Pos2) -> Option<Page> {
    Page::ALL.into_iter().enumerate().find_map(|(i, page)| {
        let corner = pos2(TILE_LEFT + i as f32 * TILE_STEP, TILE_TOP);
        Rect::from_min_size(corner, vec2(TILE_WIDTH, TILE_HEIGHT)).contains(p).then_some(page)
    })
}

/// One line of the main text: what it says, its rows and line height, and a value on the right.
struct Row {
    line: Line,
    rows: usize,
    height: f32,
    value: Option<Line>,
    after: f32,
}

impl Row {
    fn new(line: Line, height: f32) -> Self {
        Self { line, rows: 1, height, value: None, after: 0.0 }
    }

    fn then(self, after: f32) -> Self {
        Self { after, ..self }
    }
}

fn time(clock: &WallClock, clock_24h: bool) -> String {
    let hour = match (clock_24h, clock.hour % 12) {
        (true, _) => return format!("{:02}:{:02}", clock.hour, clock.minute),
        (false, 0) => 12,
        (false, h) => h,
    };
    format!("{hour}:{:02}", clock.minute)
}

fn song_time(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn pair(name: &str, value: String, size: f32) -> Row {
    let line = |text: String| Line::new(text, size, Weight::Light, DIM);
    Row { value: Some(line(value)), ..Row::new(line(name.to_owned()), size * 1.45) }
}

fn no_pc() -> [Row; 2] {
    let title = Line::new("Waiting for your PC", 46.0, Weight::Medium, INK);
    let help = Line::new("Open Orbo on the PC this is plugged into.", 24.0, Weight::Light, SOFT);
    [
        Row { rows: 2, height: 104.0, ..Row::new(title, 0.0) }.then(10.0),
        Row { rows: 3, height: 0.0, ..Row::new(help, 0.0) },
    ]
}

fn main_text(controls: &Controls, settings: &Settings, clock: &WallClock, now: f64) -> Vec<Row> {
    let dashboard = settings.look.dashboard;
    let (big_size, small_size) = if dashboard { (104.0, 22.0) } else { (124.0, 25.0) };
    let big = |text: String, size: f32| Row::new(Line::new(text, size, Weight::Light, INK), size * 0.95);
    let sub = |text: &str| Row::new(Line::new(text, 28.0, Weight::Light, SOFT), 33.6);

    if controls.idle {
        return vec![big(time(clock, settings.look.clock_24h), 108.0), sub(&clock.long_date)];
    }
    match controls.view(now) {
        Page::Volume => {
            let selected = controls.volumes.get(controls.channel);
            let level = match selected {
                _ if controls.live.muted => "Off".to_owned(),
                Some(v) => v.level.to_string(),
                None => "\u{2013}".to_owned(),
            };
            let others = controls
                .volumes
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != controls.channel)
                .map(|(_, v)| pair(&v.name, v.level.to_string(), small_size));
            let name = selected.map_or("No sound device", |v| &v.name);
            [big(level, big_size), sub(name).then(12.0)].into_iter().chain(others).collect()
        }
        Page::Launch if settings.apps.is_empty() => vec![
            Row::new(Line::new("Launcher", 46.0, Weight::Medium, INK), 60.0),
            Row { rows: 2, height: 67.0, ..sub("Add programs in the editor.") },
        ],
        Page::Launch => {
            let hint = if controls.is_opening(now) { "Opening" } else { "Press to open" };
            let apps = settings.apps.iter().enumerate().map(|(i, app)| {
                if i == controls.app {
                    Row::new(Line::new(&app.name, 42.0, Weight::Medium, INK), 52.0)
                } else {
                    Row::new(Line::new(&app.name, 26.0, Weight::Light, DIM), 36.0)
                }
            });
            let hint = Row::new(Line::new(hint, 22.0, Weight::Light, SOFT), 30.0);
            apps.chain([hint]).collect()
        }
        Page::Music => match &controls.live.media {
            None => vec![Row {
                rows: 2,
                height: 104.0,
                ..Row::new(Line::new("Nothing playing", 48.0, Weight::Medium, INK), 52.0)
            }],
            Some(m) => {
                let title = Row {
                    rows: 3,
                    height: 0.0,
                    ..Row::new(Line::new(&m.title, 46.0, Weight::Medium, INK), 0.0)
                };
                let progress = (m.duration > 0).then(|| {
                    let paused = if m.playing { "" } else { "Paused at " };
                    sub(&format!("{paused}{}", song_time(m.position)))
                });
                [title.then(10.0), sub(&m.artist).then(18.0)].into_iter().chain(progress).collect()
            }
        },
        Page::Pc => {
            let readings = &controls.live.readings;
            let Some(selected) = readings.get(controls.stat) else {
                return vec![sub("Reading your PC")];
            };
            let others = readings
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != controls.stat)
                .map(|(_, r)| pair(&r.name, r.text.clone(), small_size));
            [big(selected.text.clone(), big_size), sub(&selected.name).then(18.0)]
                .into_iter()
                .chain(others)
                .collect()
        }
    }
}

fn draw_main_text(canvas: &Canvas, rows: &[Row], compact: bool) {
    let (left, top, width, height) =
        if compact { (28.0, 52.0, 250.0, 290.0) } else { (40.0, 0.0, 270.0, 480.0) };
    let tall = |r: &Row| if r.height > 0.0 { r.height } else { canvas.measure(&r.line, width, r.rows).y };
    let total: f32 = rows.iter().map(|r| tall(r) + r.after).sum();
    let mut y = top + (height - total) / 2.0;
    for row in rows {
        let (row_height, middle) = (tall(row), y + tall(row) / 2.0);
        let room = if row.value.is_some() { width - 60.0 } else { width };
        canvas.text(&row.line, Align2::LEFT_CENTER, left, middle, room, row.rows);
        if let Some(value) = &row.value {
            canvas.text(value, Align2::RIGHT_CENTER, left + width, middle, 60.0, 1);
        }
        y += row_height + row.after;
    }
}

fn draw_top_bar(canvas: &Canvas, controls: &Controls, settings: &Settings, clock: &WallClock) {
    let now = Line::new(time(clock, settings.look.clock_24h), 22.0, Weight::Medium, INK);
    let width = canvas.measure(&now, 120.0, 1).x;
    canvas.text(&now, Align2::LEFT_TOP, 28.0, 14.0, 120.0, 1);
    let date = Line::new(&clock.short_date, 22.0, Weight::Light, SOFT);
    canvas.text(&date, Align2::LEFT_TOP, 40.0 + width, 14.0, 300.0, 1);
    let state = match &controls.live.media {
        _ if controls.live.muted => "Muted",
        Some(m) if m.playing => "Playing",
        Some(_) => "Paused",
        None => "",
    };
    let state = Line::new(state, 22.0, Weight::Light, SOFT);
    canvas.text(&state, Align2::RIGHT_TOP, 772.0, 14.0, 200.0, 1);
}

fn draw_tile(canvas: &Canvas, page: Page, x: f32, controls: &Controls, settings: &Settings, hot: Color32) {
    let small = |text: &str| Line::new(text, 18.0, Weight::Light, SOFT);
    let strong = |text: &str, size| Line::new(text, size, Weight::Medium, INK);
    let (left, width) = (x + 16.0, TILE_WIDTH - 32.0);
    let round = |px: f32| px * canvas.scale;
    let bottom = TILE_TOP + TILE_HEIGHT - 13.0;
    match page {
        Page::Volume => {
            canvas.text(&small("Volume"), Align2::LEFT_TOP, left, TILE_TOP + 12.0, width, 1);
            let count = controls.volumes.len().max(1) as f32;
            let bar = (width - 7.0 * (count - 1.0)) / count;
            for (i, v) in controls.volumes.iter().enumerate() {
                let bar_left = left + i as f32 * (bar + 7.0);
                let level = if controls.live.muted { 0.0 } else { f32::from(v.level) / 100.0 };
                let filled = 52.0 * level;
                let color = if i == controls.channel { hot } else { BAR };
                let painter = &canvas.painter;
                painter.rect_filled(canvas.rect(bar_left, bottom - 52.0, bar, 52.0), round(4.0), TRACK);
                painter.rect_filled(canvas.rect(bar_left, bottom - filled, bar, filled), round(4.0), color);
            }
        }
        Page::Launch => {
            let count = settings.apps.len();
            let name = settings.apps.get(controls.app).map_or("Empty", |a| &a.name);
            let place = if count == 0 {
                "Add programs".to_owned()
            } else {
                format!("{} of {count}", controls.app + 1)
            };
            canvas.text(&small("Launcher"), Align2::LEFT_TOP, left, TILE_TOP + 12.0, width, 1);
            canvas.text(&strong(name, 25.0), Align2::LEFT_CENTER, left, TILE_TOP + 56.0, width, 1);
            canvas.text(&small(&place), Align2::LEFT_BOTTOM, left, bottom, width, 1);
        }
        Page::Music => {
            let media = controls.live.media.as_ref();
            let title = media.map_or("Nothing playing", |m| &m.title);
            canvas.text(&strong(title, 22.0), Align2::LEFT_TOP, left, TILE_TOP + 12.0, width, 2);
            let played = media
                .filter(|m| m.duration > 0)
                .map_or(0.0, |m| (m.position as f32 / m.duration as f32).min(1.0));
            canvas.painter.rect_filled(canvas.rect(left, bottom - 7.0, width, 7.0), round(4.0), TRACK);
            canvas.painter.rect_filled(canvas.rect(left, bottom - 7.0, width * played, 7.0), round(4.0), hot);
        }
        Page::Pc => {
            let label = |i: usize| controls.live.readings.get(i).map(|r| format!("{} {}", r.name, r.text));
            let tiny = |text: String| Line::new(text, 16.0, Weight::Light, SOFT);
            if let Some(text) = label(0) {
                canvas.text(&tiny(text), Align2::LEFT_TOP, left, TILE_TOP + 12.0, width, 1);
            }
            if let Some(text) = label(1) {
                canvas.text(&tiny(text), Align2::RIGHT_TOP, left + width, TILE_TOP + 12.0, width, 1);
            }
            if let Some(text) = label(2) {
                canvas.text(&small(&text), Align2::LEFT_BOTTOM, left, bottom, width, 1);
            }
            let last = controls.cpu_history.len().saturating_sub(1).max(1) as f32;
            let points = controls
                .cpu_history
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    canvas.at(left + width * i as f32 / last, TILE_TOP + 68.0 - f32::from(*v) * 0.28)
                })
                .collect();
            canvas.painter.add(Shape::line(points, Stroke::new(round(2.5), hot)));
        }
    }
}

fn draw_tiles(canvas: &Canvas, controls: &Controls, settings: &Settings, now: f64, hot: Color32) {
    let view = controls.view(now);
    for (i, page) in Page::ALL.into_iter().enumerate() {
        let x = TILE_LEFT + i as f32 * TILE_STEP;
        let rect = canvas.rect(x, TILE_TOP, TILE_WIDTH, TILE_HEIGHT);
        let (fill, edge) = if page == view {
            (Color32::from_rgba_unmultiplied(34, 38, 49, 224), hot)
        } else {
            (Color32::from_rgba_unmultiplied(18, 21, 29, 199), Color32::TRANSPARENT)
        };
        let stroke = Stroke::new(2.0 * canvas.scale, edge);
        canvas.painter.rect(rect, 14.0 * canvas.scale, fill, stroke, StrokeKind::Inside);
        draw_tile(canvas, page, x, controls, settings, hot);
    }
}

fn draw_moon_label(canvas: &Canvas, controls: &Controls, scene: &Scene) {
    let Some(moon) = scene.moons.iter().find(|m| m.selected) else { return };
    let Some((x, y)) = scene.moon_on_screen(moon).filter(|(x, _)| *x >= 300.0) else { return };
    let Some(volume) = controls.volumes.get(controls.channel) else { return };
    let away = if (200.0..=280.0).contains(&y) { 1.0 } else { -1.0 };
    let line = [canvas.at(x, y + away * 13.0), canvas.at(x, y + away * 27.0)];
    canvas.painter.line_segment(line, Stroke::new(1.5 * canvas.scale, INK.gamma_multiply(0.7)));
    let anchor = if away > 0.0 { Align2::CENTER_TOP } else { Align2::CENTER_BOTTOM };
    let name = Line::new(&volume.name, 22.0, Weight::Light, INK);
    canvas.text(&name, anchor, x.clamp(350.0, 735.0), y + away * 29.0, 200.0, 1);
}

pub fn draw(
    canvas: &Canvas,
    controls: &Controls,
    settings: &Settings,
    clock: Option<&WallClock>,
    scene: &Scene,
    now: f64,
) {
    let Some(clock) = clock else {
        return draw_main_text(canvas, &no_pc(), false);
    };
    let dashboard = settings.look.dashboard && !controls.idle;
    let [r, g, b] = settings.look.planet.rings;
    if dashboard {
        draw_moon_label(canvas, controls, scene);
        draw_top_bar(canvas, controls, settings, clock);
        draw_tiles(canvas, controls, settings, now, Color32::from_rgb(r, g, b));
    }
    draw_main_text(canvas, &main_text(controls, settings, clock, now), dashboard);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_naturally() {
        let at =
            |hour, minute| WallClock { hour, minute, short_date: String::new(), long_date: String::new() };
        assert_eq!(time(&at(0, 5), false), "12:05");
        assert_eq!(time(&at(15, 30), false), "3:30");
        assert_eq!(time(&at(0, 5), true), "00:05");
        assert_eq!(song_time(212), "3:32");
    }

    #[test]
    fn taps_find_tiles_but_not_gaps() {
        assert_eq!(tile_at(pos2(30.0, 400.0)), Some(Page::Volume));
        assert_eq!(tile_at(pos2(770.0, 455.0)), Some(Page::Pc));
        assert_eq!(tile_at(pos2(207.0, 400.0)), None);
        assert_eq!(tile_at(pos2(400.0, 200.0)), None);
    }
}
