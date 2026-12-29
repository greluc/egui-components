//! Named controls and local contrast for host-drawn symbols.

use egui::accesskit::Role;
use egui::{Color32, Id, Painter, Rect, Response, Ui, WidgetInfo};
use flieder_design::SymbolInk;

use crate::{Action, appearance};

/// Reserves a full toolbar target for a symbol drawn by the caller.
/// Paint inside the returned rectangle and supply a localised accessible name.
///
/// # Errors
/// Rejects an empty or whitespace-only name.
pub fn button(ui: &mut Ui, id: Id, name: &str) -> Result<Response, String> {
    if name.trim().is_empty() {
        return Err("A symbol button needs a localised name".into());
    }
    let response = ui.add(Action::toolbar(id, ""));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, response.enabled(), name));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Button);
        node.set_label(name);
    });
    Ok(response.on_hover_text(name))
}

/// Clips host artwork and any required contrast backing to its visual bounds.
/// Resolve the ink against the actual surface beneath the symbol for this state.
pub fn paint(
    painter: &Painter,
    bounds: Rect,
    ink: SymbolInk,
    draw: impl FnOnce(&Painter, Color32),
) {
    let local = painter.with_clip_rect(bounds);
    if let Some(fill) = ink.backing() {
        local.rect_filled(bounds, 0, appearance::colour(fill));
    }
    draw(&local, appearance::colour(ink.ink()));
}
