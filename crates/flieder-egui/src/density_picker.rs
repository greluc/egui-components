//! A localised size preference independent of the current colour settings.

use egui::{Id, Ui};
use flieder_design::{Capabilities, Density, DensityPreference};

use crate::segmented::{self, Kind, Segment};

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
    use DensityPreference::{Automatic, Comfortable, Compact, Touch};

    let automatic = Automatic.resolve(capabilities, desktop);
    let summary = format!(
        "{} · {}",
        label(Automatic),
        label(DensityPreference::fixed(automatic))
    );
    segmented::show(
        ui,
        id,
        name,
        Kind::Text,
        saved,
        &[
            Segment::new(Automatic, &summary),
            Segment::new(Compact, label(Compact)),
            Segment::new(Comfortable, label(Comfortable)),
            Segment::new(Touch, label(Touch)),
        ],
    )
}
