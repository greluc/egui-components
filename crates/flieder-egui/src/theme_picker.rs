//! Localisable theme selection independent of the display mode.

use egui::{AsIdSalt, Id, Ui};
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

/// Chooses a named theme by its stable host key, retaining a missing key until another is chosen.
/// Give each pack a distinct key independent of its colours, label and position.
///
/// # Examples
///
/// ```
/// use egui::{Id, Ui};
/// use flieder_egui::theme_picker;
///
/// fn choose<'pack, 'label>(
///     ui: &mut Ui,
///     selected: &mut &'pack str,
///     installed: &[&'pack str],
///     local_name: impl Fn(&'pack str) -> &'label str,
/// ) {
///     let id = Id::unique("workbench-appearance");
///     theme_picker::show_packs(ui, id, selected, installed.iter().copied(), local_name);
/// }
/// ```
pub fn show_packs<'label, Key: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    id: Id,
    selected: &mut Key,
    packs: impl IntoIterator<Item = Key>,
    label: impl Fn(Key) -> &'label str,
) {
    Action::pick(ui, selected, packs, |key, active| {
        Action::toggle(id.with(key), label(key), active)
    });
}
