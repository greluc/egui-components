//! Localisable mode selection with explicit system following.

use egui::{Id, Ui};
use egui_design::{Message, Mode, Preference};

use crate::Action;

/// Draws five keyboard-accessible choices and updates only the caller's preference.
/// The caller provides a stable scope and the translated name of each option.
pub fn show<'label>(
    ui: &mut Ui,
    id: Id,
    preference: &mut Preference,
    label: impl Fn(Message) -> &'label str,
) {
    ui.horizontal_wrapped(|ui| {
        let options = std::iter::once(Preference::System).chain(Mode::ALL.map(Preference::Fixed));
        for option in options {
            let key = Message::for_preference(option);
            let button = Action::toggle(id.with(key.id()), label(key), *preference == option);
            if ui.add(button).clicked() {
                *preference = option;
            }
        }
    });
}
