use egui::accesskit::Role;
use egui::{Id, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo};
use flieder_design::metrics;

use crate::{ViewTheme, workspace};

/// Draws a selectable catalogue entry with a stable host ID and full accessible name.
/// Paint the localised caption and image in the supplied inner rectangle.
pub fn card(
    ui: &mut Ui,
    id: Id,
    name: &str,
    selected: bool,
    size: Vec2,
    paint: impl FnOnce(&Painter, Rect),
) -> Response {
    let (_, rect) = ui.allocate_space(size.max(ui.spacing().interact_size));
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, response.enabled(), selected, name));
    ui.ctx()
        .accesskit_node_builder(id, |node| node.set_selected(selected));
    let layers = workspace::colours(ui);
    let visuals = ui.visuals();
    let fill = if selected {
        visuals.widgets.active.weak_bg_fill
    } else if response.hovered() {
        visuals.widgets.hovered.bg_fill
    } else {
        visuals.window_fill
    };
    let width = f32::from(metrics::FOCUS_WIDTH);
    let edge = if selected {
        Stroke::new(width, layers.marker)
    } else if response.hovered() {
        visuals.widgets.hovered.bg_stroke
    } else {
        Stroke::new(visuals.window_stroke.width, layers.frame)
    };
    ui.painter().rect(
        rect,
        metrics::CONTROL_RADIUS,
        fill,
        edge,
        StrokeKind::Inside,
    );
    let content = rect.shrink(width);
    if ui.is_rect_visible(content) {
        paint(&ui.painter().with_clip_rect(content), content);
    }
    if response.has_focus() {
        ViewTheme::paint_focus(
            ui,
            &response,
            ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
        );
        if response.gained_focus() {
            ui.scroll_to_rect(ViewTheme::focus_rect(&response), None);
        }
    }
    response
}
