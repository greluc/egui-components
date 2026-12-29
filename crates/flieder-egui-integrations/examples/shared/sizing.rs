//! Hybrid pointer profile and English labels for the native samples.

use egui::{Id, Ui};
use flieder_egui::density_picker;
use flieder_egui::design::{Capabilities, Density, DensityPreference};

const INPUT: Capabilities = Capabilities::Hybrid;
const DESKTOP: Density = Density::Comfortable;

pub(super) const fn resolve(saved: DensityPreference) -> Density {
    saved.resolve(INPUT, DESKTOP)
}

pub(super) fn choose(ui: &mut Ui, saved: &mut DensityPreference) {
    if let Some(selected) = density_picker::show(
        ui,
        Id::unique("density"),
        "Control size",
        *saved,
        INPUT,
        DESKTOP,
        label,
    ) {
        *saved = selected;
        ui.ctx().request_repaint();
    }
}

const fn label(choice: DensityPreference) -> &'static str {
    match choice {
        DensityPreference::Automatic => "Automatic",
        DensityPreference::Compact => "Compact",
        DensityPreference::Comfortable => "Comfortable",
        DensityPreference::Touch => "Touch",
        _ => "Other",
    }
}
