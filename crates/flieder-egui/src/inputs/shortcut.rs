use egui::{
    Button, Event, EventFilter, Id, InnerResponse, Key, KeyboardShortcut, Modifiers, RichText, Ui,
};
use flieder_design::ControlRole;

use super::capture::{self, CapturedKey, EscapeKey};
use crate::{Action, ControlLayout, Field};

#[derive(Clone, Copy, Default)]
struct Recording {
    pass: u64,
    pending: Option<CapturedKey>,
    escape: Option<EscapeKey>,
}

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
    side: bool,
    prompt: &'copy str,
    error: Option<&'copy str>,
}

impl<'copy> ShortcutField<'copy> {
    /// Supplies a stable identity, accessible name and recording prompt.
    pub const fn new(id: Id, label: &'copy str, prompt: &'copy str) -> Self {
        Self {
            id,
            label,
            side: false,
            prompt,
            error: None,
        }
    }

    /// Places the caption beside the field when both fit on one line.
    pub const fn side_label(mut self) -> Self {
        self.side = true;
        self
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
        self.show_response(ui, binding, validate).inner
    }

    /// Returns the recording button for host-managed scrolling.
    #[must_use]
    pub fn show_response<T, E>(
        self,
        ui: &mut Ui,
        binding: &str,
        validate: impl FnOnce(KeyboardShortcut) -> Result<T, E>,
    ) -> InnerResponse<Option<ShortcutEvent<T, E>>> {
        self.record(ui, binding, None, |key| {
            validate(KeyboardShortcut::new(key.modifiers, key.logical))
        })
    }

    /// Validates a press only when the matching key is released in this focused field.
    #[must_use]
    pub fn show_on_release<T, E>(
        self,
        ui: &mut Ui,
        binding: &str,
        escape: EscapeKey,
        validate: impl FnOnce(CapturedKey) -> Result<T, E>,
    ) -> Option<ShortcutEvent<T, E>> {
        self.record(ui, binding, Some(escape), validate).inner
    }

    fn record<T, E>(
        self,
        ui: &mut Ui,
        binding: &str,
        escape: Option<EscapeKey>,
        validate: impl FnOnce(CapturedKey) -> Result<T, E>,
    ) -> InnerResponse<Option<ShortcutEvent<T, E>>> {
        let pass = ui.ctx().cumulative_pass_nr();
        let state = ui
            .data_mut(|data| data.remove_temp::<Recording>(self.id))
            .filter(|saved| saved.pass == pass && saved.escape == escape);
        let recording = state.is_some();
        let mut pending = state.and_then(|saved| saved.pending);
        let value = if recording { self.prompt } else { binding };
        let layout = ControlLayout::new(ui, ControlRole::Action);
        let control = Button::new(RichText::new(value).font(layout.font))
            .wrap()
            .min_size(layout.minimum);
        let field = Field::new(self.id, self.label, control)
            .native_frame(ui.visuals().button_frame)
            .with_error(self.error);
        let response = ui.add(if self.side { field.side_label() } else { field });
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
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
        } else if focused
            && !(recording && escape != Some(EscapeKey::Capture) && Action::take_cancel(ui))
        {
            if escape.is_none() && erase(ui) {
                result = Some(ShortcutEvent::Cleared);
            } else if recording
                && !response.clicked_by(egui::PointerButton::Primary)
                && !ui.input(|input| input.key_pressed(Key::Tab))
            {
                let key = if escape.is_some() {
                    CapturedKey::take_release(ui, &mut pending)
                } else {
                    take_combination(ui).map(|key| CapturedKey {
                        logical: key.logical_key,
                        physical: None,
                        modifiers: key.modifiers,
                    })
                };
                keep = key.is_none();
                result = key.map(|key| match validate(key) {
                    Ok(binding) => ShortcutEvent::Recorded(binding),
                    Err(error) => ShortcutEvent::Rejected(error),
                });
            }
        }
        if keep {
            ui.data_mut(|data| {
                data.insert_temp(
                    self.id,
                    Recording {
                        pass: pass + 1,
                        pending,
                        escape,
                    },
                )
            });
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
        InnerResponse {
            inner: result,
            response,
        }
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
        if capture::ignored(*key) {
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
