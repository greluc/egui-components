use egui::{Button, Event, EventFilter, Id, Key, KeyboardShortcut, Modifiers, RichText, Ui};
use flieder_design::ControlRole;

use crate::{Action, ControlLayout, Field};

/// A decision about a binding owned and validated by the application.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ShortcutEvent<T, E> {
    /// The host accepted the captured combination.
    Recorded(T),
    /// The user explicitly removed the binding.
    Cleared,
    /// The host rejected the combination.
    Rejected(E),
}

/// A button that records a single shortcut after explicit activation.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ShortcutField<'copy> {
    id: Id,
    label: &'copy str,
    prompt: &'copy str,
    error: Option<&'copy str>,
}

impl<'copy> ShortcutField<'copy> {
    /// Supplies a stable identity, accessible name and recording prompt.
    pub const fn new(id: Id, label: &'copy str, prompt: &'copy str) -> Self {
        Self {
            id,
            label,
            prompt,
            error: None,
        }
    }

    /// Describes a rejected binding on the field and below it.
    pub const fn with_error(mut self, error: Option<&'copy str>) -> Self {
        self.error = error;
        self
    }

    /// Shows the host's current binding and validates the next deliberate combination.
    /// Draw before dispatching application shortcuts so the field can consume the input.
    #[must_use]
    pub fn show<T, E>(
        self,
        ui: &mut Ui,
        binding: &str,
        validate: impl FnOnce(KeyboardShortcut) -> Result<T, E>,
    ) -> Option<ShortcutEvent<T, E>> {
        let pass = ui.ctx().cumulative_pass_nr();
        let recording = ui.data(|data| data.get_temp::<u64>(self.id)) == Some(pass);
        let value = if recording { self.prompt } else { binding };
        let layout = ControlLayout::new(ui, ControlRole::Action);
        let control = Button::new(RichText::new(value).font(layout.font))
            .wrap()
            .min_size(layout.minimum);
        let response = ui.add(Field::new(self.id, self.label, control).with_error(self.error));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.clear_label();
            node.set_value(value);
        });
        let enabled = response.enabled()
            && ui.input(|input| input.focused)
            && ui.memory(|mem| mem.allows_interaction(response.layer_id));
        let activated = enabled && !recording && response.clicked();
        let focused = enabled && response.has_focus();
        let mut keep = activated;
        let mut result = None;
        if activated {
            response.request_focus();
        } else if focused && !(recording && Action::take_cancel(ui)) {
            if erase(ui) {
                result = Some(ShortcutEvent::Cleared);
            } else if recording {
                if let Some(keys) = take_combination(ui) {
                    result = Some(match validate(keys) {
                        Ok(binding) => ShortcutEvent::Recorded(binding),
                        Err(error) => ShortcutEvent::Rejected(error),
                    });
                } else {
                    keep = !ui.input(|input| input.key_pressed(Key::Tab));
                }
            }
        }
        if keep {
            ui.data_mut(|data| data.insert_temp(self.id, pass + 1));
        }
        if keep != recording {
            ui.ctx().request_repaint();
        }
        if response.has_focus() {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    response.id,
                    EventFilter {
                        vertical_arrows: keep,
                        horizontal_arrows: keep,
                        escape: keep,
                        tab: false,
                    },
                );
            });
        }
        result
    }
}

fn erase(ui: &Ui) -> bool {
    [Key::Backspace, Key::Delete]
        .into_iter()
        .any(|key| Action::take_shortcut(ui, KeyboardShortcut::new(Modifiers::NONE, key)))
}

fn take_combination(ui: &Ui) -> Option<KeyboardShortcut> {
    ui.input_mut(|input| {
        let (index, keys) = input
            .events
            .iter()
            .enumerate()
            .find_map(|(index, event)| combination(event).map(|keys| (index, keys)))?;
        input.events.remove(index);
        Some(keys)
    })
}

const fn combination(event: &Event) -> Option<KeyboardShortcut> {
    if let Event::Key {
        key,
        pressed: true,
        repeat: false,
        modifiers,
        ..
    } = event
    {
        if matches!(
            key,
            Key::Tab
                | Key::ControlLeft
                | Key::ControlRight
                | Key::SuperLeft
                | Key::SuperRight
                | Key::ShiftLeft
                | Key::ShiftRight
                | Key::AltLeft
                | Key::AltRight
        ) {
            return None;
        }
        return Some(KeyboardShortcut::new(*modifiers, *key));
    }
    let key = if matches!(event, Event::Copy) {
        Key::C
    } else if matches!(event, Event::Cut) {
        Key::X
    } else if matches!(event, Event::Paste(_)) {
        Key::V
    } else {
        return None;
    };
    Some(KeyboardShortcut::new(Modifiers::COMMAND, key))
}
