//! Shared keyboard navigation and overflow for named groups of actions and views.

mod bar;
mod commands;
mod context_menu_outcome;
mod explanation;
mod face;
mod item;
mod keyboard;
mod menu;
mod menu_row;
mod pagination;
mod reason_tooltip;
mod strip;
mod target;
mod tile;

pub use bar::{Bar, tab_panel};
pub use context_menu_outcome::{ContextMenuOutcome, close_context_menu};
pub use item::{Event, Item, Priority};
pub use pagination::Pagination;
pub use strip::MenuSpace;

#[cfg(feature = "tiles")]
pub(crate) fn panel_face(
    ui: &egui::Ui,
    response: &egui::Response,
    surface: egui::Rect,
    selected: bool,
) -> egui::Color32 {
    face::Face::Panel.paint(ui, response, surface, selected, response.enabled())
}

#[cfg(feature = "dock")]
pub(crate) fn panel_marker(painter: &egui::Painter, rect: egui::Rect, colour: egui::Color32) {
    face::bottom_edge(
        painter,
        rect,
        f32::from(flieder_design::metrics::PANEL_TAB),
        colour,
    );
}
