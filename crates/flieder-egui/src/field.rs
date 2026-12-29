use egui::accesskit::{Invalid, Live};
use egui::{Id, Label, Response, RichText, Stroke, StrokeKind, Ui, UiBuilder, Widget};

use crate::ViewTheme;
use crate::dialog::FormPass;

/// A visible wrapping label and optional correction for one editable native widget.
/// The widget must return the response of the focusable control.
#[must_use]
pub struct Field<'copy, Control> {
    id: Id,
    label: &'copy str,
    side: bool,
    framed: bool,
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
            side: false,
            framed: false,
            control,
            hint: None,
            error: None,
        }
    }

    pub(crate) const fn native_frame(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Places the caption beside the field when both fit on one line.
    pub const fn side_label(mut self) -> Self {
        self.side = true;
        self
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

impl ViewTheme {
    pub(crate) fn paint_hint<'copy>(
        ui: &mut Ui,
        response: &Response,
        hint: Option<&'copy str>,
    ) -> Option<&'copy str> {
        let message = hint.filter(|copy| !copy.trim().is_empty())?;
        ui.add(Label::new(RichText::new(message).small().weak()).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_description(message);
        });
        Some(message)
    }
}

impl<Control: Widget> Widget for Field<'_, Control> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            let beside = self.side && {
                let font = egui::TextStyle::Body.resolve(ui.style());
                let label = ui.painter().layout_no_wrap(
                    self.label.to_owned(),
                    font,
                    ui.visuals().text_color(),
                );
                label.size().x + ui.spacing().item_spacing.x + ui.spacing().text_edit_width
                    <= ui.available_width()
            };
            let draw = |ui: &mut Ui| {
                let caption = ui.add(Label::new(self.label).wrap());
                ui.add(self.control).labelled_by(caption.id)
            };
            let response = if beside {
                ui.horizontal(draw).inner
            } else if self.side {
                ui.vertical(draw).inner
            } else {
                draw(ui)
            };
            ViewTheme::paint_input(ui, &response, self.framed);
            let hint = ViewTheme::paint_hint(ui, &response, self.hint);
            if let Some(message) = self.error.filter(|copy| !copy.trim().is_empty()) {
                correction(ui, &response, hint, message);
            }
            FormPass::register(ui, &response, self.error);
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
