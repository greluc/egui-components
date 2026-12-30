use egui::accesskit::{Role, SortDirection};
use egui::{AsIdSalt, Sense, Ui, Vec2, WidgetInfo};

use super::collection::Changes;
use super::geometry::{self, Caption, Geometry};
use super::{Collection, Direction, Sort, State};

pub(super) fn draw<K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    view: &Collection<'_>,
    state: &State<K>,
    changes: &mut Changes<K>,
    layout: &Geometry,
) {
    let row = layout.allocate(ui);
    let band = layout.band(row);
    ui.painter()
        .rect_filled(band, 0, ui.visuals().table.header_fill);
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
        let cell = layout.band(rect);
        if sense.senses_click() && response.hovered() {
            ui.painter()
                .rect_filled(cell, 0, ui.style().interact(&response).bg_fill);
        }
        if index != 0 {
            ui.painter()
                .line_segment([cell.left_top(), cell.left_bottom()], layout.divider);
        }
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
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_column_index(index);
            // An outer vertical scroller still needs the heading's full row position.
            let clip = ui.clip_rect().x_range();
            if clip.min <= clip.max {
                let x = clip.clamp(rect.left())..=clip.clamp(rect.right());
                let bounds = egui::Rect::from_x_y_ranges(x, rect.y_range());
                node.set_bounds(crate::accesskit_bounds(bounds));
            }
        });
        layout.text(
            ui,
            &response,
            column.label,
            text,
            Caption {
                ink: ui.visuals().weak_text_color(),
                numeric: column.numeric,
                emphasis: true,
            },
        );
        if response.clicked() && ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
            changes.request_focus = true;
            changes.sort = Some(Sort::next(index, state.sort));
        }
        if state.header == Some(index) {
            view.active(ui, changes, &response);
        }
    }
    layout.rule(ui, band);
}
