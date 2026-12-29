use egui::accesskit::{Invalid, Live};
use egui::{
    Align2, Id, Label, Response, RichText, Stroke, StrokeKind, TextBuffer, TextEdit, Ui, UiBuilder,
    Widget,
};
use flieder_design::ControlRole;

use crate::{ControlLayout, ViewTheme};

/// A visible wrapping label and optional correction for one editable native widget.
/// The widget must return the response of the focusable control.
#[must_use]
pub struct Field<'copy, Control> {
    id: Id,
    label: &'copy str,
    control: Control,
    hint: Option<&'copy str>,
    error: Option<&'copy str>,
}

impl<'copy, Control: Widget> Field<'copy, Control> {
    /// Borrows a localised label and takes the caller's viewport-unique identity.
    pub const fn new(id: Id, label: &'copy str, control: Control) -> Self {
        Self {
            id,
            label,
            control,
            hint: None,
            error: None,
        }
    }

    /// Adds a visible hint to the editor's accessible description.
    pub const fn with_hint(mut self, hint: Option<&'copy str>) -> Self {
        self.hint = hint;
        self
    }

    /// Attaches a visible, localised correction to an invalid value.
    pub const fn with_error(mut self, error: Option<&'copy str>) -> Self {
        self.error = error;
        self
    }
}

impl<'copy, 'input> Field<'copy, TextEdit<'input>> {
    /// Builds a single-line search input with the current density and a permanent label.
    pub fn search(ui: &Ui, id: Id, label: &'copy str, query: &'input mut dyn TextBuffer) -> Self {
        let layout = ControlLayout::new(ui, ControlRole::Search);
        let editor = TextEdit::singleline(query)
            .font(layout.font)
            .min_size(layout.minimum)
            .align(Align2::LEFT_CENTER);
        Self::new(id, label, editor)
    }
}

impl<Control: Widget> Widget for Field<'_, Control> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            let caption = ui.add(Label::new(self.label).wrap());
            let response = ui.add(self.control).labelled_by(caption.id);
            if response.has_focus() {
                ViewTheme::paint_focus(
                    ui,
                    &response,
                    ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
                );
            }
            let hint = self.hint.filter(|copy| !copy.trim().is_empty());
            if let Some(message) = hint {
                ui.add(Label::new(RichText::new(message).small().weak()).wrap());
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_description(message);
                });
            }
            if let Some(message) = self.error.filter(|copy| !copy.trim().is_empty()) {
                correction(ui, &response, hint, message);
            }
            response
        })
        .inner
    }
}

fn correction(ui: &mut Ui, response: &Response, hint: Option<&str>, message: &str) {
    let ink = ui.visuals().error_fg_color;
    let radius = ui.visuals().widgets.inactive.corner_radius;
    ui.painter().rect_stroke(
        response.rect,
        radius,
        Stroke::new(2.0, ink),
        StrokeKind::Inside,
    );
    let warning = ui
        .horizontal_top(|ui| {
            ui.label(RichText::new("!").strong().color(ink));
            ui.add(Label::new(RichText::new(message).color(ink)).wrap())
        })
        .inner;
    ui.ctx()
        .accesskit_node_builder(warning.id, |node| node.set_live(Live::Polite));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_invalid(Invalid::True);
        node.set_error_message(warning.id.accesskit_id());
        if let Some(hint) = hint {
            node.set_description(format!("{hint}\n{message}"));
        } else {
            node.set_description(message);
        }
    });
}
