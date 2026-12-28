//! One set of illustrative values shared between plots and tables.

use egui::{Align, Id, Layout, Ui};
use egui_extras::Column;
use egui_plot::PlotPoint;
use egui_table::Column as VirtualColumn;
use egui_table::{CellInfo, HeaderCellInfo, TableDelegate};
use flieder_egui_integrations::{extras, plot, table};

const COUNTS: [u8; 6] = [14, 21, 17, 26, 22, 32];
const SUMMARY: &str = "Weekly completions rose from 14 to 32 over six weeks.";
const HEADERS: [&str; 2] = ["Week", "Completed reviews"];

pub(super) fn overview(ui: &mut Ui) {
    ui.heading("Weekly activity");
    let row_height = ui.spacing().interact_size.y;
    let minimum = ui.spacing().interact_size.x * 8.0;
    extras::pair(ui, minimum, row_height * 8.0, chart, values);
}

pub(super) fn chart(ui: &mut Ui) {
    let mut week = 0_u32;
    let points = COUNTS.map(|count| {
        week += 1;
        PlotPoint::new(week, count)
    });
    plot::line(ui, Id::unique("weekly"), SUMMARY, &points);
}

pub(super) fn values(ui: &mut Ui) {
    let height = ui.spacing().interact_size.y;
    extras::table(ui, "breakdown")
        .cell_layout(Layout::left_to_right(Align::Center))
        .column(Column::auto().at_least(2.0 * height))
        .column(Column::remainder())
        .header(height, |mut row| {
            for name in HEADERS {
                row.col(|ui| {
                    ui.strong(name);
                });
            }
        })
        .body(|mut body| {
            for (week, count) in (1..).zip(COUNTS) {
                body.row(height, |mut row| {
                    row.col(|ui| {
                        ui.label(week.to_string());
                    });
                    row.col(|ui| {
                        ui.label(count.to_string());
                    });
                });
            }
        });
}

pub(super) fn archive(ui: &mut Ui) {
    const ROWS: u64 = 10_000;

    ui.heading("Virtual table");
    ui.label("The six example weeks repeat across 10,000 rows.");
    let target = ui.spacing().interact_size;
    let columns = vec![
        VirtualColumn::new(target.x * 2.0).resizable(false),
        VirtualColumn::new(
            target
                .x
                .mul_add(-2.0, ui.available_width())
                .max(target.x * 4.0),
        )
        .resizable(false),
    ];
    table::builder(ui, "archive", ROWS, columns).show(ui, &mut Archive { height: target.y });
}

struct Archive {
    height: f32,
}

impl TableDelegate for Archive {
    fn default_row_height(&self) -> f32 {
        self.height
    }

    fn header_cell_ui(&mut self, ui: &mut Ui, cell: &HeaderCellInfo) {
        if let Some(name) = HEADERS.get(cell.col_range.start) {
            ui.strong(*name);
        }
    }

    fn cell_ui(&mut self, ui: &mut Ui, cell: &CellInfo) {
        if cell.col_nr == 0 {
            ui.label((cell.row_nr + 1).to_string());
        } else if let Ok(index) = usize::try_from(cell.row_nr)
            && let Some(count) = COUNTS.get(index % COUNTS.len())
        {
            ui.label(count.to_string());
        }
    }
}
