//! Row decoration independent of text selection and keyboard focus.

mod row;
use egui::{Frame, Id, InnerResponse, Margin, Ui, UiBuilder};
use flieder_design::metrics;
pub use row::{Row, RowEvent};

use crate::{ViewTheme, appearance};

/// Sets the item ink inside a selected table cell that already paints its own fill.
/// Call inside each selected cell before drawing its contents.
pub fn selected_cell(ui: &mut Ui) {
    if let Some(pack) = ViewTheme::controls(ui.stack()) {
        set_ink(ui, pack.selection.ink);
    }
}

fn set_ink(ui: &mut Ui, colour: flieder_design::Rgb) {
    let ink = appearance::colour(colour);
    let visuals = ui.visuals_mut();
    // A global text override would also recolour buttons and fields on their own backgrounds.
    visuals.override_text_color = None;
    visuals.widgets.noninteractive.fg_stroke.color = ink;
    visuals.weak_text_color = Some(ink);
}

/// Reserves a leading marker and draws row contents with the selected pair.
/// The caller supplies the interactive control and exposes its selection state.
pub fn row<R>(
    ui: &mut Ui,
    id: Id,
    selected: bool,
    draw: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let rtl = ui.layout().prefer_right_to_left();
    let gutter = metrics::SELECTION_WIDTH + metrics::SELECTION_GAP;
    let margin = Margin {
        left: if rtl { 0 } else { gutter },
        right: if rtl { gutter } else { 0 },
        ..Margin::default()
    };
    let mut frame = Frame::new().outer_margin(margin);
    let pack = ViewTheme::controls(ui.stack());
    if selected {
        frame = frame.fill(ui.visuals().table_selected_row_fill());
    }
    let response = ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        frame
            .show(ui, |ui| {
                if selected && let Some(controls) = pack {
                    set_ink(ui, controls.selection.ink);
                }
                draw(ui)
            })
            .inner
    });
    if selected {
        let marker = pack.map_or_else(
            || ui.visuals().widgets.active.bg_stroke.color,
            |controls| appearance::colour(controls.selection.indicator),
        );
        let mut bar = response.response.rect;
        let width = f32::from(metrics::SELECTION_WIDTH);
        if rtl {
            bar.min.x = bar.max.x - width;
        } else {
            bar.max.x = bar.min.x + width;
        }
        ui.painter().rect_filled(bar, 0, marker);
    }
    response
}
