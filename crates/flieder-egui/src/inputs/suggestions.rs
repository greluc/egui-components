use egui::accesskit::{AutoComplete, HasPopup};
use egui::text::CCursorRange;
use egui::{
    EventFilter, Id, Key, KeyboardShortcut, Modifiers, Rect, Response, ScrollArea, TextBuffer,
    TextEdit, TextStyle, Ui,
};

use super::suggestion_popup::SuggestionPopup;
use super::{Annotation, EditorTarget, annotation, edit};
use crate::{Action, Field};

/// One translated completion with a host-owned replacement key.
#[derive(Clone, Copy, Debug)]
pub struct Proposition<'a, K> {
    pub(super) key: K,
    pub(super) label: &'a str,
    pub(super) detail: Option<&'a str>,
}

impl<'a, K> Proposition<'a, K> {
    /// Pairs a stable key with a visible description.
    pub const fn new(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            detail: None,
        }
    }

    /// Adds a visible, accessible type or explanation to this option.
    #[must_use]
    pub const fn detail(mut self, text: &'a str) -> Self {
        self.detail = Some(text);
        self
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

/// Native editor interaction and an optional host command.
#[derive(Debug)]
#[non_exhaustive]
#[must_use]
pub struct SuggestionResponse<K> {
    /// Inner editor, with its bounds limited to the viewport.
    pub response: Response,
    /// Selection in Unicode scalar positions clamped to the current text.
    pub selection: Option<CCursorRange>,
    /// Current primary caret in screen points, including when off screen.
    pub caret: Option<Rect>,
    /// A single command for the host to reconcile.
    pub event: Option<Completion<K>>,
}

/// A multiline editor with cursor-anchored, host-supplied suggestions.
#[derive(Clone, Copy)]
#[must_use]
pub struct Suggestions<'a> {
    id: Id,
    label: &'a str,
    height: Option<f32>,
    reveal: bool,
    marks: &'a [Annotation<'a>],
}

impl<'a> Suggestions<'a> {
    /// Uses the same identity across input, translation and query changes.
    pub const fn new(id: Id, label: &'a str) -> Self {
        Self {
            id,
            label,
            height: None,
            reveal: false,
            marks: &[],
        }
    }

    /// Caps the editor viewport in logical points, leaving the label and errors outside it.
    pub const fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.height = Some(height);
        }
        self
    }

    /// Reveals the primary caret, including after a host replacement.
    pub const fn scroll_to_cursor(mut self) -> Self {
        self.reveal = true;
        self
    }

    /// Supplies guarded highlights and translated error spans for this pass.
    pub const fn annotations(mut self, marks: &'a [Annotation<'a>]) -> Self {
        self.marks = marks;
        self
    }

    /// Identifies the editor independently of its popup and label.
    #[must_use]
    pub fn target(self) -> EditorTarget {
        EditorTarget::new(self.id)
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
        self.show_response(ui, text, items, announcement).event
    }

    /// Also returns the native editor response, caret and selection.
    pub fn show_response<K: Copy + Eq + Send + Sync + 'static>(
        self,
        ui: &mut Ui,
        text: &mut String,
        items: &[Proposition<'_, K>],
        announcement: &str,
    ) -> SuggestionResponse<K> {
        let editor = self.target();
        let active = self.id.with("active");
        let saved = ui.data(|d| d.get_temp::<K>(active));
        let mut current = items
            .iter()
            .position(|item| Some(item.key) == saved)
            .unwrap_or_default();
        let focused = ui.is_enabled() && editor.has_focus(ui.ctx());
        let preedit = self.id.with("preedit");
        let mut event = if focused && !edit::composing(ui, editor.id(), preedit) {
            keys(ui, items, &mut current)
        } else {
            None
        };
        let popup = SuggestionPopup {
            id: self.id.with("popup"),
            label: self.label,
            items,
            current,
            announcement,
            previous: saved,
        };
        let mut output = self.field(ui, text, &popup);
        let response = &output.response;

        if response.has_focus()
            && response.enabled()
            && event.is_none()
            && let Some(item) = items.get(current)
        {
            ui.data_mut(|d| d.insert_temp(active, item.key));
            let anchor = output
                .caret
                .filter(|rect| rect.intersects(response.rect))
                .unwrap_or(response.rect);
            if let Some(key) = popup.show(ui, response, anchor) {
                response.request_focus();
                event = Some(Completion::Accept(key));
            }
        } else if saved.is_some() && !response.has_focus() && event.is_none() && response.enabled()
        {
            event = Some(Completion::Dismiss);
        }
        let expanded =
            response.enabled() && response.has_focus() && !items.is_empty() && event.is_none();
        if !response.has_focus() || !response.enabled() {
            ui.data_mut(|data| data.remove::<bool>(preedit));
        }
        if !expanded {
            ui.data_mut(|data| data.remove::<K>(active));
        }
        ui.ctx().accesskit_node_builder(editor.id(), |node| {
            node.set_auto_complete(AutoComplete::List);
            node.set_has_popup(HasPopup::Listbox);
            node.set_expanded(expanded);
            if response.rect.is_positive() {
                node.set_bounds(crate::accesskit_bounds(response.rect));
            }
            if !expanded {
                node.clear_active_descendant();
                node.clear_controls();
            }
        });
        output.event = event;
        output
    }

    fn field<K: Copy + Eq>(
        self,
        ui: &mut Ui,
        text: &mut String,
        popup: &SuggestionPopup<'_, K>,
    ) -> SuggestionResponse<K> {
        let within_popup = popup.owns_pointer(ui) && self.target().has_focus(ui.ctx());
        let mut selection = None;
        let mut caret = None;
        let mut layout = |ui: &Ui, buffer: &dyn TextBuffer, width| {
            let job = annotation::layout(ui, buffer.as_str(), self.marks, width);
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };
        let open = !popup.items.is_empty();
        let mut editor = TextEdit::multiline(text)
            .id(self.target().id())
            .event_filter(EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                tab: open,
                escape: open,
            })
            .desired_width(f32::INFINITY);
        if !self.marks.is_empty() {
            editor = editor.font(TextStyle::Body).layouter(&mut layout);
        }
        let response = Field::new(self.id, self.label, editor).show_validated(ui, |ui, editor| {
            self.viewport(ui, |ui| {
                let output = editor.show(ui);
                selection = output.state.cursor.range(&output.galley);
                caret = selection.map(|range| {
                    output
                        .galley
                        .pos_from_cursor(range.primary)
                        .translate(output.galley_pos.to_vec2())
                });
                if self.reveal
                    && let Some(rect) = caret
                {
                    ui.scroll_to_rect(rect, None);
                }
                let response = output.response.response;
                if within_popup && response.enabled() {
                    response.request_focus();
                } else if popup.previous.is_some() && response.clicked_elsewhere() {
                    response.surrender_focus();
                }
                let errors = annotation::corrections(output.galley.text(), self.marks);
                (response, (!errors.is_empty()).then_some(errors))
            })
        });

        SuggestionResponse {
            response,
            selection,
            caret,
            event: None,
        }
    }

    fn viewport(
        self,
        ui: &mut Ui,
        draw: impl FnOnce(&mut Ui) -> (Response, Option<String>),
    ) -> (Response, Option<String>) {
        if let Some(height) = self.height {
            let area = ScrollArea::vertical()
                .id_salt(self.id)
                .max_height(height)
                .min_scrolled_height(0.0)
                .animated(false)
                .show(ui, draw);
            let (mut response, errors) = area.inner;
            response.rect = response.rect.intersect(area.inner_rect);
            (response, errors)
        } else {
            draw(ui)
        }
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
