use egui::accesskit::{Orientation, Role};
use egui::{
    Color32, Id, InnerResponse, Label, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, WidgetInfo,
};
use flieder_design::{ControlRole, Density, Rgb};

use super::gesture::{self, TrackPress};
use super::{Change, Scale};
use crate::{ControlLayout, Field, ViewTheme, appearance};

#[derive(Clone, Copy, Debug)]
struct TrackColours {
    track: Color32,
    fill: Color32,
    thumb: Color32,
}

/// A single focusable track with an optional, non-interactive value readout.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Slider<'label> {
    id: Id,
    label: &'label str,
    name: Option<&'label str>,
    scale: Scale,
    axis: Orientation,
    track_press: TrackPress,
    colours: Option<TrackColours>,
    touch_thumb: bool,
    external_labels: bool,
    length: Option<f32>,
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
            colours: None,
            touch_thumb: false,
            external_labels: false,
            length: None,
        }
    }

    /// Leaves the visible caption and value to the host, retaining both for assistive technology.
    pub const fn external_labels(mut self) -> Self {
        self.external_labels = true;
        self
    }

    /// Requests the track length in logical points, with room for at least two thumb diameters.
    /// Non-positive and non-finite lengths use the automatic size.
    pub const fn length(mut self, points: f32) -> Self {
        self.length = if points.is_finite() && points > 0.0 {
            Some(points)
        } else {
            None
        };
        self
    }

    /// Keeps the thumb and its hit area at least as large as a touch target.
    pub const fn touch_thumb(mut self) -> Self {
        self.touch_thumb = true;
        self
    }

    /// Uses resolved track, fill and thumb roles from the active palette when enabled.
    pub const fn colours(mut self, track: Rgb, fill: Rgb, thumb: Rgb) -> Self {
        self.colours = Some(TrackColours {
            track: appearance::colour(track),
            fill: appearance::colour(fill),
            thumb: appearance::colour(thumb),
        });
        self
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
        self.show_phased_with_response(ui, confirmed, format).inner
    }

    /// Returns the focusable track and the proposal for a reversible gesture.
    #[must_use]
    pub fn show_phased_with_response(
        self,
        ui: &mut Ui,
        confirmed: f64,
        format: impl FnOnce(f64) -> String,
    ) -> InnerResponse<Option<Change<f64>>> {
        self.render(ui, confirmed, format, Update::Phased)
    }

    /// Returns an adjustment within the scale and displays the formatted value with its unit.
    #[must_use]
    pub fn show(self, ui: &mut Ui, value: f64, format: impl FnOnce(f64) -> String) -> Option<f64> {
        self.show_with_response(ui, value, format).inner
    }

    /// Returns the focusable track together with the immediate value adjustment.
    #[must_use]
    pub fn show_with_response(
        self,
        ui: &mut Ui,
        value: f64,
        format: impl FnOnce(f64) -> String,
    ) -> InnerResponse<Option<f64>> {
        let output = self.render(ui, value, format, Update::Immediate);
        let inner = output.inner.and_then(|event| match event {
            Change::Preview(next) | Change::Commit { value: next, .. } => Some(next),
            Change::Revert => None,
        });
        InnerResponse {
            inner,
            response: output.response,
        }
    }

    fn render(
        self,
        ui: &mut Ui,
        confirmed: f64,
        format: impl FnOnce(f64) -> String,
        update: Update,
    ) -> InnerResponse<Option<Change<f64>>> {
        let confirmed = self.scale.bound(confirmed);
        let mut response = self.track(ui);
        let draft = gesture::draft::<f64>(ui, response.id);
        let changed_scale = draft.is_some()
            && ui.data(|data| data.get_temp::<Scale>(response.id)) != Some(self.scale);
        let pointer = if changed_scale && gesture::cancel(ui, response.id) {
            Some(Change::Revert)
        } else {
            self.pointer(ui, &response, confirmed)
        };
        if gesture::captured::<f64>(ui, response.id) && draft.is_none() {
            ui.data_mut(|data| data.insert_temp(response.id, self.scale));
        }
        let input = pointer.or_else(|| {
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
            let value = self.scale.commit(value);
            value
                .ne(&confirmed)
                .then_some(Change::Commit { value, changed })
        } else {
            input
        };
        let previous = draft.unwrap_or(confirmed);
        let current = match update {
            Update::Immediate => confirmed,
            Update::Phased => previous,
        };
        let display = change.map_or(current, |event| event.display(confirmed));
        if matches!(change, Some(Change::Preview(_) | Change::Commit { .. }))
            && display.ne(&previous)
        {
            response.mark_changed();
        }
        self.paint(ui, &response, display, format(display));
        InnerResponse {
            inner: change,
            response,
        }
    }

    pub(super) fn paint(self, ui: &mut Ui, response: &Response, value: f64, text: String) {
        self.scale.expose(ui, response, Role::Slider, value, &text);
        let geometry = Track::new(response.rect, self.axis);
        geometry.paint(
            ui,
            response,
            geometry.place(self.scale.fraction(value)),
            self.colours,
        );
        if !self.external_labels {
            ui.add(Label::new(text).selectable(false).wrap());
        }
    }

    pub(crate) fn cancel(ui: &Ui, id: Id) -> bool {
        gesture::cancel(ui, id.with("track"))
    }

    pub(super) fn track(self, ui: &mut Ui) -> Response {
        let track = |ui: &mut Ui| {
            let layout = ControlLayout::new(ui, ControlRole::Action);
            let mut diameter = layout.minimum.y.max(layout.minimum.x);
            if self.touch_thumb {
                let widgets = &ui.visuals().widgets;
                let stroke = widgets
                    .inactive
                    .bg_stroke
                    .width
                    .max(widgets.hovered.bg_stroke.width)
                    .max(widgets.active.bg_stroke.width);
                diameter = diameter.max(Density::Touch.target() + stroke);
            }
            let length = self
                .length
                .unwrap_or_else(|| match self.axis {
                    Orientation::Horizontal => ui.available_width(),
                    Orientation::Vertical => ui.spacing().slider_width,
                })
                .max(2.0 * diameter);
            let size = match self.axis {
                Orientation::Horizontal => egui::vec2(length, diameter),
                Orientation::Vertical => egui::vec2(diameter, length),
            };
            let (_, rect) = ui.allocate_space(size);
            let response = ui.interact(rect, self.id.with("track"), Sense::click_and_drag());
            response
                .widget_info(|| WidgetInfo::labeled(Role::Slider, response.enabled(), self.label));
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_orientation(self.axis));
            response
        };
        let response = if self.external_labels {
            let response = track(ui);
            ViewTheme::paint_input(ui, &response, false);
            response
        } else {
            ui.add(Field::new(self.id, self.label, track))
        };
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

    fn paint(&self, ui: &Ui, response: &Response, thumb: Pos2, colours: Option<TrackColours>) {
        let ink = ui.style().interact(response);
        let accent = ui.visuals().widgets.active.bg_stroke;
        let tones = colours
            .filter(|_| response.enabled())
            .unwrap_or(TrackColours {
                track: ink.bg_stroke.color,
                fill: accent.color,
                thumb: ink.fg_stroke.color,
            });
        let painter = ui.painter();
        let width = accent.width * 2.0;
        painter.line_segment(
            [self.start, self.place(1.0)],
            Stroke::new(width, tones.track),
        );
        painter.line_segment([self.start, thumb], Stroke::new(width, tones.fill));
        painter.circle(
            thumb,
            self.diameter.mul_add(0.5, -ink.bg_stroke.width),
            tones.thumb,
            ink.bg_stroke,
        );
    }
}
