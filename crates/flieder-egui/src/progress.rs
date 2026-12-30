//! Static progress with a separate, localised label.

mod counted;

pub use counted::{Count, Task, task};

use egui::accesskit::Role;
use egui::{Id, ProgressBar, Response, Ui, UiBuilder};
use flieder_design::Palette;

use crate::{ViewTheme, appearance};

const TRACK_HEIGHT: f32 = 8.0;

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

/// Displays a passive measurement in the range zero to one with host-formatted text.
/// Finite samples are clamped. Supply missing-value text for absent or non-finite samples.
pub fn meter(ui: &mut Ui, id: Id, name: &str, sample: Option<f32>, text: &str) -> Response {
    let fraction = sample.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0));
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        let response = indicator(ui, fraction.unwrap_or_default(), text, Some(name));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(Role::Meter);
            node.set_max_numeric_value(1.0);
            if let Some(value) = fraction {
                node.set_numeric_value(f64::from(value));
            } else {
                node.clear_numeric_value();
            }
        });
        response
    })
    .inner
}

fn percentage(fraction: f32) -> f64 {
    let fraction = if fraction.is_nan() {
        0.0
    } else {
        fraction.clamp(0.0, 1.0)
    };
    let whole = (fraction * 100.0).round();
    if fraction.eq(&(whole / 100.0)) {
        f64::from(whole)
    } else {
        f64::from(fraction) * 100.0
    }
}

fn indicator(ui: &mut Ui, fraction: f32, label: &str, name: Option<&str>) -> Response {
    ui.vertical(|ui| {
        let caption = ui.label(label);
        let fill = ViewTheme::palette_for(ui)
            .filter(|palette| *palette == Palette::brand(palette.mode))
            .map_or_else(
                || ui.visuals().widgets.active.bg_stroke.color,
                |palette| appearance::colour(palette.success),
            );
        // A rounded egui bar paints a minimum cap even at zero.
        let bar = ProgressBar::new(fraction)
            .fill(fill)
            .desired_height(TRACK_HEIGHT)
            .desired_width(ui.available_width())
            .corner_radius(0);
        let response = ui.add(bar);
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(100.0);
            node.set_numeric_value(percentage(fraction));
        });
        if let Some(task) = name {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_label(task);
                node.set_value(label);
            });
            response
        } else {
            response.labelled_by(caption.id)
        }
    })
    .inner
}
