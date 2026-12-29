//! Localisable theme selection independent of the display mode.

use std::collections::HashSet;
use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::hash::Hash;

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

/// The conflicting key of two installed packs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct DuplicatePack<K> {
    /// The first key found more than once.
    pub key: K,
}

impl<K: Debug> Display for DuplicatePack<K> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Duplicate theme pack ID {:?}", self.key)
    }
}

impl<K: Debug> Error for DuplicatePack<K> {}

/// Checks the identity of each pack before replacing a live catalogue.
///
/// # Errors
/// Returns the repeated key, independent of translated names or colours.
pub fn validate_packs<K: Copy + Eq + Hash>(packs: &[K]) -> Result<(), DuplicatePack<K>> {
    let mut keys = HashSet::with_capacity(packs.len());
    for &key in packs {
        if !keys.insert(key) {
            return Err(DuplicatePack { key });
        }
    }
    Ok(())
}

/// Draws a dynamically assembled pack picker after checking every key.
/// For a stable catalogue call [`validate_packs`] once on load and draw with [`show_packs`].
///
/// # Errors
/// A duplicate key leaves the selection and UI unchanged.
pub fn try_show_packs<'label, K: Copy + Eq + Hash + AsIdSalt>(
    ui: &mut Ui,
    id: Id,
    selected: &mut K,
    packs: &[K],
    label: impl Fn(K) -> &'label str,
) -> Result<(), DuplicatePack<K>> {
    validate_packs(packs)?;
    show_packs(ui, id, selected, packs.iter().copied(), label);
    Ok(())
}
