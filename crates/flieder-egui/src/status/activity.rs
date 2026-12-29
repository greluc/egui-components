use egui::accesskit::Role;
use egui::{Color32, Id, Response, Sense, Stroke, Ui, Vec2, WidgetInfo};

/// Reserves a fixed circle and exposes a named image only while active.
pub fn activity(ui: &mut Ui, id: Id, active: bool, name: &str) -> Response {
    let diameter = ui.spacing().icon_width;
    let (_, rect) = ui.allocate_space(Vec2::splat(diameter));
    let response = ui.interact(rect, id, Sense::hover());
    let ink = ui.visuals().text_color();
    let stroke = Stroke::new(ui.visuals().widgets.inactive.fg_stroke.width.max(1.0), ink);
    let fill = if active { ink } else { Color32::TRANSPARENT };
    ui.painter().circle(
        rect.center(),
        (diameter - stroke.width).max(0.0) * 0.5,
        fill,
        stroke,
    );
    if active {
        response.widget_info(|| WidgetInfo::labeled(Role::Image, response.enabled(), name));
    }
    response
}
