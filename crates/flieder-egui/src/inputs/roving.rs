use egui::accesskit::{Action, Role};
use egui::{AsIdSalt, Event, EventFilter, Id, Key, Memory, Modifiers, Ui};

use super::{Choice, Choices};

#[derive(Clone, Default)]
struct Prefix {
    text: String,
    last_input: f64,
}

impl Prefix {
    fn find<K>(
        &mut self,
        items: &[Choice<'_, K>],
        current: usize,
        input: &str,
        time: f64,
    ) -> Option<usize> {
        const PAUSE_SECONDS: f64 = 1.0;
        if time - self.last_input > PAUSE_SECONDS {
            self.text.clear();
        }
        if input.is_empty() || (self.text.is_empty() && input.trim().is_empty()) {
            return None;
        }
        self.last_input = time;
        self.text.extend(input.chars().flat_map(char::to_lowercase));
        let length = self.text.chars().count();
        let start = current + usize::from(length == 1);
        let mut order = (start..items.len()).chain(0..start);
        order.find(|&index| {
            items.get(index).is_some_and(|item| {
                item.enabled
                    && item
                        .label
                        .chars()
                        .flat_map(char::to_lowercase)
                        .take(length)
                        .eq(self.text.chars())
            })
        })
    }
}

pub(super) fn reset(ui: &Ui, id: Id) {
    ui.data_mut(|data| data.remove::<Prefix>(id));
}

fn move_focus<K>(items: &[Choice<'_, K>], index: &mut usize, role: Role, key: Key) -> bool {
    if matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
    ) {
        let step = if matches!(key, Key::ArrowUp | Key::ArrowLeft) {
            items.len() - 1
        } else {
            1
        };
        for _ in 0..items.len() {
            *index = (*index + step) % items.len();
            if items.get(*index).is_some_and(|item| item.enabled) {
                break;
            }
        }
        return true;
    }
    if !matches!(role, Role::ListBoxOption | Role::Tab) {
        return false;
    }
    if key == Key::Home {
        *index = items.iter().position(|item| item.enabled).unwrap_or(*index);
    } else if key == Key::End {
        *index = items
            .iter()
            .rposition(|item| item.enabled)
            .unwrap_or(*index);
    } else {
        return role == Role::ListBoxOption && key == Key::Space;
    }
    true
}

pub(super) fn current<'items, K: Copy + Eq + AsIdSalt>(
    ui: &Ui,
    group: &Choices<'items, K>,
    selected: Option<K>,
    role: Role,
) -> Option<&'items Choice<'items, K>> {
    let focused = ui.memory(Memory::focused);
    let items = group.items;
    if role == Role::ListBoxOption
        && ui.is_enabled()
        && let Some(item) = items.iter().find(|item| {
            item.enabled
                && ui.input(|input| {
                    input.has_accesskit_action_request(group.id.with(item.key), Action::Focus)
                })
        })
    {
        return Some(item);
    }
    let active = items
        .iter()
        .position(|item| item.enabled && Some(group.id.with(item.key)) == focused);
    let Some(mut index) = active else {
        return items
            .iter()
            .find(|item| item.enabled && Some(item.key) == selected)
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
    let mut typed = String::new();
    let time = ui.input_mut(|input| {
        input.events.retain(|event| {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
                && *modifiers == Modifiers::NONE
            {
                return !move_focus(items, &mut index, role, *key);
            }
            if role == Role::ListBoxOption
                && let Event::Text(text) = event
            {
                typed.push_str(text);
                return false;
            }
            true
        });
        input.time
    });
    if !typed.is_empty()
        && let Some(next) = ui.data_mut(|data| {
            data.get_temp_mut_or_default::<Prefix>(group.id)
                .find(items, index, &typed, time)
        })
    {
        index = next;
    }
    let next = items.get(index)?;
    let target = group.id.with(next.key);
    if previous != target {
        ui.memory_mut(|mem| mem.request_focus(target));
    }
    Some(next)
}
