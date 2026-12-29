use egui::accesskit::Invalid;
use egui::{Id, Label, Response, RichText, Ui, UiBuilder, Widget};

use crate::ViewTheme;

/// A visible wrapping label and optional correction for one editable native widget.
/// The widget must return the response of the focusable control.
#[must_use]
pub struct Field<'copy, Control> {
    id: Id,
    label: &'copy str,
    control: Control,
    error: Option<&'copy str>,
}

impl<'copy, Control: Widget> Field<'copy, Control> {
    /// Borrows a localised label and takes the caller's viewport-unique identity.
    pub const fn new(id: Id, label: &'copy str, control: Control) -> Self {
        Self {
            id,
            label,
            control,
            error: None,
        }
    }

    /// Attaches a visible, localised correction to an invalid value.
    pub const fn with_error(mut self, error: Option<&'copy str>) -> Self {
        self.error = error;
        self
    }
}

impl<Control: Widget> Widget for Field<'_, Control> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            let caption = ui.add(Label::new(self.label).wrap());
            let response = ui.add(self.control).labelled_by(caption.id);
            if response.has_focus()
                && let Some(pack) = ViewTheme::controls(ui.stack())
            {
                ViewTheme::paint_focus(ui, &response, Some(pack.focus));
            }
            if let Some(message) = self.error.filter(|copy| !copy.trim().is_empty()) {
                let text = RichText::new(message).color(ui.visuals().error_fg_color);
                ui.add(Label::new(text).wrap());
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_invalid(Invalid::True);
                    node.set_description(message);
                });
            }
            response
        })
        .inner
    }
}
