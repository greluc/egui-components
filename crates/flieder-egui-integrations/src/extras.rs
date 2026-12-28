//! Responsive strips and small tables with stable caller-provided identity.

use egui::{AsIdSalt, Ui};
use egui_extras::{Size, StripBuilder, TableBuilder};
use flieder_egui::design::Viewport;

/// Shows two equally sized panes side by side or in reading order on separate rows.
/// Supply a measured minimum width per pane and enough height per row for localised content.
pub fn pair(
    ui: &mut Ui,
    minimum_width: f32,
    row_height: f32,
    first: impl FnOnce(&mut Ui),
    second: impl FnOnce(&mut Ui),
) {
    let gap = ui.spacing().item_spacing.x;
    if Viewport::columns(ui.available_width(), minimum_width, gap, 2) == 2 {
        StripBuilder::new(ui)
            .size(Size::exact(row_height))
            .vertical(|mut row| {
                row.strip(|cells| {
                    cells.sizes(Size::remainder(), 2).horizontal(|mut strip| {
                        strip.cell(first);
                        strip.cell(second);
                    });
                });
            });
    } else {
        StripBuilder::new(ui)
            .sizes(Size::exact(row_height), 2)
            .vertical(|mut strip| {
                strip.cell(first);
                strip.cell(second);
            });
    }
}

/// Starts a striped table without drag-only resizing or animated scrolling.
pub fn table(ui: &mut Ui, salt: impl AsIdSalt) -> TableBuilder<'_> {
    TableBuilder::new(ui)
        .id_salt(salt)
        .striped(true)
        .resizable(false)
        .animate_scrolling(false)
}
