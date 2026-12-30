use egui::accesskit::{Action, Role};
use egui::{AsIdSalt, Color32, Id, Rect, Response, Sense, Ui, UiBuilder, Vec2, WidgetInfo};
use flieder_design::metrics;

use super::collection::{Changes, Kind};
use super::geometry::{self, Caption, Geometry};
use super::projection::Entry;
use super::{Collection, IndexedFrame, MenuPlace, Request, RowMenu, Selection};
use crate::{ViewTheme, appearance};

fn cell_id(row: Id, column: usize) -> Id {
    row.with(("cell", column))
}

pub(super) struct Row<'a, K> {
    pub view: &'a Collection<'a>,
    pub layout: &'a Geometry,
    pub item: Entry<K>,
    pub selected: bool,
    pub index: usize,
    pub rect: Rect,
}

impl<K: Copy + Eq + AsIdSalt> Row<'_, K> {
    pub(super) fn draw<T: AsRef<str>>(
        mut self,
        ui: &mut Ui,
        frame: &mut IndexedFrame<'_, K>,
        changes: &mut Changes<K>,
        text: &mut impl FnMut(K, usize) -> T,
        labels: &mut Vec<T>,
    ) {
        let key = self.item.key;
        let id = self.view.id.with(("object", key));
        if self.view.kind == Kind::Tree {
            let symbol = self.layout.branch(&mut self.rect, self.item.depth);
            if self.item.branch {
                self.disclosure(ui, frame, changes, symbol, id);
            }
        }
        let label = text(key, 0);
        labels.clear();
        let role = match self.view.kind {
            Kind::Tree => Role::TreeItem,
            Kind::Table => Role::Row,
            Kind::List if frame.state.selection == Selection::None => Role::ListItem,
            Kind::List => Role::ListBoxOption,
        };
        let builder = UiBuilder::new()
            .scope_id(id)
            .max_rect(self.rect)
            .accessibility_parent(self.view.id)
            .accessibility_role(role)
            .sense(if ui.is_enabled() {
                Sense::CLICK
            } else {
                Sense::hover()
            });
        {
            // Only the full virtual stride may advance the parent's cursor.
            let mut row = ui.new_child(builder);
            row.expand_to_include_rect(self.rect);
            let ink = self.background(&row);
            if self.view.kind == Kind::Table {
                self.cell(&row, frame, 0, label.as_ref(), ink);
                for index in 1..self.view.columns.len() {
                    let value = text(key, index);
                    self.cell(&row, frame, index, value.as_ref(), ink);
                    if self.view.row_name.is_some() {
                        labels.push(value);
                    }
                }
            } else {
                self.layout.text(
                    &row,
                    &row.response(),
                    label.as_ref(),
                    self.rect,
                    Caption {
                        ink,
                        numeric: false,
                        emphasis: self.selected,
                    },
                );
            }
        }
        let Some(response) = ui.ctx().read_response(id) else {
            return;
        };
        response.widget_info(|| {
            let Some(name) = self.view.row_name else {
                return WidgetInfo::labeled(role, ui.is_enabled(), label.as_ref());
            };
            let parts: Vec<_> = std::iter::once(&label)
                .chain(labels.iter())
                .map(AsRef::as_ref)
                .filter(|text| !text.trim().is_empty())
                .collect();
            WidgetInfo::labeled(role, ui.is_enabled(), name(&parts))
        });
        self.describe(ui, frame, id);
        self.interact(ui, frame, changes, &response);
        if self.index == frame.state.index && frame.state.header.is_none() {
            if self.view.cells
                && let Some(cell) = ui.ctx().read_response(cell_id(id, frame.state.column))
            {
                self.view.active(ui, changes, &cell);
            } else {
                self.view.active(ui, changes, &response);
            }
        }
    }

    fn describe(&self, ui: &Ui, frame: &IndexedFrame<'_, K>, id: Id) {
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_position_in_set(self.index);
            if self.view.kind == Kind::Table {
                node.set_row_index(self.index);
                node.set_size_of_set(frame.rows().len());
            }
            if self.view.kind == Kind::Tree {
                node.set_level(self.item.depth);
                if self.item.branch {
                    let expanded = frame.state.is_expanded(self.item.key);
                    node.set_expanded(expanded);
                    if ui.is_enabled() {
                        node.add_action(if expanded {
                            Action::Collapse
                        } else {
                            Action::Expand
                        });
                    }
                }
            }
            if frame.state.selection != Selection::None {
                node.set_selected(self.selected);
                if self.selected
                    && let Some(text) = self.view.selected_description
                {
                    node.set_description(text);
                }
            }
            if ui.is_enabled() {
                node.add_action(Action::Focus);
                node.add_action(Action::ScrollIntoView);
                if self.view.menu {
                    node.add_action(Action::ShowContextMenu);
                }
            }
        });
    }

    fn interact(
        &self,
        ui: &Ui,
        frame: &mut IndexedFrame<'_, K>,
        changes: &mut Changes<K>,
        response: &Response,
    ) {
        if !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
            return;
        }
        let requested = |action| {
            ui.input(|input| {
                if self.view.kind != Kind::Table || input.events.is_empty() {
                    return None;
                }
                (0..self.view.columns.len().max(1)).find(|&index| {
                    input.has_accesskit_action_request(cell_id(response.id, index), action)
                })
            })
        };
        let menu = self.view.menu
            && (requested(Action::ShowContextMenu).is_some()
                || ui.input(|input| {
                    input.has_accesskit_action_request(response.id, Action::ShowContextMenu)
                })
                || changes.keyboard_menu && self.index == frame.state.index);
        if self.view.menu && response.secondary_clicked() {
            let Some(point) = response
                .interact_pointer_pos()
                .or_else(|| response.hover_pos())
            else {
                return;
            };
            changes.menu = Some(RowMenu {
                key: self.item.key,
                place: MenuPlace::Pointer(point),
            });
        } else if menu {
            let rect = response.rect.intersect(ui.clip_rect());
            if rect.is_positive() {
                changes.menu = Some(RowMenu {
                    key: self.item.key,
                    place: MenuPlace::Keyboard(rect),
                });
            }
        } else {
            let click = requested(Action::Click);
            let focus = requested(Action::Focus);
            if self.view.cells
                && let Some(column) = click.or(focus).or_else(|| self.clicked_column(response))
            {
                frame.state.column = column;
            }
            if response.double_clicked() {
                changes.opened = Some(self.item.key);
            } else if response.clicked() || click.is_some() {
                frame.choose(self.index, ui.input(|input| input.modifiers), changes);
            } else if focus.is_some()
                || ui.input(|input| input.has_accesskit_action_request(response.id, Action::Focus))
            {
                frame.move_to(self.index);
                changes.requests.push(Request::Focus(self.item.key));
            } else {
                return;
            }
        }
        changes.request_focus = true;
    }

    fn clicked_column(&self, response: &Response) -> Option<usize> {
        if !response.clicked() {
            return None;
        }
        let point = response.interact_pointer_pos()?;
        (0..self.view.columns.len())
            .find(|&index| self.layout.cell(self.rect, index).contains(point))
    }

    fn background(&self, ui: &Ui) -> Color32 {
        let band = self.layout.band(self.rect);
        let painter = ui.painter();
        let mut ink = ui.visuals().text_color();
        if self.selected {
            let mut marker = band;
            marker.max.x = marker.min.x + f32::from(metrics::SELECTION_WIDTH);
            let mut fill = band;
            fill.min.x = marker.max.x + f32::from(metrics::SELECTION_GAP);
            painter.rect_filled(marker, 0, self.layout.marker);
            painter.rect_filled(fill, 0, ui.visuals().table_selected_row_fill());
            if let Some(pack) = ViewTheme::controls(ui.stack()) {
                ink = appearance::colour(pack.selection.ink);
            }
        } else if ui.is_enabled() && ui.rect_contains_pointer(self.rect) {
            painter.rect_filled(band, 0, ui.visuals().widgets.hovered.bg_fill);
        } else if self.view.stripe == super::collection::RowStyle::Striped && self.index % 2 == 1 {
            painter.rect_filled(band, 0, ui.visuals().faint_bg_color);
        }
        self.layout.rule(ui, band);
        ink
    }

    fn cell(&self, ui: &Ui, frame: &IndexedFrame<'_, K>, index: usize, label: &str, ink: Color32) {
        let id = cell_id(ui.scope_id(), index);
        let rect = self.layout.cell(self.rect, index);
        let response = ui.interact(rect, id, Sense::hover());
        let role = if frame.state.selection == Selection::None {
            Role::Cell
        } else {
            Role::GridCell
        };
        response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), label));
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_row_index(self.index);
            node.set_column_index(index);
            if self.view.cells {
                node.set_position_in_set(self.index);
                node.set_size_of_set(frame.rows().len());
            }
            if ui.is_enabled() {
                node.add_action(Action::Focus);
                node.add_action(Action::Click);
                if self.view.menu {
                    node.add_action(Action::ShowContextMenu);
                }
            }
            if frame.state.selection != Selection::None {
                node.set_selected(self.selected);
            }
        });
        let numeric = self
            .view
            .columns
            .get(index)
            .is_some_and(|column| column.numeric);
        let caption = Caption {
            ink,
            numeric,
            emphasis: self.selected && index == 0,
        };
        if let Some(decorate) = self.view.decorate {
            let text = decorate(self.index, index, label).caption();
            self.layout.text(ui, &response, &text, rect, caption);
        } else {
            self.layout.text(ui, &response, label, rect, caption);
        }
    }

    fn disclosure(
        &self,
        ui: &Ui,
        frame: &mut IndexedFrame<'_, K>,
        changes: &mut Changes<K>,
        rect: Rect,
        id: Id,
    ) {
        let expanded = frame.state.is_expanded(self.item.key);
        geometry::chevron(ui, rect, if expanded { Vec2::DOWN } else { Vec2::RIGHT });
        let response = ui.interact(rect, id.with("disclosure"), Sense::CLICK);
        let request = if expanded {
            Action::Collapse
        } else {
            Action::Expand
        };
        if ui.is_enabled()
            && ui.memory(|memory| memory.allows_interaction(ui.layer_id()))
            && (response.clicked()
                || ui.input(|input| input.has_accesskit_action_request(id, request)))
        {
            frame.move_to(self.index);
            frame.state.set_expanded(self.item.key, !expanded);
            changes.requests.push(Request::Focus(self.item.key));
            changes.request_focus = true;
        }
    }
}
