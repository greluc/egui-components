use egui::{Color32, CornerRadius, Rect, Response, Stroke, StrokeKind, Ui, pos2};
use flieder_design::metrics;

use crate::{Action, workspace};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Face {
    Workspace,
    Panel,
    Title { open: bool },
    Primary,
}

impl Face {
    pub(super) fn paint(
        self,
        ui: &Ui,
        response: &Response,
        selected: bool,
        enabled: bool,
    ) -> Color32 {
        let painter = ui.painter();
        let visual = ui.visuals();
        let rect = response.rect;
        let radius = visual.widgets.inactive.corner_radius;
        let text = visual.text_color();
        let muted = visual.weak_text_color();
        if self == Self::Primary {
            if enabled {
                return Action::paint_toolbar_primary(ui, response);
            }
            let inactive = &visual.widgets.inactive;
            painter.rect(
                rect,
                radius,
                inactive.bg_fill,
                inactive.bg_stroke,
                StrokeKind::Inside,
            );
            return muted;
        }
        let colours = workspace::colours(ui);
        let hover = enabled && response.hovered();
        let duration = ui.style().animation_time;
        let hover = if duration > 0.0 {
            ui.ctx()
                .animate_bool_with_time(response.id.with("hover"), hover, duration)
        } else {
            f32::from(hover)
        };
        let pressed = enabled && response.is_pointer_button_down_on();
        let hovered = visual.widgets.hovered.bg_fill;
        if selected && matches!(self, Self::Workspace | Self::Panel) {
            let (fill, mark, width) = if self == Self::Workspace {
                (
                    visual.widgets.inactive.weak_bg_fill,
                    colours.marker,
                    metrics::WORKSPACE_TAB,
                )
            } else {
                (visual.window_fill, muted, metrics::PANEL_TAB)
            };
            let radius = CornerRadius {
                sw: 0,
                se: 0,
                ..radius
            };
            let stroke = Stroke::new(visual.window_stroke.width, colours.frame);
            painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
            painter.hline(
                rect.x_range().shrink(stroke.width),
                stroke.width.mul_add(-0.5, rect.bottom()),
                Stroke::new(stroke.width, fill),
            );
            top_edge(ui.painter(), rect, f32::from(width), mark);
        } else if self == (Self::Title { open: true }) {
            painter.rect_filled(rect, radius, visual.widgets.open.weak_bg_fill);
            painter.hline(
                rect.x_range().shrink(f32::from(radius.nw)),
                rect.bottom() - 1.0,
                Stroke::new(2.0, text),
            );
        } else if pressed || hover > 0.0 {
            let fill = if pressed {
                visual.widgets.active.weak_bg_fill
            } else {
                hovered.gamma_multiply(hover)
            };
            painter.rect_filled(rect, radius, fill);
        }
        if enabled && response.hovered() {
            let mut outline = rect;
            if selected && matches!(self, Self::Workspace | Self::Panel) {
                outline.min.y += f32::from(metrics::WORKSPACE_TAB);
            }
            painter.rect_stroke(
                outline,
                radius,
                visual.widgets.hovered.bg_stroke,
                StrokeKind::Inside,
            );
        }
        if !enabled || (!selected && matches!(self, Self::Workspace | Self::Panel)) {
            muted
        } else {
            text
        }
    }
}

pub(super) fn top_edge(painter: &egui::Painter, rect: Rect, width: f32, mark: Color32) {
    let inset = f32::from(metrics::CONTROL_RADIUS);
    let y = width.mul_add(0.5, rect.top());
    painter.line_segment(
        [pos2(rect.left() + inset, y), pos2(rect.right() - inset, y)],
        Stroke::new(width, mark),
    );
}
