use egui::{Event, Key, Modifiers, Ui};

/// Treatment of Escape while recording a shortcut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EscapeKey {
    /// Discard the current draft.
    Cancel,
    /// Offer Escape to the host validator.
    Capture,
}

/// How release-based capture treats a second distinct key held with the first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum KeyOverlap {
    /// Keep the first key until its matching release.
    #[default]
    KeepFirst,
    /// End capture immediately without validating or changing the binding.
    Cancel,
}

pub(super) enum Capture {
    Waiting,
    Cancelled,
    Ready(CapturedKey),
}

/// A window key and the modifiers held at the start of its press.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapturedKey {
    /// The key in the active layout.
    pub logical: Key,
    /// The physical key if available from the window.
    pub physical: Option<Key>,
    /// Modifiers at key down.
    pub modifiers: Modifiers,
}

impl CapturedKey {
    fn matches(self, logical: Key, physical: Option<Key>) -> bool {
        match (self.physical, physical) {
            (Some(down), Some(up)) => down == up,
            _ => self.logical == logical,
        }
    }

    pub(super) fn take_release(
        ui: &Ui,
        pending: &mut Option<Self>,
        overlap: KeyOverlap,
    ) -> Capture {
        let mut outcome = Capture::Waiting;
        ui.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key {
                    key,
                    physical_key,
                    pressed,
                    repeat,
                    modifiers,
                } = *event
                else {
                    return true;
                };
                if ignored(key) {
                    return true;
                }
                if matches!(outcome, Capture::Waiting) {
                    let key = Self {
                        logical: key,
                        physical: physical_key,
                        modifiers,
                    };
                    outcome = key.observe(pending, overlap, pressed, repeat);
                }
                false
            });
        });
        outcome
    }

    fn observe(
        self,
        pending: &mut Option<Self>,
        overlap: KeyOverlap,
        pressed: bool,
        repeat: bool,
    ) -> Capture {
        if let Some(first) = *pending {
            let same = first.matches(self.logical, self.physical);
            if !pressed && same {
                return Capture::Ready(first);
            }
            // egui detects repeats by logical key, even for distinct physical keys.
            if pressed
                && !same
                && overlap == KeyOverlap::Cancel
                && (!repeat || self.logical == first.logical)
            {
                return Capture::Cancelled;
            }
        } else if pressed && !repeat {
            *pending = Some(self);
        }
        Capture::Waiting
    }
}

pub(super) const fn ignored(key: Key) -> bool {
    matches!(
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
    )
}
