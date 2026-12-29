use egui::accesskit::{Orientation, Role};
use egui::{Id, Label, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo};
use flieder_design::ControlRole;

use super::gesture::{self, TrackPress};
use super::{Change, Scale};
use crate::{ControlLayout, Field};

/// A single focusable track with a visible, non-interactive value readout.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Slider<'label> {
    id: Id,
    label: &'label str,
    name: Option<&'label str>,
    scale: Scale,
    axis: Orientation,
    track_press: TrackPress,
}

impl<'label> Slider<'label> {
    /// Creates a horizontal slider increasing from left to right.
    pub const fn new(id: Id, label: &'label str, scale: Scale) -> Self {
        Self {
            id,
            label,
            name: None,
            scale,
            axis: Orientation::Horizontal,
            track_press: TrackPress::Page,
        }
    }

    /// Supplies a distinct accessible name while keeping the visible caption.
    pub const fn accessible_name(mut self, name: &'label str) -> Self {
        self.name = Some(name);
        self
    }

    /// Increases the value towards the top of a vertical track.
    pub const fn vertical(mut self) -> Self {
        self.axis = Orientation::Vertical;
        self
    }

    /// Moves directly to a track press and follows the pointer until release.
    /// Pressing the thumb still preserves the grab offset.
    pub const fn seek_on_press(mut self) -> Self {
        self.track_press = TrackPress::Seek;
        self
    }

    /// Returns a preview, a request to commit the final value or a cancellation.
    /// Keep passing the confirmed value, accepting a proposal by replacing it on the next pass.
    ///
    /// ```
    /// use egui::{Id, Ui};
    /// use flieder_egui::inputs::{Change, InvalidScale, Scale, Slider};
    ///
    /// fn length(ui: &mut Ui, saved: &mut f64, draft: &mut Option<f64>) -> Result<(), InvalidScale> {
    ///     let scale = Scale::try_new(0.0..=300.0, 2.0)?;
    ///     let slider = Slider::new(Id::unique("length"), "Length", scale);
    ///     match slider.show_phased(ui, *saved, |n| format!("{n} mm")) {
    ///         Some(Change::Preview(value)) => *draft = Some(value),
    ///         Some(Change::Commit { value, .. }) => {
    ///             *saved = value;
    ///             *draft = None;
    ///         }
    ///         Some(Change::Revert) => *draft = None,
    ///         _ => {}
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn show_phased(
        self,
        ui: &mut Ui,
        confirmed: f64,
        format: impl FnOnce(f64) -> String,
    ) -> Option<Change<f64>> {
        self.render(ui, confirmed, format, Update::Phased)
    }

    /// Returns an adjustment within the scale and displays the formatted value with its unit.
    #[must_use]
    pub fn show(self, ui: &mut Ui, value: f64, format: impl FnOnce(f64) -> String) -> Option<f64> {
        match self.render(ui, value, format, Update::Immediate)? {
            Change::Preview(next) | Change::Commit { value: next, .. } => Some(next),
            Change::Revert => None,
        }
    }

    fn render(
        self,
        ui: &mut Ui,
        confirmed: f64,
        format: impl FnOnce(f64) -> String,
        update: Update,
    ) -> Option<Change<f64>> {
        let confirmed = self.scale.bound(confirmed);
        let response = self.track(ui);
        let draft = gesture::draft::<f64>(ui, response.id);
        let input = self.pointer(ui, &response, confirmed).or_else(|| {
            if draft.is_some() || response.is_pointer_button_down_on() {
                return None;
            }
            self.scale
                .adjustment(ui, &response, Role::Slider, || confirmed)
                .map(|value| Change::Commit {
                    value,
                    changed: true,
                })
        });
        let change = if update == Update::Phased
            && let Some(Change::Commit { value, changed }) = input
        {
            let value = self.scale.snap(value);
            value
                .ne(&confirmed)
                .then_some(Change::Commit { value, changed })
        } else {
            input
        };
        let display = match update {
            Update::Immediate => confirmed,
            Update::Phased => change.map_or_else(
                || draft.unwrap_or(confirmed),
                |event| event.display(confirmed),
            ),
        };
        self.paint(ui, &response, display, format(display));
        change
    }

    pub(super) fn paint(self, ui: &mut Ui, response: &Response, value: f64, text: String) {
        self.scale.expose(ui, response, Role::Slider, value, &text);
        let geometry = Track::new(response.rect, self.axis);
        geometry.paint(ui, response, geometry.place(self.scale.fraction(value)));
        ui.add(Label::new(text).selectable(false).wrap());
    }

    pub(super) fn track(self, ui: &mut Ui) -> Response {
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
            response
        };
        let response = ui.add(Field::new(self.id, self.label, track));
        if let Some(name) = self.name.filter(|name| !name.trim().is_empty()) {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.clear_labelled_by();
                node.set_label(name);
            });
        }
        response
    }

    pub(super) fn pointer(self, ui: &Ui, response: &Response, value: f64) -> Option<Change<f64>> {
        let track = Track::new(response.rect, self.axis);
        let thumb = track.place(self.scale.fraction(value));
        let size = Vec2::splat(track.diameter);
        gesture::drag(
            ui,
            response,
            value,
            Rect::from_center_size(thumb, size),
            |grab, point| self.scale.at(track.fraction(point - grab + size * 0.5)),
            |point| {
                let desired = self.scale.at(track.fraction(point));
                let jump = self.scale.jump(Role::Slider);
                desired.clamp(value - jump, value + jump)
            },
            self.track_press,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Update {
    Immediate,
    Phased,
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

    fn fraction(&self, position: Pos2) -> f64 {
        let projection = f64::from((position - self.start).dot(self.extent));
        let denominator = f64::from(self.extent.length_sq()).max(f64::EPSILON);
        (projection / denominator).clamp(0.0, 1.0)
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
