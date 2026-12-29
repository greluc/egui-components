//! Virtual text, aligned comparisons and variable-height reports.
mod lines;
mod report;
use egui::{Color32, FontId, Id, TextStyle, Ui, Vec2};
pub use lines::{Line, Lines, Mark};
pub use report::Report;

/// Measurement inputs for a bounded host cache keyed separately by content revision.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutKey {
    width: f32,
    locale: Id,
    profile: u64,
    scale: f32,
    font: FontId,
    target: Vec2,
    spacing: Vec2,
    ink: Color32,
}
impl LayoutKey {
    /// Include font and palette revisions in the supplied profile generation.
    #[must_use]
    pub fn new(ui: &Ui, width: f32, locale: &str, profile: u64) -> Self {
        Self {
            width,
            locale: Id::unique(locale),
            profile,
            scale: ui.ctx().pixels_per_point(),
            font: TextStyle::Body.resolve(ui.style()),
            target: ui.spacing().interact_size,
            spacing: ui.spacing().item_spacing,
            ink: ui.visuals().text_color(),
        }
    }
    /// Measures wrapping without retaining the supplied text.
    #[must_use]
    pub fn measure(&self, ui: &Ui, text: &str) -> Vec2 {
        ui.painter()
            .layout(text.to_owned(), self.font.clone(), self.ink, self.width)
            .size()
    }
}
