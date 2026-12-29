use egui::accesskit::{Role, SortDirection};
use egui::{AsIdSalt, Sense, Ui, Vec2, WidgetInfo};

use super::collection::Changes;
use super::geometry::{self, Geometry};
use super::{Collection, Direction, Sort, State};

pub(super) fn draw<K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    view: &Collection<'_>,
    state: &State<K>,
    changes: &mut Changes<K>,
    layout: &Geometry,
) {
    let row = layout.allocate(ui);
    for (index, column) in view.columns.iter().enumerate() {
        let rect = layout.cell(row, index);
        let id = view.id.with(("heading", index));
        let sense = if column.sorted.is_some() && ui.is_enabled() {
            Sense::CLICK
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, id, sense);
        let mut label = column.label;
        let mut text = rect;
        let sorted = state.sort.filter(|order| order.column == index);
        ui.painter()
            .rect_filled(rect, 0, ui.visuals().table.header_fill);
        if let (Some(order), Some((ascending, descending))) = (sorted, column.sorted) {
            let (name, direction, sort) = match order.direction {
                Direction::Ascending => (ascending, Vec2::UP, SortDirection::Ascending),
                Direction::Descending => (descending, Vec2::DOWN, SortDirection::Descending),
            };
            label = name;
            ui.ctx()
                .accesskit_node_builder(id, |node| node.set_sort_direction(sort));
            let mut symbol = rect;
            symbol.min.x = layout.layout.minimum.x.mul_add(-0.5, rect.right());
            text.max.x = symbol.left();
            geometry::chevron(ui, symbol, direction);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::ColumnHeader, ui.is_enabled(), label));
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_column_index(index));
        layout.text(
            ui,
            &response,
            column.label,
            text,
            ui.visuals().weak_text_color(),
            column.numeric,
        );
        if response.clicked() {
            ui.memory_mut(|memory| memory.request_focus(view.id));
            changes.sort = Some(Sort::next(index, state.sort));
            ui.ctx().request_repaint();
        }
        if state.header == Some(index) {
            view.active(ui, changes, &response);
            if !ui.clip_rect().contains_rect(rect) {
                response.scroll_to_me(None);
            }
        }
    }
}
