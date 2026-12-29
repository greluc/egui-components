//! Selected item ink in an `egui_extras` table.

#![cfg(feature = "extras")]

use egui::{Color32, Id};
use egui_extras::Column;
use egui_kittest::Harness;
use flieder_egui::design::{ControlColours, Focus, Mode, Palette, Rgb, Selection};
use flieder_egui::{Density, Motion, ViewTheme, selection};
use flieder_egui_integrations::extras;

#[test]
fn selected_cells_keep_item_ink_separate_from_text_edit_selection() {
    let palette = Palette::brand(Mode::LightContrast);
    let controls = ControlColours::new(
        Rgb::BLACK,
        Rgb::BLACK,
        Focus::new(Rgb::BLACK, Rgb::WHITE),
        Selection::new(Rgb::WHITE, Rgb::BLACK, Rgb::BLACK),
    );
    let theme = ViewTheme::new(palette, Density::Compact, Motion::Reduced).with_controls(controls);
    let mut host = Harness::new_ui(|ui| {
        theme.scope(ui, Id::unique("view"), |ui| {
            let height = ui.spacing().interact_size.y;
            extras::table(ui, "rows")
                .column(Column::remainder())
                .body(|mut body| {
                    body.row(height, |mut row| {
                        row.set_selected(true);
                        row.col(|ui| {
                            let marked = ui.visuals().selection;
                            selection::selected_cell(ui);
                            assert_eq!(ui.visuals().text_color(), Color32::BLACK, "selected ink");
                            assert_eq!(ui.visuals().selection, marked, "marked glyphs");
                            ui.label("Selected");
                        });
                    });
                });
        });
    });
    host.run();
}
