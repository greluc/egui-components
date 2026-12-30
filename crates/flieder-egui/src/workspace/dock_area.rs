use egui::accesskit::Role;
use egui::{Align, Id, Layout, Rect, Ui, UiBuilder};

/// Gives a named host-managed dock the entire remaining window without an outer scroll area.
/// Reserve fixed commands first and use a stable, window-specific ID.
pub fn dock_area<R>(ui: &mut Ui, id: Id, name: &str, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let area = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    let bounds = Rect::from_min_max(area.min, area.max.max(area.min));
    let mut dock = ui.new_child(
        UiBuilder::new()
            .scope_id(id)
            .max_rect(bounds)
            .layout(Layout::top_down(Align::Min))
            .accessibility_role(Role::Group)
            .accessibility_label(name),
    );
    dock.shrink_clip_rect(bounds);
    dock.set_min_size(bounds.size());
    let result = draw(&mut dock);
    crate::group_bounds(ui, id, bounds);
    ui.advance_cursor_after_rect(bounds);
    result
}
