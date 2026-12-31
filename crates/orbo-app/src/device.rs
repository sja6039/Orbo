//! A picture of the Car Thing with a working dial and buttons, around the real screen.

use eframe::egui::{
    Color32, CornerRadius, Event, Pos2, Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use orbo_core::controls::Input;
use orbo_core::look::{Action, Rgb};

pub const SIZE: Vec2 = vec2(1080.0, 600.0);
const SCREEN: (f32, f32) = (32.0, 58.0);
const DIAL: (f32, f32) = (956.0, 214.0);
const DIAL_RADIUS: f32 = 98.0;
const BACK: (f32, f32) = (956.0, 434.0);
const BACK_RADIUS: f32 = 38.0;
/// How far to turn the picture of the dial, in degrees, for one step.
const STEP_DEGREES: f32 = 14.0;

pub struct Layout {
    pub screen: Rect,
    origin: Pos2,
    scale: f32,
}

impl Layout {
    pub fn fit(room: Rect) -> Self {
        let scale = (room.width() / SIZE.x).min(room.height() / SIZE.y);
        let origin = room.center() - SIZE * scale / 2.0;
        let screen = Rect::from_min_size(origin + Vec2::from(SCREEN) * scale, orbo_screen::SIZE * scale);
        Self { screen, origin, scale }
    }

    fn at(&self, (x, y): (f32, f32)) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at((x, y)), vec2(w, h) * self.scale)
    }

    fn corner(&self, radius: f32) -> u8 {
        (radius * self.scale).round() as u8
    }
}

fn name(response: &Response, label: String) {
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
}

pub fn draw_body(ui: &Ui, layout: &Layout) {
    let painter = ui.painter();
    let round = layout.corner(44.0);
    painter.rect_filled(layout.rect(14.0, 40.0, 1052.0, 566.0), round, Color32::from_rgb(0xbf, 0xbe, 0xba));
    painter.rect_filled(layout.rect(0.0, 16.0, 1080.0, 578.0), round, Color32::from_rgb(0x05, 0x05, 0x05));
    painter.rect_filled(layout.rect(0.0, 16.0, 1080.0, 568.0), round, Color32::from_rgb(0x1a, 0x1a, 0x1a));
}

/// The four top buttons, the dial and the back button.
pub fn controls(
    ui: &mut Ui,
    layout: &Layout,
    buttons: [Action; 4],
    steps_turned: i32,
    accent: Rgb,
) -> Vec<Input> {
    let top = buttons.into_iter().enumerate().filter_map(|(i, action)| {
        let rect = layout.rect(70.0 + i as f32 * 184.0, 0.0, 132.0, 16.0);
        let button = ui
            .interact(
                rect.expand2(vec2(0.0, 6.0 * layout.scale)),
                ui.scope_id().with(("top button", i)),
                Sense::click(),
            )
            .on_hover_text(action.label());
        name(&button, format!("Top button {}: {}", i + 1, action.label()));
        let shade = if button.hovered() || button.has_focus() { 0x77 } else { 0x3d };
        let round = layout.corner(12.0);
        ui.painter().rect_filled(
            rect,
            CornerRadius { nw: round, ne: round, sw: 0, se: 0 },
            Color32::from_gray(shade),
        );
        button.clicked().then_some(Input::Button(i))
    });
    let top: Vec<Input> = top.collect();
    let dial = dial(ui, layout, steps_turned, accent);
    let back = back(ui, layout);
    top.into_iter().chain(dial).chain(back).collect()
}

fn back(ui: &Ui, layout: &Layout) -> Option<Input> {
    let center = layout.at(BACK);
    let radius = BACK_RADIUS * layout.scale;
    let area = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let button = ui.interact(area, ui.scope_id().with("back"), Sense::click());
    name(&button, "Back".to_owned());
    let shade = if button.hovered() || button.has_focus() { 0x48 } else { 0x30 };
    let painter = ui.painter();
    painter.circle_filled(center, radius, Color32::from_gray(shade));
    let stroke = Stroke::new(3.0 * layout.scale, Color32::from_gray(0xdd));
    let arm = 12.0 * layout.scale;
    painter.line_segment([center - vec2(arm, 0.0), center + vec2(arm, 0.0)], stroke);
    painter.line_segment([center - vec2(arm, 0.0), center - vec2(arm * 0.3, arm * 0.7)], stroke);
    painter.line_segment([center - vec2(arm, 0.0), center - vec2(arm * 0.3, -arm * 0.7)], stroke);
    button.clicked().then_some(Input::Back)
}

/// Whole steps in a drag around the dial, and the angle left over.
fn steps_between(from: f32, to: f32) -> (i32, f32) {
    let turned = (to - from + 180.0).rem_euclid(360.0) - 180.0;
    let steps = (turned / STEP_DEGREES) as i32;
    (steps, from + steps as f32 * STEP_DEGREES)
}

fn dial(ui: &Ui, layout: &Layout, steps_turned: i32, accent: Rgb) -> Option<Input> {
    let center = layout.at(DIAL);
    let radius = DIAL_RADIUS * layout.scale;
    let id = ui.scope_id().with("dial");
    let area = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let knob = ui
        .interact(area, id, Sense::click_and_drag())
        .on_hover_text("Drag or scroll to turn. Click to press.");
    name(&knob, "Dial".to_owned());

    let painter = ui.painter();
    painter.circle_filled(center, radius, Color32::from_gray(0x08));
    let rim = if knob.has_focus() { Color32::WHITE } else { Color32::from_gray(0x55) };
    painter.circle(center, radius * 0.88, Color32::from_gray(0x2e), Stroke::new(2.0 * layout.scale, rim));
    let angle = (steps_turned as f32 * STEP_DEGREES - 90.0).to_radians();
    let out = vec2(angle.cos(), angle.sin()) * radius;
    let mark = Stroke::new(8.0 * layout.scale, Color32::from_rgb(accent[0], accent[1], accent[2]));
    painter.line_segment([center + out * 0.42, center + out * 0.7], mark);

    let angle_at = |p: Pos2| (p - center).angle().to_degrees();
    if knob.drag_started()
        && let Some(start) = ui.input(|i| i.pointer.press_origin())
    {
        ui.data_mut(|d| d.insert_temp(id, angle_at(start)));
    }
    if knob.dragged()
        && let Some(p) = knob.interact_pointer_pos()
    {
        let from = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| angle_at(p));
        let (steps, rest) = steps_between(from, angle_at(p));
        ui.data_mut(|d| d.insert_temp(id, rest));
        return (steps != 0).then_some(Input::Turn(steps));
    }
    if knob.clicked() {
        return Some(Input::Press);
    }
    let scrolled: f32 = if knob.hovered() {
        ui.input(|i| {
            i.events.iter().map(|e| if let Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum()
        })
    } else {
        0.0
    };
    (scrolled != 0.0).then_some(Input::Turn(if scrolled < 0.0 { 1 } else { -1 }))
}

pub fn aspect_height(width: f32) -> f32 {
    pos2(width, width * SIZE.y / SIZE.x).y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_counts_steps_across_the_seam() {
        assert_eq!(steps_between(0.0, 30.0), (2, 28.0));
        assert_eq!(steps_between(175.0, -170.0), (1, 189.0));
        assert_eq!(steps_between(-175.0, 170.0), (-1, -189.0));
        assert_eq!(steps_between(10.0, 15.0), (0, 10.0));
    }
}
