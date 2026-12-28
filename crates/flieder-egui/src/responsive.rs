//! Related work areas that reflow with the available space.

use egui::{Id, Ui, UiBuilder};
use flieder_design::Viewport;

/// Arranges related panes in reading order with stable child identities across reflow.
/// Supply distinct viewport-wide IDs and a minimum width including translated copy and padding.
pub fn panes(ui: &mut Ui, minimum: f32, ids: &[Id], mut draw: impl FnMut(&mut Ui, Id)) {
    let count = Viewport::columns(
        ui.available_width(),
        minimum,
        ui.spacing().item_spacing.x,
        ids.len(),
    );
    let mut show = |ui: &mut Ui, id| {
        ui.scope_builder(UiBuilder::new().scope_id(id), |ui| draw(ui, id));
    };
    if count <= 1 {
        for &id in ids {
            show(ui, id);
        }
    } else {
        for row in ids.chunks(count) {
            ui.columns(count, |columns| {
                for (column, &id) in columns.iter_mut().zip(row) {
                    show(column, id);
                }
            });
        }
    }
}
