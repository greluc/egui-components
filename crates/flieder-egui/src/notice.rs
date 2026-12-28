use egui::accesskit::{Live, Role};
use egui::{
    Color32, CornerRadius, Frame, Id, Label, Margin, Response, RichText, Ui, UiBuilder, Widget,
};

/// Announcement priority independent of the application's colour scheme.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    /// Announce when the reader is idle.
    Warning,
    /// Interrupt to report a failure.
    Error,
}

/// Surface tokens supplied by the host theme.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoticeStyle {
    /// Card fill.
    pub background: Color32,
    /// Message colour.
    pub foreground: Color32,
    /// Space around the message in logical points.
    pub padding: Margin,
    /// Outer corner radii.
    pub radius: CornerRadius,
}

/// A wrapping, non-interactive message with a live accessibility node.
#[must_use]
pub struct Notice<'message> {
    id: Option<Id>,
    message: &'message str,
    severity: Severity,
    style: NoticeStyle,
}

impl<'message> Notice<'message> {
    /// Uses the application's localised text and current palette.
    pub const fn new(message: &'message str, severity: Severity, style: NoticeStyle) -> Self {
        Self {
            id: None,
            message,
            severity,
            style,
        }
    }

    /// Assigns a stable, viewport-unique identity to a live condition across reordering.
    pub const fn with_id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    fn show(self, ui: &mut Ui) -> Response {
        let style = self.style;
        let (role, live) = match self.severity {
            Severity::Warning => (Role::Status, Live::Polite),
            Severity::Error => (Role::Alert, Live::Assertive),
        };
        Frame::new()
            .inner_margin(style.padding)
            .corner_radius(style.radius)
            .fill(style.background)
            .show(ui, |ui| {
                let text = RichText::new(self.message).color(style.foreground);
                let label = ui.add(Label::new(text).wrap());
                ui.ctx().accesskit_node_builder(label.id, |node| {
                    node.set_role(role);
                    node.set_label(self.message);
                    node.set_live(live);
                });
            })
            .response
    }
}

impl Widget for Notice<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if let Some(id) = self.id {
            ui.scope_builder(UiBuilder::new().scope_id(id), |ui| self.show(ui))
                .inner
        } else {
            self.show(ui)
        }
    }
}
