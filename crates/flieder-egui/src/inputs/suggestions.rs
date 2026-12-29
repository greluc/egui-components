use super::edit;
use crate::{Action, Field, ViewTheme, status};
use egui::{
    Id, Key, KeyboardShortcut, Modifiers, Popup, ScrollArea, TextEdit, Ui, UiBuilder, UiKind,
    accesskit::Role,
};

/// One translated completion with a host-owned replacement key.
#[derive(Clone, Copy, Debug)]
pub struct Proposition<'a, K> {
    key: K,
    label: &'a str,
}
impl<'a, K> Proposition<'a, K> {
    /// Pairs a stable key with a visible description.
    pub const fn new(key: K, label: &'a str) -> Self {
        Self { key, label }
    }
}
/// A single request for the host to handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion<K> {
    /// Apply the replacement and refresh the list.
    Accept(K),
    /// Close suggestions without closing the editor.
    Dismiss,
    /// Execute the editor's command.
    Submit,
}

/// A multiline editor with cursor-anchored, host-supplied suggestions.
#[derive(Clone, Copy)]
#[must_use]
pub struct Suggestions<'a> {
    id: Id,
    label: &'a str,
}

impl<'a> Suggestions<'a> {
    /// Uses the same identity across input, translation and query changes.
    pub const fn new(id: Id, label: &'a str) -> Self {
        Self { id, label }
    }

    /// Enter or Tab accepts an option, Escape dismisses, command-Enter submits.
    /// Empty the list after dismissal. The host owns the replacement span.
    pub fn show<K: Copy + Eq + Send + Sync + 'static>(
        self,
        ui: &mut Ui,
        text: &mut String,
        items: &[Proposition<'_, K>],
        announcement: &str,
    ) -> Option<Completion<K>> {
        let editor = self.id.with("editor");
        let active = self.id.with("active");
        let saved = ui.data(|d| d.get_temp::<K>(active));
        let mut current = items
            .iter()
            .position(|item| Some(item.key) == saved)
            .unwrap_or_default();
        let mut event = None;
        if ui.is_enabled()
            && ui.memory(|m| m.has_focus(editor))
            && !edit::composing(ui, editor, self.id.with("preedit"))
        {
            event = keys(ui, items, &mut current);
        }
        let mut anchor = None;
        let field = Field::new(self.id, self.label, |ui: &mut Ui| {
            let output = TextEdit::multiline(text)
                .id(editor)
                .event_filter(egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    tab: !items.is_empty(),
                    escape: !items.is_empty(),
                })
                .desired_width(f32::INFINITY)
                .show(ui);
            anchor = output.cursor_range.map(|range| {
                output
                    .galley
                    .pos_from_cursor(range.primary)
                    .translate(output.galley_pos.to_vec2())
            });
            output.response.response
        });
        let response = ui.add(field);
        if response.has_focus() && !items.is_empty() && event.is_none() {
            let popup = self.id.with("popup");
            let selected = items.get(current)?;
            ui.data_mut(|d| d.insert_temp(active, selected.key));
            let caret = anchor.unwrap_or(response.rect).intersect(response.rect);
            let style = ui.style().clone();
            Popup::from_response(&response)
                .id(popup)
                .open(true)
                .anchor(caret)
                .info(ViewTheme::detached_info(ui, UiKind::Popup))
                .style(move |s: &mut egui::Style| s.clone_from(&style))
                .accessible_name(self.label)
                .show(|ui| {
                    status::show(ui, popup.with("count"), announcement);
                    ScrollArea::vertical()
                        .max_height(ui.ctx().content_rect().height() * 0.4)
                        .show(ui, |ui| {
                            let list = ui.scope_builder(
                                UiBuilder::new()
                                    .scope_id(popup.with("options"))
                                    .accessibility_role(Role::ListBox)
                                    .accessibility_label(self.label),
                                |ui| {
                                    for (index, item) in items.iter().enumerate() {
                                        let option =
                                            ui.selectable_label(index == current, item.label);
                                        ui.ctx().accesskit_node_builder(option.id, |node| {
                                            node.set_role(Role::ListBoxOption);
                                        });
                                        if index == current {
                                            ui.ctx().accesskit_node_builder(editor, |node| {
                                                node.set_active_descendant(
                                                    option.id.accesskit_id(),
                                                );
                                            });
                                            option.scroll_to_me(None);
                                        }
                                        if option.clicked() {
                                            response.request_focus();
                                            event = Some(Completion::Accept(item.key));
                                        }
                                    }
                                },
                            );
                            ui.ctx().accesskit_node_builder(editor, |node| {
                                node.push_controlled(list.response.id.accesskit_id());
                            });
                        });
                });
        } else {
            ui.data_mut(|data| data.remove::<K>(active));
        }
        event
    }
}
fn keys<K: Copy>(
    ui: &Ui,
    items: &[Proposition<'_, K>],
    index: &mut usize,
) -> Option<Completion<K>> {
    if Action::take_shortcut(ui, KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter)) {
        return Some(Completion::Submit);
    }
    let option = items.get(*index)?;
    if Action::take_escape(ui) {
        return Some(Completion::Dismiss);
    }
    let take = |key| Action::take_shortcut(ui, KeyboardShortcut::new(Modifiers::NONE, key));
    if take(Key::Enter) || take(Key::Tab) {
        return Some(Completion::Accept(option.key));
    }
    if take(Key::ArrowDown) {
        *index = (*index + 1) % items.len();
    }
    if take(Key::ArrowUp) {
        *index = (*index + items.len() - 1) % items.len();
    }
    None
}
