use egui::accesskit::Role;
use egui::{Frame, Id, Label, Margin, Painter, Rect, Response, Sense, Stroke, Ui, WidgetInfo};
use flieder_design::metrics;

use crate::workspace;

/// Aligns a wrapping text alternative with the commands above a full-width diagram.
pub fn diagram_caption(ui: &mut Ui, caption: &str) -> Response {
    Frame::new()
        .inner_margin(Margin::symmetric(metrics::PANEL_INSET, 0))
        .show(ui, |ui| ui.add(Label::new(caption).wrap()))
        .inner
}

/// Draws a neutral plan with a decorative grid and a localised image description.
/// Supply labelled axes and a legend in the drawing and exact values as text or a table.
pub fn diagram(
    ui: &mut Ui,
    id: Id,
    height: f32,
    description: &str,
    paint: impl FnOnce(&Painter, Rect),
) -> Response {
    const GRID: f32 = 36.0;
    let size = egui::vec2(ui.available_width().max(1.0), height.max(1.0));
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, description));
    let layers = workspace::colours(ui);
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, layers.plot);
    let grid = Stroke::new(1.0, layers.grid);
    let clip = painter.clip_rect();
    if clip.is_positive() {
        let first = |start: f32, origin: f32| start + (origin - start).rem_euclid(GRID);
        let lines = |start: f32, end: f32| {
            std::iter::successors(Some(start), move |&n| {
                let next = n + GRID;
                (next > n && next < end).then_some(next)
            })
        };
        for x in lines(first(clip.left(), rect.left()), clip.right()) {
            painter.vline(x, clip.y_range(), grid);
        }
        for y in lines(first(clip.top(), rect.top()), clip.bottom()) {
            painter.hline(clip.x_range(), y, grid);
        }
        paint(&painter, rect);
    }
    response
}
