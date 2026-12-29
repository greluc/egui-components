use egui::accesskit::Role;
use egui::{Align2, Id, Rect, Sense, StrokeKind, TextWrapMode, Ui, Vec2, WidgetInfo, WidgetText};
use flieder_design::ControlRole;

use super::gesture::{self, TrackPress};
use super::position_axis::{AxisEdit, PositionAxis};
use super::{Change, Position};
use crate::ControlLayout;

/// A labelled marker moving within a host-sized preview.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct PositionPreview<'label> {
    id: Id,
    minimum: Vec2,
    horizontal: &'label str,
    vertical: &'label str,
}

impl<'label> PositionPreview<'label> {
    /// Takes a stable identity and localised names for the two physical axes.
    pub const fn new(id: Id, horizontal: &'label str, vertical: &'label str) -> Self {
        Self {
            id,
            minimum: Vec2::ZERO,
            horizontal,
            vertical,
        }
    }

    /// Sets the minimum outer size in points, allowing for larger text and touch targets.
    pub fn marker_size(mut self, size: Vec2) -> Self {
        self.minimum = dimensions(size);
        self
    }

    /// Draws the preview using the last confirmed position and a localised value formatter.
    /// Keep a distinct ID per item and discard any host preview when removing it.
    ///
    /// ```
    /// use egui::{Id, Ui};
    /// use flieder_egui::inputs::{Change, Position, PositionPreview};
    ///
    /// fn place(ui: &mut Ui, saved: &mut Position) {
    ///     let preview = PositionPreview::new(Id::unique("caption"), "Across", "Down");
    ///     let size = egui::vec2(ui.available_width(), 160.0);
    ///     let percent = |n: f32| format!("{:.0}%", n * 100.0);
    ///     if let Some(Change::Commit { value, .. }) = preview.show(ui, size, *saved, "Name", percent) {
    ///         *saved = value;
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn show(
        self,
        ui: &mut Ui,
        size: Vec2,
        confirmed: Position,
        marker: impl Into<WidgetText>,
        format: impl Fn(f32) -> String,
    ) -> Option<Change<Position>> {
        let (_, area) = ui.allocate_space(dimensions(size));
        let layout = ControlLayout::new(ui, ControlRole::Action);
        let padding = ui.spacing().button_padding * 2.0;
        let width = (area.width() - padding.x).max(1.0);
        let text = marker
            .into()
            .into_galley(ui, Some(TextWrapMode::Wrap), width, layout.font);
        let outer = (text.size() + padding)
            .max(self.minimum)
            .max(layout.minimum);
        let travel = (area.size() - outer).max(Vec2::ZERO);
        let place =
            |p: Position| Rect::from_min_size(area.min + travel * egui::vec2(p.x(), p.y()), outer);
        let draft = gesture::draft(ui, self.id);
        let current = draft.unwrap_or(confirmed);
        let hit = place(current);
        let mut response = ui.interact(hit.intersect(area), self.id, Sense::DRAG);
        let axis_edit = AxisEdit::previous(ui, self.id);
        let mut event = if axis_edit.is_some() {
            None
        } else {
            gesture::drag(
                ui,
                &response,
                confirmed,
                hit,
                |grab, point| {
                    let delta = point - area.min - grab;
                    Position::new(delta.x / travel.x, delta.y / travel.y)
                },
                |_| confirmed,
                TrackPress::Page,
            )
        };
        let mut display = event.map_or(current, |change| change.display(confirmed));
        let mut show_axis = |ui: &mut Ui, axis: PositionAxis| {
            let label = match axis {
                PositionAxis::Across => self.horizontal,
                PositionAxis::Down => self.vertical,
            };
            let interactive = event.is_none()
                && (axis_edit.is_some()
                    || (draft.is_none() && !response.is_pointer_button_down_on()));
            let next = axis.show(ui, self.id, label, &mut display, &format, interactive);
            event = event.or(next);
        };
        let diameter = layout.minimum.x.max(layout.minimum.y);
        let track_width = ui.spacing().slider_width.max(2.0 * diameter);
        if ui.available_width() >= track_width.mul_add(2.0, ui.spacing().item_spacing.x) {
            ui.columns_const(|[x, y]| {
                show_axis(x, PositionAxis::Across);
                show_axis(y, PositionAxis::Down);
            });
        } else {
            show_axis(ui, PositionAxis::Across);
            show_axis(ui, PositionAxis::Down);
        }
        let rect = place(display);
        response.rect = rect.intersect(area);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, response.enabled(), text.text()));
        let painter = ui.painter_at(area);
        let frame = &ui.visuals().widgets.noninteractive;
        painter.rect(area, 0, frame.bg_fill, frame.bg_stroke, StrokeKind::Inside);
        let ink = ui.style().interact(&response);
        painter.rect(
            rect,
            ink.corner_radius,
            ink.bg_fill,
            ink.bg_stroke,
            StrokeKind::Inside,
        );
        let label = Align2::CENTER_CENTER.align_size_within_rect(text.size(), rect);
        painter.galley(
            label.min - text.rect.min.to_vec2(),
            text,
            ink.fg_stroke.color,
        );
        event
    }
}

fn dimensions(size: Vec2) -> Vec2 {
    let length = |n: f32| if n.is_finite() { n.max(0.0) } else { 0.0 };
    egui::vec2(length(size.x), length(size.y))
}
