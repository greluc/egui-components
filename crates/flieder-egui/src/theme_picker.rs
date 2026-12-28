//! Localisable theme selection independent of the display mode.

use egui::{Id, Ui};
use flieder_design::{Message, Rgb, Theme};

use crate::Action;

/// Draws the built-in themes and an optional custom colour in a stable caller-owned scope.
/// The active custom colour takes precedence over a different or absent host suggestion.
pub fn show<'label>(
    ui: &mut Ui,
    id: Id,
    theme: &mut Theme,
    custom: Option<Rgb>,
    label: impl Fn(Message) -> &'label str,
) {
    let extra = if let Theme::Custom(_) = *theme {
        Some(*theme)
    } else {
        custom.map(Theme::Custom)
    };
    let options = Theme::BUILT_INS.into_iter().chain(extra);
    Action::pick(ui, theme, options, |option, selected| {
        Action::toggle(id.with(option.id()), label(option.label()), selected)
    });
}
