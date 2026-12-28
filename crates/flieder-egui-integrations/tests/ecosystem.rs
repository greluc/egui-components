//! Public contracts for the opt-in adapters.

#![cfg(all(
    feature = "extras",
    feature = "plot",
    feature = "tiles",
    feature = "table"
))]

use egui::accesskit::Role;
use egui::{Id, Rect, Ui, WidgetText};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use egui_plot::PlotPoint;
use egui_table::{CellInfo, Column, HeaderCellInfo, TableDelegate};
use egui_tiles::{Behavior, Tree};
use flieder_egui::design::Mode;
use flieder_egui::{Density, Motion, appearance};
use flieder_egui_integrations::{extras, plot, table, tiles};

const DESCRIPTION: &str = "Die Zahl der Bearbeitungen stieg von drei auf sieben.";
const POINTS: [PlotPoint; 2] = [PlotPoint { x: 1.0, y: 3.0 }, PlotPoint { x: 2.0, y: 7.0 }];

#[test]
fn summary_and_both_strip_cells_survive_reflow() {
    for mode in Mode::ALL {
        for width in [320.0, 825.0, 1024.0] {
            let frame = Harness::builder()
                .with_size(egui::vec2(width, 700.0))
                .with_pixels_per_point(1.5)
                .build_ui(|ui| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    extras::pair(
                        ui,
                        360.0,
                        300.0,
                        |ui| {
                            plot::line(ui, Id::unique("changes"), DESCRIPTION, &POINTS);
                        },
                        |ui| {
                            extras::table(ui, "changes")
                                .column(egui_extras::Column::remainder())
                                .body(|body| {
                                    body.rows(48.0, 1, |mut row| {
                                        row.col(|ui| {
                                            ui.label("Sieben");
                                        });
                                    });
                                });
                        },
                    );
                });
            let chart = frame.get_by_role_and_label(Role::Image, DESCRIPTION).rect();
            let cell = frame.get_by_label("Sieben").rect();
            check_flow(width, chart, cell);
        }
    }
}

fn check_flow(width: f32, caption: Rect, cell: Rect) {
    if width < 840.0 {
        assert!(caption.bottom() < cell.top(), "narrow rows must stack");
    } else {
        assert!(
            caption.right() < cell.left(),
            "wide rows must share the band"
        );
    }
}

struct Sample;

impl TableDelegate for Sample {
    fn header_cell_ui(&mut self, ui: &mut Ui, _cell: &HeaderCellInfo) {
        ui.label("Week");
    }

    fn cell_ui(&mut self, ui: &mut Ui, cell: &CellInfo) {
        ui.label(format!("Week {}", cell.row_nr + 1));
    }
}

#[test]
fn table_virtualises_rows_in_a_named_tile() {
    let frame = Harness::builder()
        .with_size(egui::vec2(320.0, 420.0))
        .build_ui_state(
            |ui, tree: &mut Tree<&str>| {
                let mut panes = tiles::behaviour(
                    |title: &&str| WidgetText::from((*title).to_owned()),
                    |ui: &mut Ui, _, _: &mut &str| {
                        table::builder(ui, "weekly", 100_000, vec![Column::new(150.0)])
                            .show(ui, &mut Sample);
                    },
                );
                for tile in tree.active_tiles() {
                    assert!(!panes.is_tile_draggable(&tree.tiles, tile), "fixed panes");
                    assert!(
                        !panes.is_container_resizable(&tree.tiles, tile),
                        "fixed grid"
                    );
                }
                tree.ui(&mut panes, ui);
            },
            Tree::new_tabs(Id::unique("reports"), vec!["Report", "Details"]),
        );
    assert!(
        frame.query_by_label("Week 1").is_some(),
        "first row is visible"
    );
    assert!(
        frame.query_by_label("Week 100000").is_none(),
        "late rows should be virtual"
    );
}
