use egui::accesskit::{Orientation, Role};
use egui::{Id, Label, PointerButton, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo};
use flieder_design::ControlRole;

use super::Scale;
use crate::{ControlLayout, Field};

/// A single focusable track with a visible, non-interactive value readout.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Slider<'label> {
    id: Id,
    label: &'label str,
    scale: Scale,
    axis: Orientation,
}

impl<'label> Slider<'label> {
    /// Creates a horizontal slider increasing from left to right.
    pub const fn new(id: Id, label: &'label str, scale: Scale) -> Self {
        Self {
            id,
            label,
            scale,
            axis: Orientation::Horizontal,
        }
    }

    /// Increases the value towards the top of a vertical track.
    pub const fn vertical(mut self) -> Self {
        self.axis = Orientation::Vertical;
        self
    }

    /// Returns an adjustment within the scale and displays the formatted value with its unit.
    #[must_use]
    pub fn show(self, ui: &mut Ui, value: f64, format: impl FnOnce(f64) -> String) -> Option<f64> {
        let value = self.scale.bound(value);
        let text = format(value);
        let track = |ui: &mut Ui| {
            let layout = ControlLayout::new(ui, ControlRole::Action);
            let diameter = layout.minimum.y.max(layout.minimum.x);
            let length = match self.axis {
                Orientation::Horizontal => ui.available_width(),
                Orientation::Vertical => ui.spacing().slider_width,
            }
            .max(2.0 * diameter);
            let size = match self.axis {
                Orientation::Horizontal => egui::vec2(length, diameter),
                Orientation::Vertical => egui::vec2(diameter, length),
            };
            let (_, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
            response
                .widget_info(|| WidgetInfo::labeled(Role::Slider, response.enabled(), self.label));
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_orientation(self.axis));
            self.scale.expose(ui, &response, Role::Slider, value, &text);
            response
        };
        let response = ui.add(Field::new(self.id, self.label, track));
        let geometry = Track::new(response.rect, self.axis);
        let thumb = geometry.place(self.scale.fraction(value));
        geometry.paint(ui, &response, thumb);
        ui.add(Label::new(text).selectable(false).wrap());
        self.scale
            .adjustment(ui, &response, Role::Slider, || value)
            .or_else(|| self.pointer(ui, &response, &geometry, thumb, value))
    }

    fn pointer(
        self,
        ui: &Ui,
        response: &Response,
        track: &Track,
        thumb: Pos2,
        value: f64,
    ) -> Option<f64> {
        if !response.enabled() {
            return None;
        }
        let hit = Rect::from_center_size(thumb, Vec2::splat(track.diameter));
        let key = response.id.with("grab");
        if response.drag_started_by(PointerButton::Primary) {
            let from = ui.input(|input| input.pointer.press_origin())?;
            let transform = ui
                .ctx()
                .layer_transform_from_global(response.layer_id)
                .unwrap_or_default();
            let origin = transform * from;
            let offset = hit.contains(origin).then_some(thumb - origin);
            ui.data_mut(|data| data.insert_temp(key, offset));
        }
        let position = response.interact_pointer_pos()?;
        if response.dragged_by(PointerButton::Primary)
            || response.drag_stopped_by(PointerButton::Primary)
        {
            let offset = ui.data_mut(|data| data.get_temp::<Option<Vec2>>(key))??;
            return Some(self.scale.at(track.fraction(position + offset)));
        }
        if response.clicked_by(PointerButton::Primary) && !hit.contains(position) {
            response.request_focus();
            let desired = self.scale.at(track.fraction(position));
            let jump = self.scale.jump(Role::Slider);
            return Some(desired.clamp(value - jump, value + jump));
        }
        None
    }
}

struct Track {
    start: Pos2,
    extent: Vec2,
    diameter: f32,
}

impl Track {
    fn new(rect: Rect, axis: Orientation) -> Self {
        let diameter = rect.width().min(rect.height());
        let inset = diameter * 0.5;
        let (start, end) = match axis {
            Orientation::Horizontal => (
                rect.left_center() + egui::vec2(inset, 0.0),
                rect.right_center() - egui::vec2(inset, 0.0),
            ),
            Orientation::Vertical => (
                rect.center_bottom() - egui::vec2(0.0, inset),
                rect.center_top() + egui::vec2(0.0, inset),
            ),
        };
        Self {
            start,
            extent: end - start,
            diameter,
        }
    }

    fn place(&self, fraction: f32) -> Pos2 {
        self.start + self.extent * fraction
    }

    fn fraction(&self, position: Pos2) -> f32 {
        ((position - self.start).dot(self.extent) / self.extent.length_sq().max(f32::EPSILON))
            .clamp(0.0, 1.0)
    }

    fn paint(&self, ui: &Ui, response: &Response, thumb: Pos2) {
        let ink = ui.style().interact(response);
        let accent = ui.visuals().widgets.active.bg_stroke;
        let painter = ui.painter();
        let width = accent.width * 2.0;
        painter.line_segment(
            [self.start, self.place(1.0)],
            Stroke::new(width, ink.bg_stroke.color),
        );
        painter.line_segment([self.start, thumb], Stroke::new(width, accent.color));
        painter.circle(
            thumb,
            self.diameter.mul_add(0.5, -ink.bg_stroke.width),
            ink.fg_stroke.color,
            ink.bg_stroke,
        );
    }
}
