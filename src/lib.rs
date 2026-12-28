#![doc = include_str!("../README.md")]

use egui::accesskit::{Live, Role};
use egui::{Color32, CornerRadius, Frame, Label, Margin, Response, RichText, Ui, Widget};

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
pub struct Notice<'a> {
    message: &'a str,
    severity: Severity,
    style: NoticeStyle,
}

impl<'a> Notice<'a> {
    /// Uses the application's localised text and current palette.
    pub fn new(message: &'a str, severity: Severity, style: NoticeStyle) -> Self {
        Self {
            message,
            severity,
            style,
        }
    }
}

impl Widget for Notice<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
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
