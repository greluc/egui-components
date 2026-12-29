use egui::accesskit::Role;
use egui::{AsIdSalt, Event, EventFilter, Key, Memory, Modifiers, Ui};

use super::{Choice, Choices};

pub(super) fn current<'items, K: Copy + Eq + AsIdSalt>(
    ui: &Ui,
    group: &Choices<'items, K>,
    selected: K,
    role: Role,
) -> Option<&'items Choice<'items, K>> {
    let focused = ui.memory(Memory::focused);
    let items = group.items;
    let active = items
        .iter()
        .position(|item| item.enabled && Some(group.id.with(item.key)) == focused);
    let Some(mut index) = active else {
        return items
            .iter()
            .find(|item| item.enabled && item.key == selected)
            .or_else(|| items.iter().find(|item| item.enabled))
            .or_else(|| items.first());
    };
    if !ui.is_enabled() {
        return items.get(index);
    }
    let previous = focused?;
    ui.memory_mut(|mem| {
        mem.set_focus_lock_filter(
            previous,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..EventFilter::default()
            },
        );
    });
    ui.input_mut(|input| {
        input.events.retain(|event| {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
                && *modifiers == Modifiers::NONE
                && matches!(
                    key,
                    Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
                )
            {
                let step = if matches!(key, Key::ArrowUp | Key::ArrowLeft) {
                    items.len() - 1
                } else {
                    1
                };
                for _ in 0..items.len() {
                    index = (index + step) % items.len();
                    if items.get(index).is_some_and(|item| item.enabled) {
                        break;
                    }
                }
                return false;
            }
            if role == Role::ListBoxOption
                && let Event::Text(text) = event
                && !text.trim().is_empty()
            {
                let prefix = text.to_lowercase();
                if let Some(next) = items
                    .iter()
                    .position(|item| item.enabled && item.label.to_lowercase().starts_with(&prefix))
                {
                    index = next;
                }
                return false;
            }
            true
        });
    });
    let next = items.get(index)?;
    let target = group.id.with(next.key);
    if previous != target {
        ui.memory_mut(|mem| mem.request_focus(target));
    }
    Some(next)
}
