use egui::accesskit::Action;
use egui::{AsIdSalt, EventFilter, FocusDirection, Id, Key, Memory, Modifiers, Ui};

use super::{Item, item};

fn enabled(ui: &Ui) -> bool {
    ui.is_enabled() && ui.memory(|mem| mem.allows_interaction(ui.layer_id()))
}

pub(super) fn take(ui: &Ui, key: Key) -> bool {
    ui.input_mut(|input| input.events.iter().any(|event| matches!(event,
        egui::Event::Key { key: pressed, pressed: true, modifiers, .. } if *pressed == key && modifiers.is_none()
    )) && input.consume_key(Modifiers::NONE, key))
}

pub(super) fn access<K: Copy + AsIdSalt>(ui: &Ui, id: Id, items: &[Item<'_, K>]) -> Option<Id> {
    if !enabled(ui) {
        return None;
    }
    let active = ui.memory(|mem| {
        items
            .iter()
            .any(|item| mem.has_focus(item::id(id, item.key)))
    });
    let item = items.iter().find(|item| {
        item.enabled
            && item.access.is_some_and(|key| {
                ui.input_mut(|input| {
                    input.consume_key(Modifiers::ALT, key)
                        || (active && input.consume_key(Modifiers::NONE, key))
                })
            })
    })?;
    Some(item::id(id, item.key))
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Alt {
    #[default]
    Idle,
    Pressed,
    Chord,
}

impl Alt {
    pub(super) fn enters_bar(&mut self, ui: &Ui) -> bool {
        ui.input(|input| {
            let mut released = false;
            let mut explicit = false;
            for event in &input.events {
                if let egui::Event::Key {
                    key: Key::AltLeft | Key::AltRight,
                    pressed,
                    modifiers,
                    ..
                } = event
                {
                    explicit = true;
                    if *pressed && !modifiers.ctrl && !modifiers.command {
                        *self = Self::Pressed;
                    } else {
                        released = *self == Self::Pressed;
                        *self = Self::Idle;
                    }
                } else if matches!(
                    event,
                    egui::Event::Key { .. } | egui::Event::PointerButton { .. }
                ) && (input.modifiers.alt || *self == Self::Pressed)
                {
                    *self = Self::Chord;
                }
            }
            if !explicit {
                if input.modifiers == Modifiers::ALT && *self == Self::Idle {
                    *self = Self::Pressed;
                } else if !input.modifiers.alt {
                    released = *self == Self::Pressed && input.modifiers.is_none();
                    *self = Self::Idle;
                }
            }
            released
        }) || take(ui, Key::F10)
    }
}

pub(super) fn focus(ui: &Ui, id: Id) {
    ui.memory_mut(|mem| {
        mem.move_focus(FocusDirection::None);
        mem.request_focus(id);
    });
}

pub(super) fn navigate<K: AsIdSalt + Copy>(
    ui: &Ui,
    id: Id,
    items: &[Item<'_, K>],
    vertical: bool,
) -> Option<Id> {
    if !enabled(ui) {
        return None;
    }
    if let Some(item) = items.iter().find(|item| {
        item.enabled
            && ui.input(|input| {
                input.has_accesskit_action_request(item::id(id, item.key), Action::Focus)
            })
    }) {
        focus(ui, item::id(id, item.key));
    }
    let current = ui.memory(Memory::focused)?;
    let index = items
        .iter()
        .position(|item| item.enabled && item::id(id, item.key) == current)?;
    ui.memory_mut(|mem| {
        mem.set_focus_lock_filter(
            current,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
                tab: false,
            },
        );
    });
    let (forward, backward) = if vertical {
        (Key::ArrowDown, Key::ArrowUp)
    } else {
        (Key::ArrowRight, Key::ArrowLeft)
    };
    let enabled = |item: &Item<'_, K>| item.enabled;
    let next = if take(ui, forward) {
        neighbour(items, index, true, enabled)
    } else if take(ui, backward) {
        neighbour(items, index, false, enabled)
    } else if take(ui, Key::Home) {
        items.iter().find(|i| i.enabled)
    } else if take(ui, Key::End) {
        items.iter().rev().find(|i| i.enabled)
    } else {
        None
    }?;
    let target = item::id(id, next.key);
    focus(ui, target);
    Some(target)
}

pub(super) fn neighbour<'a, 'b, K>(
    items: &'a [Item<'b, K>],
    index: usize,
    forward: bool,
    eligible: impl Fn(&Item<'b, K>) -> bool,
) -> Option<&'a Item<'b, K>> {
    if forward {
        items
            .iter()
            .cycle()
            .skip(index + 1)
            .take(items.len())
            .find(|item| eligible(item))
    } else {
        items
            .iter()
            .rev()
            .cycle()
            .skip(items.len() - index)
            .take(items.len())
            .find(|item| eligible(item))
    }
}
