use egui::accesskit::{Live, Role};
use egui::{
    AsIdSalt, Color32, CornerRadius, Frame, Id, InnerResponse, Margin, Response, RichText, Ui,
    UiBuilder, Widget,
};

use crate::inputs::Choice;
use crate::{Action, ViewTheme, reading};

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

/// A wrapping message with a live accessibility node and optional responses.
#[must_use]
pub struct Notice<'message> {
    id: Option<Id>,
    message: &'message str,
    severity: Severity,
    style: NoticeStyle,
    focus_first: bool,
}

impl<'message> Notice<'message> {
    /// Uses the application's localised text and current palette.
    pub const fn new(message: &'message str, severity: Severity, style: NoticeStyle) -> Self {
        Self {
            id: None,
            message,
            severity,
            style,
            focus_first: false,
        }
    }

    /// Assigns a stable, viewport-unique identity to a live condition across reordering.
    pub const fn with_id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Requests focus on the first enabled answer for this frame.
    pub const fn focus_first(mut self) -> Self {
        self.focus_first = true;
        self
    }

    /// Shows a named group and returns the stable key of the chosen answer.
    /// Use [`Self::with_id`] and a distinct key for each answer to retain focus across reordering.
    #[must_use]
    pub fn show_actions<K: Copy + AsIdSalt>(
        self,
        ui: &mut Ui,
        name: &str,
        answers: &[Choice<'_, K>],
    ) -> Option<K> {
        let id = self.id.unwrap_or_else(|| ui.next_auto_id());
        let group = UiBuilder::new()
            .scope_id(id)
            .accessibility_role(Role::Group)
            .accessibility_label(name);
        ui.scope_builder(group, |ui| {
            self.show(ui, |ui| {
                let mut focus = self.focus_first;
                let mut selected = None;
                ui.horizontal_wrapped(|ui| {
                    for answer in answers {
                        let button = Action::new(id.with(answer.key), answer.label);
                        let response = ui.add_enabled(answer.enabled, button);
                        if focus
                            && response.enabled()
                            && ui.memory(|memory| memory.allows_interaction(ui.layer_id()))
                        {
                            response.request_focus();
                            focus = false;
                        }
                        if response.clicked() && selected.is_none() {
                            selected = Some(answer.key);
                        }
                    }
                });
                selected
            })
            .inner
        })
        .inner
    }

    fn show<R>(&self, ui: &mut Ui, actions: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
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
                let label = if self.severity == Severity::Error
                    && style.foreground == ui.visuals().error_fg_color
                    && style.background == ui.visuals().window_fill
                    && let Some(marker) = ViewTheme::error_marker(ui)
                {
                    ViewTheme::error_message(ui, marker, text)
                } else {
                    reading::label(ui, text)
                };
                ui.ctx().accesskit_node_builder(label.id, |node| {
                    node.set_role(role);
                    node.set_label(self.message);
                    node.set_live(live);
                });
                actions(ui)
            })
    }
}

impl Widget for Notice<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if let Some(id) = self.id {
            ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
                self.show(ui, |_| ()).response
            })
            .inner
        } else {
            self.show(ui, |_| ()).response
        }
    }
}
