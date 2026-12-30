//! A localised size preference independent of the current colour settings.

use egui::{Id, Ui};
use flieder_design::{Capabilities, Density, DensityPreference};

use crate::segmented::{self, Kind, Preview, Segment};

/// Shows the automatic result alongside the fixed choices and returns a new preference.
/// Without confirmed touch, a saved Touch choice displays as Automatic and stays stored.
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
        let selected = selection(saved, capabilities);
        segmented::show(ui, id, name, Kind::Text, selected, options)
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
        let sample = Preview {
            selected: selection(sample.selected, capabilities),
            ..sample
        };
        segmented::preview(ui, id, name, Kind::Text, sample, options);
    });
}

fn selection(saved: DensityPreference, capabilities: Capabilities) -> DensityPreference {
    if saved == DensityPreference::Touch && !capabilities.has_touch() {
        DensityPreference::Automatic
    } else {
        saved
    }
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
    let touch = Segment::new(Touch, label(Touch));
    draw(&[
        Segment::new(Automatic, &summary),
        Segment::new(Compact, label(Compact)),
        Segment::new(Comfortable, label(Comfortable)),
        if capabilities.has_touch() {
            touch
        } else {
            touch.disabled()
        },
    ])
}
