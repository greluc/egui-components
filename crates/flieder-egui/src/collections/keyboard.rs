use egui::accesskit::Action;
use egui::{AsIdSalt, Event, EventFilter, Key, Modifiers, Ui};

use super::collection::{Changes, Kind};
use super::{Collection, IndexedFrame, Request, Selection, Sort};

#[derive(Clone, Debug, Default)]
pub(super) struct Search {
    text: String,
    time: f64,
}

pub(super) fn handle<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
    ui: &Ui,
    view: &Collection<'_>,
    frame: &mut IndexedFrame<'_, K>,
    changes: &mut Changes<K>,
    text: &mut impl FnMut(K, usize) -> T,
) {
    if !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
        return;
    }
    let focused = ui.memory(|memory| memory.has_focus(view.id));
    if view.menu && frame.state.header.is_none() && frame.current().is_some() {
        ui.ctx()
            .accesskit_node_builder(view.id, |node| node.add_action(Action::ShowContextMenu));
        changes.keyboard_menu = ui.input_mut(|input| {
            input.has_accesskit_action_request(view.id, Action::ShowContextMenu)
                || focused
                    && (input.consume_key(Modifiers::NONE, Key::Menu)
                        || input.consume_key(Modifiers::SHIFT, Key::F10))
        });
        frame.state.viewport.reveal |= changes.keyboard_menu;
    }
    if !focused {
        return;
    }
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            view.id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..EventFilter::default()
            },
        );
    });
    let can_remove = view.removable
        && frame.state.selection != Selection::None
        && frame.state.header.is_none()
        && frame.current().is_some();
    let events = ui.input_mut(|input| {
        input
            .events
            .extract_if(.., |event| {
                (can_remove
                    && matches!(event, Event::Key {
                    key: Key::Delete | Key::Backspace, pressed: true, repeat: false, modifiers, ..
                } if modifiers.is_none()))
                    || matches!(event, Event::Text(input) if !input.trim().is_empty())
                    || matches!(
                        event,
                        Event::Key {
                            pressed: true,
                            key: Key::ArrowUp
                                | Key::ArrowDown
                                | Key::ArrowLeft
                                | Key::ArrowRight
                                | Key::Home
                                | Key::End
                                | Key::PageUp
                                | Key::PageDown
                                | Key::Space
                                | Key::Enter,
                            ..
                        }
                    )
            })
            .collect::<Vec<_>>()
    });
    for event in events {
        let prior = frame.current();
        let was_header = frame.state.header.is_some();
        let count = changes.requests.len();
        if let Event::Key { key, modifiers, .. } = event {
            navigate(view, frame, changes, key, modifiers);
        } else if let Event::Text(input) = event {
            search(frame, text, &input, ui.input(|input| input.time));
        }
        if changes.requests.len() == count
            && frame.state.header.is_none()
            && let Some(key) = frame.current()
            && (was_header || prior != Some(key))
        {
            changes.requests.push(Request::Focus(key));
        }
    }
}

fn navigate<K: Copy + Eq + AsIdSalt>(
    view: &Collection<'_>,
    frame: &mut IndexedFrame<'_, K>,
    changes: &mut Changes<K>,
    key: Key,
    modifiers: Modifiers,
) {
    let index = frame.state.index;
    if view.cells && matches!(key, Key::ArrowLeft | Key::ArrowRight) {
        if modifiers.is_none() {
            frame.state.column = if key == Key::ArrowLeft {
                frame.state.column.saturating_sub(1)
            } else {
                (frame.state.column + 1).min(view.columns.len().saturating_sub(1))
            };
            if frame.state.header.is_some() {
                frame.state.header = Some(frame.state.column);
            }
            frame.state.viewport.reveal = true;
        }
        return;
    }
    if let Some(column) = frame.state.header {
        if matches!(key, Key::ArrowLeft | Key::ArrowRight) {
            let mut headings = view.headings();
            let next = if key == Key::ArrowLeft {
                headings.rfind(|&c| c < column)
            } else {
                headings.find(|&c| c > column)
            };
            frame.state.header = next.or(Some(column));
        } else if matches!(key, Key::Enter | Key::Space)
            && view
                .columns
                .get(column)
                .is_some_and(|heading| heading.sorted.is_some())
        {
            changes.sort = Some(Sort::next(column, frame.state.sort));
        } else if key == Key::ArrowDown && frame.current().is_some() {
            frame.move_to(index);
        }
        return;
    }
    let next = if key == Key::ArrowUp {
        if index == 0 && !modifiers.shift {
            frame.state.header = if view.cells {
                view.columns
                    .get(frame.state.column)
                    .map(|_| frame.state.column)
            } else {
                view.headings().next()
            };
            return;
        }
        index.saturating_sub(1)
    } else if key == Key::ArrowDown {
        index + 1
    } else if key == Key::Home {
        0
    } else if key == Key::End {
        frame.rows().len().saturating_sub(1)
    } else if key == Key::PageUp {
        index.saturating_sub(frame.state.viewport.page())
    } else if key == Key::PageDown {
        index.saturating_add(frame.state.viewport.page())
    } else {
        if key == Key::Space {
            frame.choose(index, modifiers, changes);
        } else if matches!(key, Key::Delete | Key::Backspace) {
            changes.requests.push(Request::Remove);
        } else if key == Key::Enter {
            changes.opened = frame.current();
        } else if view.kind == Kind::Tree {
            disclose(frame, key == Key::ArrowRight);
        }
        return;
    };
    if modifiers.shift && frame.state.selection == Selection::Multiple {
        frame.choose(next, modifiers, changes);
    } else {
        frame.move_to(next);
    }
}

fn disclose<K: Copy + Eq + AsIdSalt>(frame: &mut IndexedFrame<'_, K>, right: bool) {
    let Some(row) = frame.rows().get(frame.state.index) else {
        return;
    };
    if row.branch && right != frame.state.is_expanded(row.key) {
        frame.state.set_expanded(row.key, right);
    } else if right && row.branch {
        frame.move_to(frame.state.index + 1);
    } else if !right && let Some(parent) = row.parent {
        frame.focus(parent);
    }
}

fn search<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
    frame: &mut IndexedFrame<'_, K>,
    text: &mut impl FnMut(K, usize) -> T,
    input: &str,
    time: f64,
) {
    const PREFIX_TIMEOUT_SECONDS: f64 = 0.75;
    if time - frame.state.search.time > PREFIX_TIMEOUT_SECONDS {
        frame.state.search.text.clear();
    }
    let start = frame.state.index + usize::from(frame.state.search.text.is_empty());
    frame.state.search.time = time;
    frame
        .state
        .search
        .text
        .extend(input.chars().flat_map(char::to_lowercase));
    let count = frame.rows().len();
    let mut indices = (start..count).chain(0..start.min(count));
    if let Some(index) = indices.find(|&i| {
        frame.rows().get(i).is_some_and(|row| {
            text(row.key, frame.state.column)
                .as_ref()
                .to_lowercase()
                .starts_with(&frame.state.search.text)
        })
    }) {
        frame.move_to(index);
    }
}
