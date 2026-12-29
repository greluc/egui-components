use egui::accesskit::{Action, Role};
use egui::{AsIdSalt, Color32, Id, Rect, Response, Sense, Ui, UiBuilder, Vec2, WidgetInfo};
use flieder_design::metrics;

use super::collection::{Changes, Kind};
use super::geometry::{self, Geometry};
use super::projection::Entry;
use super::{Collection, MenuPlace, Request, RowMenu, Selection, State};
use crate::{ViewTheme, appearance};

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
        state: &mut State<K>,
        changes: &mut Changes<K>,
        text: &mut impl FnMut(K, usize) -> T,
    ) {
        let key = self.item.key;
        let id = self.view.id.with(("object", key));
        if self.view.kind == Kind::Tree {
            let symbol = self.layout.branch(&mut self.rect, self.item.depth);
            if self.item.branch {
                self.disclosure(ui, state, changes, symbol, id);
            }
        }
        let label = text(key, 0);
        let role = match self.view.kind {
            Kind::Tree => Role::TreeItem,
            Kind::Table => Role::Row,
            Kind::List if state.selection == Selection::None => Role::ListItem,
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
                self.cell(&row, state, 0, label.as_ref(), ink);
                for index in 1..self.view.columns.len() {
                    self.cell(&row, state, index, text(key, index).as_ref(), ink);
                }
            } else {
                self.layout
                    .text(&row, &row.response(), label.as_ref(), self.rect, ink, false);
            }
        }
        let Some(response) = ui.ctx().read_response(id) else {
            return;
        };
        response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), label.as_ref()));
        self.describe(ui, state, id);
        self.interact(ui, state, changes, &response);
        if self.index == state.index && state.header.is_none() {
            self.view.active(ui, changes, &response);
        }
    }

    fn describe(&self, ui: &Ui, state: &State<K>, id: Id) {
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_position_in_set(self.index);
            if self.view.kind == Kind::Table {
                node.set_row_index(self.index);
            }
            if self.view.kind == Kind::Tree {
                node.set_level(self.item.depth);
                if self.item.branch {
                    let expanded = state.is_expanded(self.item.key);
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
            if state.selection != Selection::None {
                node.set_selected(self.selected);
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
        state: &mut State<K>,
        changes: &mut Changes<K>,
        response: &Response,
    ) {
        if !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
            return;
        }
        let requested = |action| {
            ui.input(|input| {
                self.view.kind == Kind::Table
                    && !input.events.is_empty()
                    && (0..self.view.columns.len().max(1)).any(|index| {
                        input
                            .has_accesskit_action_request(response.id.with(("cell", index)), action)
                    })
            })
        };
        let menu = self.view.menu
            && (requested(Action::ShowContextMenu)
                || ui.input(|input| {
                    input.has_accesskit_action_request(response.id, Action::ShowContextMenu)
                })
                || changes.keyboard_menu && self.index == state.index);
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
        } else if response.double_clicked() {
            changes.opened = Some(self.item.key);
        } else if response.clicked() || requested(Action::Click) {
            state.choose(self.index, ui.input(|input| input.modifiers), changes);
        } else if requested(Action::Focus)
            || ui.input(|input| input.has_accesskit_action_request(response.id, Action::Focus))
        {
            state.move_to(self.index);
            changes.requests.push(Request::Focus(self.item.key));
        } else {
            return;
        }
        changes.request_focus = true;
    }

    fn background(&self, ui: &Ui) -> Color32 {
        if self.selected {
            let pack = ViewTheme::controls(ui.stack());
            let mut marker = self.rect;
            marker.max.x = marker.min.x + f32::from(metrics::SELECTION_WIDTH);
            let mut fill = self.rect;
            fill.min.x = marker.max.x + f32::from(metrics::SELECTION_GAP);
            let colour = pack.map_or_else(
                || ui.visuals().widgets.active.bg_stroke.color,
                |pack| appearance::colour(pack.selection.indicator),
            );
            ui.painter().rect_filled(marker, 0, colour);
            ui.painter()
                .rect_filled(fill, 0, ui.visuals().table_selected_row_fill());
            return pack.map_or_else(
                || ui.visuals().text_color(),
                |pack| appearance::colour(pack.selection.ink),
            );
        }
        if ui.is_enabled() && ui.rect_contains_pointer(self.rect) {
            ui.painter()
                .rect_filled(self.rect, 0, ui.visuals().widgets.hovered.bg_fill);
        }
        ui.visuals().text_color()
    }

    fn cell(&self, ui: &Ui, state: &State<K>, index: usize, label: &str, ink: Color32) {
        let id = ui.scope_id().with(("cell", index));
        let rect = self.layout.cell(self.rect, index);
        let response = ui.interact(rect, id, Sense::hover());
        let role = if state.selection == Selection::None {
            Role::Cell
        } else {
            Role::GridCell
        };
        response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), label));
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_row_index(self.index);
            node.set_column_index(index);
            if ui.is_enabled() {
                node.add_action(Action::Focus);
                node.add_action(Action::Click);
                if self.view.menu {
                    node.add_action(Action::ShowContextMenu);
                }
            }
            if state.selection != Selection::None {
                node.set_selected(self.selected);
            }
        });
        let numeric = self
            .view
            .columns
            .get(index)
            .is_some_and(|column| column.numeric);
        self.layout.text(ui, &response, label, rect, ink, numeric);
    }

    fn disclosure(
        &self,
        ui: &Ui,
        state: &mut State<K>,
        changes: &mut Changes<K>,
        rect: Rect,
        id: Id,
    ) {
        let expanded = state.is_expanded(self.item.key);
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
            state.move_to(self.index);
            state.set_expanded(self.item.key, !expanded);
            changes.requests.push(Request::Focus(self.item.key));
            changes.request_focus = true;
        }
    }
}
