//! Read-only trend plots with a visible, localised text equivalent.

use egui::accesskit::Role;
use egui::{Id, Label, Response, Sense, Ui, WidgetInfo};
use egui_plot::{Line, Plot, PlotPoint, PlotPoints};
use flieder_egui::workspace;

/// Draws a single trend without gesture navigation, automatic series colours or hover-only data.
/// Give the key finding and units in the summary and supply exact values in the host.
pub fn line(ui: &mut Ui, id: Id, summary: &str, points: &[PlotPoint]) -> Response {
    let caption = ui.add(Label::new(summary).wrap());
    let stroke = ui.visuals().widgets.active.bg_stroke;
    let series = Line::new("", PlotPoints::Borrowed(points))
        .id(id.with("line"))
        .stroke(stroke)
        .allow_hover(false);
    let layers = workspace::colours(ui);
    let response = ui
        .scope(|ui| {
            ui.visuals_mut().extreme_bg_color = layers.plot;
            Plot::new("trend")
                .id(id)
                .sense(Sense::hover())
                .allow_drag(false)
                .allow_scroll(false)
                .allow_zoom(false)
                .allow_axis_zoom_drag(false)
                .allow_boxed_zoom(false)
                .allow_double_click_reset(false)
                .show_crosshair(false)
                .show_grid([false, true])
                .show_x(false)
                .show_y(false)
                .grid_color(layers.grid)
                .show(ui, |plot| plot.line(series))
                .response
        })
        .inner;
    response.widget_info(|| WidgetInfo::new(Role::Image));
    response.labelled_by(caption.id)
}
