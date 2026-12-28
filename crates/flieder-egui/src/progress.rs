//! Static progress with a separate, localised label.

use egui::{ProgressBar, Response, Ui};

/// Shows a fraction from zero to one with the supplied status above the bar.
/// Include the formatted value in the label when it is needed visually.
pub fn show(ui: &mut Ui, fraction: f32, label: &str) -> Response {
    ui.vertical(|ui| {
        let caption = ui.label(label);
        let fill = ui.visuals().widgets.active.bg_stroke.color;
        // A rounded egui bar paints a minimum cap even at zero.
        let bar = ProgressBar::new(fraction)
            .fill(fill)
            .desired_width(ui.available_width())
            .corner_radius(0);
        ui.add(bar).labelled_by(caption.id)
    })
    .inner
}
