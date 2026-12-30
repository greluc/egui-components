use egui::{
    Button, Event, EventFilter, Id, InnerResponse, Key, KeyboardShortcut, Modifiers, RichText, Ui,
};
use flieder_design::ControlRole;

use super::capture::{self, Capture, CapturedKey, EscapeKey, KeyOverlap};
use crate::{Action, ControlLayout, Field, LabelPosition};

#[derive(Clone, Copy, Default)]
struct Recording {
    pass: u64,
    overlap: KeyOverlap,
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
    position: LabelPosition,
    overlap: KeyOverlap,
    prompt: &'copy str,
    error: Option<&'copy str>,
}

impl<'copy> ShortcutField<'copy> {
    /// Supplies a stable identity, accessible name and recording prompt.
    pub const fn new(id: Id, label: &'copy str, prompt: &'copy str) -> Self {
        Self {
            id,
            label,
            position: LabelPosition::Above,
            overlap: KeyOverlap::KeepFirst,
            prompt,
            error: None,
        }
    }

    /// Sets how [`Self::show_on_release`] handles overlapping keys.
    /// The default keeps the first key. Cancellation leaves the confirmed value unchanged.
    ///
    /// ```
    /// use flieder_egui::inputs::{CapturedKey, EscapeKey, KeyOverlap, ShortcutEvent, ShortcutField};
    ///
    /// fn binding(ui: &mut egui::Ui, value: &str) -> Option<ShortcutEvent<CapturedKey, ()>> {
    ///     ShortcutField::new(egui::Id::unique("binding"), "Binding", "Listening")
    ///         .overlap(KeyOverlap::Cancel)
    ///         .show_on_release(ui, value, EscapeKey::Capture, Ok)
    /// }
    /// ```
    pub const fn overlap(mut self, policy: KeyOverlap) -> Self {
        self.overlap = policy;
        self
    }

    /// Places the caption beside the field when both fit on one line.
    pub const fn side_label(self) -> Self {
        self.label_position(LabelPosition::Beside)
    }

    /// Shares a caption layout with other controls in the same form.
    pub const fn label_position(mut self, position: LabelPosition) -> Self {
        self.position = position;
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

    fn button(self, ui: &mut Ui, value: &str) -> egui::Response {
        let layout = ControlLayout::new(ui, ControlRole::Action);
        let control = Button::new(RichText::new(value).font(layout.font))
            .wrap()
            .min_size(layout.minimum);
        let field = Field::new(self.id, self.label, control)
            .native_frame(ui.visuals().button_frame)
            .with_error(self.error);
        ui.add(field.label_position(self.position))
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
            .filter(|saved| {
                saved.pass == pass
                    && saved.escape == escape
                    && (escape.is_none() || saved.overlap == self.overlap)
            });
        let recording = state.is_some();
        let mut pending = state.and_then(|saved| saved.pending);
        let value = if recording { self.prompt } else { binding };
        let response = self.button(ui, value);
        let enabled = response.enabled()
            && ui.input(|input| input.focused)
            && ui.memory(|mem| mem.allows_interaction(response.layer_id));
        let strict = escape.is_some() && self.overlap == KeyOverlap::Cancel;
        let activated = enabled
            && !recording
            && response.clicked()
            && !(strict && response.has_focus() && repeated_activation(ui));
        let focused = enabled && response.has_focus();
        let mut keep = activated;
        let mut result = None;
        if activated {
            response.request_focus();
            ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Enter);
                if strict {
                    input.consume_key(Modifiers::NONE, Key::Space);
                }
            });
        } else if focused
            && !(recording && escape != Some(EscapeKey::Capture) && Action::take_cancel(ui))
        {
            if escape.is_none() && erase(ui) {
                result = Some(ShortcutEvent::Cleared);
            } else if recording
                && !response.clicked_by(egui::PointerButton::Primary)
                && !ui.input(|input| input.key_pressed(Key::Tab))
            {
                let capture = if escape.is_some() {
                    CapturedKey::take_release(ui, &mut pending, self.overlap)
                } else {
                    take_combination(ui).map_or(Capture::Waiting, |key| {
                        Capture::Ready(CapturedKey {
                            logical: key.logical_key,
                            physical: None,
                            modifiers: key.modifiers,
                        })
                    })
                };
                keep = matches!(capture, Capture::Waiting);
                if let Capture::Ready(key) = capture {
                    result = Some(match validate(key) {
                        Ok(binding) => ShortcutEvent::Recorded(binding),
                        Err(error) => ShortcutEvent::Rejected(error),
                    });
                }
            }
        }
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.clear_label();
            node.set_value(if strict && !keep { binding } else { value });
        });
        if keep {
            ui.data_mut(|data| {
                data.insert_temp(
                    self.id,
                    Recording {
                        pass: pass + 1,
                        overlap: self.overlap,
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

fn repeated_activation(ui: &Ui) -> bool {
    ui.input_mut(|input| {
        let mut repeated = false;
        let mut fresh = false;
        input.events.retain(|event| {
            if let Event::Key {
                key: Key::Enter | Key::Space,
                repeat,
                pressed: true,
                ..
            } = event
            {
                repeated |= *repeat;
                fresh |= !*repeat;
                return !*repeat;
            }
            true
        });
        repeated && !fresh
    })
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
