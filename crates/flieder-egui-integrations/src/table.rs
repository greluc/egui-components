//! Virtualised data with a density-aware header.

use egui::{AsIdSalt, Ui};
use egui_table::{Column, HeaderRow, Table};

/// Starts a virtual table with a fixed heading and explicit row count.
/// The delegate owns row heights, stable cell identities and translated labels.
#[must_use]
pub fn builder(ui: &Ui, salt: impl AsIdSalt, row_count: u64, columns: Vec<Column>) -> Table {
    Table::new()
        .id_salt(salt)
        .headers(vec![HeaderRow::new(ui.spacing().interact_size.y)])
        .columns(columns)
        .num_rows(row_count)
        .highlight_hovered_row(true)
}
