use egui::accesskit::Action;
use egui::{AsIdSalt, Event, EventFilter, FocusDirection, Id, Key, Memory, Modifiers, Ui};

use super::{Bar, Item, item};

fn enabled(ui: &Ui) -> bool {
    ui.is_enabled() && ui.memory(|mem| mem.allows_interaction(ui.layer_id()))
}

pub(super) fn take(ui: &Ui, key: Key) -> bool {
    take_with(ui, key, Modifiers::NONE)
}

fn take_with(ui: &Ui, key: Key, required: Modifiers) -> bool {
    ui.input_mut(|input| {
        let before = input.events.len();
        input.events.retain(|event| {
            !matches!(event, Event::Key { key: pressed, pressed: true, modifiers, .. }
                if *pressed == key && *modifiers == required)
        });
        input.events.len() != before
    })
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
            && item
                .access
                .is_some_and(|key| take_with(ui, key, Modifiers::ALT) || (active && take(ui, key)))
    })?;
    Some(item::id(id, item.key))
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Alt {
    #[default]
    Idle,
    Pressed,
}

impl Alt {
    pub(super) fn enters_bar(&mut self, ui: &Ui) -> bool {
        let released = ui.input(|input| {
            if !input.focused || !Self::alone(input.modifiers) {
                *self = Self::Idle;
                return false;
            }
            let mut released = false;
            // Earlier controls may already have consumed an intervening key.
            for event in &input.raw.events {
                released |= self.follow(event);
            }
            released
        });
        take(ui, Key::F10) || released
    }

    fn alone(modifiers: Modifiers) -> bool {
        modifiers.is_none() || modifiers == Modifiers::ALT
    }

    fn follow(&mut self, event: &Event) -> bool {
        if let Event::Key {
            key: Key::AltLeft,
            pressed,
            repeat: false,
            modifiers,
            ..
        } = event
            && Self::alone(*modifiers)
        {
            let released = !pressed && *self == Self::Pressed;
            *self = if *pressed { Self::Pressed } else { Self::Idle };
            return released;
        }
        if matches!(event, Event::ModifiersChanged(modifiers) if !Self::alone(*modifiers))
            || matches!(
                event,
                Event::Key { .. }
                    | Event::Text(_)
                    | Event::Paste(_)
                    | Event::Ime(_)
                    | Event::PointerButton { .. }
                    | Event::MouseWheel { .. }
                    | Event::WindowFocused(false)
            )
        {
            *self = Self::Idle;
        }
        false
    }
}

pub(super) fn focus(ui: &Ui, id: Id) {
    ui.memory_mut(|mem| {
        mem.move_focus(FocusDirection::None);
        mem.request_focus(id);
    });
}

pub(super) fn navigate<K: AsIdSalt + Copy + Eq>(
    ui: &Ui,
    bar: &Bar<'_, K>,
    vertical: bool,
) -> Option<Id> {
    let stops = bar
        .items
        .iter()
        .filter(|item| {
            if vertical {
                bar.menu_eligible(item)
            } else {
                item.enabled
            }
        })
        .map(|entry| item::id(bar.id, entry.key));
    navigate_stops(ui, stops, vertical)
}

pub(super) fn navigate_stops(
    ui: &Ui,
    stops: impl DoubleEndedIterator<Item = Id> + Clone,
    vertical: bool,
) -> Option<Id> {
    if !enabled(ui) {
        return None;
    }
    if let Some(id) = stops
        .clone()
        .find(|&id| ui.input(|input| input.has_accesskit_action_request(id, Action::Focus)))
    {
        focus(ui, id);
    }
    let current = ui.memory(Memory::focused)?;
    let index = stops.clone().position(|id| id == current)?;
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
    let target = if take(ui, forward) {
        stops.cycle().nth(index + 1)
    } else if take(ui, backward) {
        if index == 0 {
            stops.last()
        } else {
            stops.into_iter().nth(index - 1)
        }
    } else if take(ui, Key::Home) {
        stops.into_iter().next()
    } else if take(ui, Key::End) {
        stops.last()
    } else {
        None
    }?;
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
