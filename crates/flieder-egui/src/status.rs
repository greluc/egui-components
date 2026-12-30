//! Passive readouts, polite announcements, dismissible toasts and scrollable details.

use egui::{Align, Id, Key, Modifiers, Response, TextStyle, Ui};

mod activity;
mod queue;
mod readout;
mod swatch;
mod toast;

pub use activity::activity;
pub use queue::Queue;
pub use readout::{details, line, show, show_named};
pub use swatch::swatch;
pub use toast::ToastOutcome;

pub(crate) fn read_message(
    ui: &mut Ui,
    id: Id,
    name: &str,
    message: &str,
    opening: bool,
) -> Response {
    readout::reading_area(ui, id, name, &[message], opening.then_some(0.0))
}

fn page_step(page: f32, line: f32) -> f32 {
    // Overlap one line so a row split at the viewport edge can be read in full.
    (page - line).max(page * 0.5)
}

pub(crate) fn reading_keys(ui: &Ui, page: f32) {
    let step = page_step(page, ui.text_style_height(&TextStyle::Body));
    let take = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if take(Key::Home) {
        ui.scroll_to_rect(ui.min_rect(), Some(Align::TOP));
    } else if take(Key::End) {
        ui.scroll_to_rect(ui.min_rect(), Some(Align::BOTTOM));
    } else if take(Key::PageUp) {
        ui.scroll_with_delta(egui::vec2(0.0, step));
    } else if take(Key::PageDown) {
        ui.scroll_with_delta(egui::vec2(0.0, -step));
    }
}
