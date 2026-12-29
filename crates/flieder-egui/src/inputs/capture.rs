use egui::{Event, Key, Modifiers, Ui};

/// Treatment of Escape while recording a shortcut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EscapeKey {
    /// Discard the current draft.
    Cancel,
    /// Offer Escape to the host validator.
    Capture,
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

    pub(super) fn take_release(ui: &Ui, pending: &mut Option<Self>) -> Option<Self> {
        let mut captured = None;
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
                if captured.is_none() {
                    if pressed && !repeat && pending.is_none() {
                        *pending = Some(Self {
                            logical: key,
                            physical: physical_key,
                            modifiers,
                        });
                    } else if !pressed
                        && pending.is_some_and(|down| down.matches(key, physical_key))
                    {
                        captured = pending.take();
                    }
                }
                false
            });
        });
        captured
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
