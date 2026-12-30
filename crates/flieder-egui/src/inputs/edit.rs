use egui::accesskit::{Action, ActionData};
use egui::text_edit::TextEditState;
use egui::{
    Align2, Event, Id, ImeEvent, Key, KeyboardShortcut, Modifiers, Response, TextBuffer, TextEdit,
    Ui, Widget,
};
use flieder_design::ControlRole;

use super::{EditorTarget, limit};
use crate::dialog::FormPass;
use crate::{ControlLayout, Field, LabelPosition};

/// An explicit decision about the current draft.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum EditEvent {
    /// Validate the changed draft on Enter or when leaving the field.
    Commit,
    /// Cancellation restored the supplied value.
    Revert,
}

/// Validation and deliberate submission are independent decisions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[must_use]
pub struct EditResponse {
    /// A validation request or a cancellation.
    pub event: Option<EditEvent>,
    /// An explicit single-line Enter outside input composition.
    pub submitted: bool,
}

/// The native text editor, submission decision and insertion feedback.
#[non_exhaustive]
#[must_use]
pub struct EditOutput {
    /// The focusable editor, excluding the label, hint and correction.
    pub response: Response,
    /// The host decision and independent submission flag.
    pub decision: EditResponse,
    /// At least one insertion exceeded the limit in this pass.
    pub rejected: bool,
}

/// A named editor for a host-owned draft and its last accepted value.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Edit<'label> {
    id: Id,
    label: &'label str,
    hint: Option<&'label str>,
    error: Option<&'label str>,
    rows: Option<usize>,
    position: LabelPosition,
    limit: Option<usize>,
    pub(super) suffix: Option<&'label str>,
}

impl<'label> Edit<'label> {
    /// Creates a single-line field with a permanent visible label.
    pub const fn new(id: Id, label: &'label str) -> Self {
        Self {
            id,
            label,
            hint: None,
            error: None,
            rows: None,
            position: LabelPosition::Above,
            limit: None,
            suffix: None,
        }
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

    /// Limits new input to the remaining Unicode scalar slots after replacing a selection.
    /// Paste and IME take the fitting prefix and preserve the unselected suffix.
    pub const fn char_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Returns the stable target of the native text editor.
    #[must_use]
    pub fn target(self) -> EditorTarget {
        EditorTarget::new(self.id)
    }

    /// Preserves the hint when a correction appears.
    pub const fn hint(mut self, message: &'label str) -> Self {
        self.hint = Some(message);
        self
    }

    /// Links the visible correction to the field.
    pub const fn error(mut self, message: Option<&'label str>) -> Self {
        self.error = message;
        self
    }

    /// Uses an editor that accepts line breaks and commits on leaving.
    pub const fn multiline(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Returns a host decision only for a changed draft or a cancellation.
    #[must_use]
    pub fn show(self, ui: &mut Ui, draft: &mut String, saved: &str) -> Option<EditEvent> {
        self.show_response(ui, draft, saved).event
    }

    /// Reports an explicit submission even for unchanged text. Validate before acting.
    pub fn show_response(self, ui: &mut Ui, draft: &mut String, saved: &str) -> EditResponse {
        self.show_editor(ui, draft, saved).decision
    }

    /// Returns the editor response, submission decision and any rejected input.
    pub fn show_editor(self, ui: &mut Ui, draft: &mut String, saved: &str) -> EditOutput {
        let insertion = limit::draw(draft, self.limit, |text| {
            self.draw(ui, text, Align2::LEFT_CENTER, "")
        });
        let decision = decide(ui, &insertion.response, self.rows.is_none(), draft != saved);
        if decision.event == Some(EditEvent::Revert) {
            saved.clone_into(draft);
            ui.ctx().request_repaint();
        }
        EditOutput {
            response: insertion.response,
            decision,
            rejected: insertion.rejected,
        }
    }

    /// Edits a masked single line without retaining a separate saved value.
    /// The host clears or restores its buffer on cancellation.
    pub fn masked(self, ui: &mut Ui, draft: &mut dyn TextBuffer) -> EditResponse {
        self.masked_editor(ui, draft).decision
    }

    /// Returns masked input feedback and the editor without keeping an undo history.
    pub fn masked_editor(self, ui: &mut Ui, draft: &mut dyn TextBuffer) -> EditOutput {
        let insertion = limit::draw(draft, self.limit, |text| {
            let control = TextEdit::singleline(text)
                .id(self.target().id())
                .password(true)
                .return_key(None)
                .desired_width(f32::INFINITY);
            ui.add(self.field(control))
        });
        let response = insertion.response;
        if let Some(mut state) = TextEditState::load(ui.ctx(), response.id) {
            state.clear_undoer();
            state.store(ui.ctx(), response.id);
        }
        let decision = decide(ui, &response, true, true);
        EditOutput {
            response,
            decision,
            rejected: insertion.rejected,
        }
    }

    const fn field<W: Widget>(self, control: W) -> Field<'label, W> {
        Field::new(self.id, self.label, control)
            .label_position(self.position)
            .with_hint(self.hint)
            .with_error(self.error)
    }

    /// Shows selectable text with no value-changing actions.
    pub fn read_only(self, ui: &mut Ui, mut value: &str) -> Response {
        self.draw(ui, &mut value, Align2::LEFT_CENTER, "")
    }

    pub(super) fn draw(
        self,
        ui: &mut Ui,
        draft: &mut dyn TextBuffer,
        align: Align2,
        placeholder: &str,
    ) -> Response {
        let metrics = ControlLayout::new(ui, ControlRole::Search);
        let editor = match self.rows {
            None => TextEdit::singleline(draft).return_key(None).align(align),
            Some(rows) => TextEdit::multiline(draft).desired_rows(rows),
        }
        .id(self.target().id())
        .hint_text(placeholder)
        .interactive(ui.is_enabled())
        .desired_width(f32::INFINITY)
        .font(metrics.font.clone())
        .min_size(metrics.minimum);
        let draw = |ui: &mut Ui| {
            let Some(unit) = self.suffix else {
                return ui.add(editor);
            };
            let text = ui.painter().layout_no_wrap(
                unit.to_owned(),
                metrics.font,
                ui.visuals().text_color(),
            );
            let width = ui.available_width() - text.size().x - ui.spacing().item_spacing.x;
            if width < metrics.minimum.x {
                let response = ui.add(editor);
                ui.add(egui::Label::new(unit).wrap().selectable(false));
                return response;
            }
            ui.horizontal(|ui| {
                let response = ui.add(editor.desired_width(width));
                ui.add(egui::Label::new(text).selectable(false));
                response
            })
            .inner
        };
        ui.add(self.field(draw))
    }
}

pub(super) fn decision(
    ui: &Ui,
    response: &Response,
    single: bool,
    changed: bool,
) -> Option<EditEvent> {
    decide(ui, response, single, changed).event
}

fn decide(ui: &Ui, response: &Response, single: bool, changed: bool) -> EditResponse {
    let focused = response.has_focus();
    let previous = response.id.with("focus");
    let lost = ui.data_mut(|data| {
        let was = data.get_temp::<bool>(previous).unwrap_or_default();
        data.insert_temp(previous, focused);
        was && !focused
    });
    if !response.enabled() {
        return EditResponse::default();
    }
    let replaced = ui.input(|input| {
        input
            .accesskit_action_requests(response.id, Action::SetValue)
            .any(|request| matches!(request.data, Some(ActionData::Value(_))))
    });
    if replaced && changed {
        return EditResponse {
            event: Some(EditEvent::Commit),
            submitted: false,
        };
    }
    if !focused && !lost {
        return EditResponse::default();
    }
    let preedit = response.id.with("preedit");
    let composing = composing(ui, response.id, preedit);
    let cancel = (focused || ui.input(|input| input.key_pressed(Key::Escape)))
        && (changed || composing)
        && crate::Action::take_cancel(ui);
    let enter = focused
        && crate::Action::take_shortcut(ui, KeyboardShortcut::new(Modifiers::NONE, Key::Enter));
    let accept = single && enter;
    if focused {
        ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
    }
    if cancel {
        ui.data_mut(|data| data.remove::<bool>(preedit));
        response.request_focus();
        return EditResponse {
            event: Some(EditEvent::Revert),
            submitted: false,
        };
    }
    if composing {
        FormPass::block(ui);
        return EditResponse::default();
    }
    if accept {
        FormPass::submit(ui);
    }
    EditResponse {
        event: (changed && (accept || lost)).then_some(EditEvent::Commit),
        submitted: accept,
    }
}

pub(super) fn composing(ui: &Ui, id: Id, key: Id) -> bool {
    let mut active = ui
        .data_mut(|data| data.get_temp::<bool>(key))
        .unwrap_or_default();
    let mut seen = active;
    ui.input(|input| {
        for event in &input.events {
            if let Event::Ime(ImeEvent::Preedit { text, .. }) = event {
                active = !text.is_empty();
                seen |= active;
            } else if matches!(event, Event::Ime(ImeEvent::Commit(_))) {
                seen = true;
                active = false;
            }
        }
    });
    let keep = active && ui.memory(|memory| memory.has_focus(id));
    ui.data_mut(|data| data.insert_temp(key, keep));
    seen
}
