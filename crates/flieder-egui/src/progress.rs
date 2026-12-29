//! Static progress with a separate, localised label.

use egui::{ProgressBar, Response, Ui};

/// Shows a fraction from zero to one with the supplied status above the bar.
/// Include the formatted value in the label when it is needed visually.
pub fn show(ui: &mut Ui, fraction: f32, label: &str) -> Response {
    indicator(ui, fraction, label, None)
}

/// Shows the localised status above the bar and exposes it as the value of a named task.
/// Provide a fraction from zero to one and keep the task name independent of progress.
///
/// ```
/// use egui::Ui;
/// use flieder_egui::progress;
///
/// fn report(ui: &mut Ui, fraction: f32, status: &str) {
///     progress::show_task(ui, fraction, "Reading files", status);
/// }
/// ```
pub fn show_task(ui: &mut Ui, fraction: f32, name: &str, status: &str) -> Response {
    indicator(ui, fraction, status, Some(name))
}

fn indicator(ui: &mut Ui, fraction: f32, label: &str, name: Option<&str>) -> Response {
    ui.vertical(|ui| {
        let caption = ui.label(label);
        let fill = ui.visuals().widgets.active.bg_stroke.color;
        // A rounded egui bar paints a minimum cap even at zero.
        let bar = ProgressBar::new(fraction)
            .fill(fill)
            .desired_width(ui.available_width())
            .corner_radius(0);
        let response = ui.add(bar);
        if let Some(task) = name {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_label(task);
                node.set_min_numeric_value(0.0);
                node.set_max_numeric_value(100.0);
                node.set_value(label);
            });
            response
        } else {
            response.labelled_by(caption.id)
        }
    })
    .inner
}
