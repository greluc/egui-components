//! A localised size preference independent of the current colour settings.

use egui::{Id, Ui};
use flieder_design::{Capabilities, Density, DensityPreference};

use crate::segmented::{self, Kind, Preview, Segment};

/// Shows the automatic result alongside the fixed choices and returns a new preference.
/// The application retains the preference when the available devices change.
#[must_use]
pub fn show<'label>(
    ui: &mut Ui,
    id: Id,
    name: &str,
    saved: DensityPreference,
    capabilities: Capabilities,
    desktop: Density,
    label: impl Fn(DensityPreference) -> &'label str,
) -> Option<DensityPreference> {
    with_options(capabilities, desktop, label, |options| {
        segmented::show(ui, id, name, Kind::Text, saved, options)
    })
}

/// Draws an inert example with the same labels and layout as [`show`].
pub fn preview<'label>(
    ui: &mut Ui,
    id: Id,
    name: &str,
    sample: Preview<DensityPreference>,
    capabilities: Capabilities,
    desktop: Density,
    label: impl Fn(DensityPreference) -> &'label str,
) {
    with_options(capabilities, desktop, label, |options| {
        segmented::preview(ui, id, name, Kind::Text, sample, options);
    });
}

fn with_options<'label, R>(
    capabilities: Capabilities,
    desktop: Density,
    label: impl Fn(DensityPreference) -> &'label str,
    draw: impl FnOnce(&[Segment<'_, DensityPreference>]) -> R,
) -> R {
    use DensityPreference::{Automatic, Comfortable, Compact, Touch};

    let automatic = Automatic.resolve(capabilities, desktop);
    let summary = format!(
        "{} · {}",
        label(Automatic),
        label(DensityPreference::fixed(automatic))
    );
    draw(&[
        Segment::new(Automatic, &summary),
        Segment::new(Compact, label(Compact)),
        Segment::new(Comfortable, label(Comfortable)),
        Segment::new(Touch, label(Touch)),
    ])
}
