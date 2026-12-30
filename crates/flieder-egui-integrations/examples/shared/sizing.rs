//! Size picker and labels for the native examples.

use egui::{Id, Ui};
use flieder_egui::density_picker;
use flieder_egui::design::{Density, DensityPreference};

use crate::devices::Sizing;

pub(super) fn choose(ui: &mut Ui, size: &mut Sizing) {
    if let Some(selected) = density_picker::show(
        ui,
        Id::unique("density"),
        "Control size",
        size.saved,
        size.devices,
        Density::Comfortable,
        label,
    ) {
        size.saved = selected;
        ui.ctx().request_repaint();
    }
}

pub(super) const fn label(choice: DensityPreference) -> &'static str {
    match choice {
        DensityPreference::Automatic => "Automatic",
        DensityPreference::Compact => "Compact",
        DensityPreference::Comfortable => "Comfortable",
        DensityPreference::Touch => "Touch",
        _ => "Other",
    }
}
