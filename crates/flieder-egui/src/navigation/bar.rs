use egui::accesskit::{HasPopup, Role};
use egui::{AsIdSalt, Id, InnerResponse, Key, Memory, Rect, Response, Ui, UiBuilder, Vec2};
use flieder_design::ControlRole;

use super::item::{self, Kind};
use super::menu::Menu;
use super::target::Target;
use super::tile::{self, Tile};
use super::{Event, Item, keyboard};
use crate::ControlLayout;

/// One labelled group with a single keyboard tab stop.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Bar<'a, K> {
    pub(super) id: Id,
    pub(super) name: &'a str,
    pub(super) items: &'a [Item<'a, K>],
}

impl<'a, K: Copy + Eq + AsIdSalt> Bar<'a, K> {
    /// Borrows the group name and items for this frame.
    /// Use a unique viewport ID and distinct stable keys for sibling entries.
    pub const fn new(id: Id, name: &'a str, items: &'a [Item<'a, K>]) -> Self {
        Self { id, name, items }
    }

    /// Shows the current selection and returns a request to change tabs or invoke a command.
    pub fn tabs(self, ui: &mut Ui, selected: K) -> Option<Event<K>> {
        self.show(ui, Role::TabList, Some(selected))
    }

    /// Draws the in-window menu bar with F10, Alt and mnemonic navigation.
    pub fn menu_bar(self, ui: &mut Ui) -> Option<Event<K>> {
        self.show(ui, Role::MenuBar, None)
    }

    /// Shows a named command region and accepts an unhandled F6 to focus it.
    pub fn toolbar(self, ui: &mut Ui) -> Option<Event<K>> {
        self.show(ui, Role::Toolbar, None)
    }

    /// Attaches a context menu to a focusable control drawn every frame.
    pub fn context_menu(self, ui: &Ui, opener: &Response) -> Option<Event<K>> {
        let mut menu = Menu::take(ui, self.id);
        if !opener.enabled()
            || self.items.is_empty()
            || !ui.memory(|m| m.allows_interaction(opener.layer_id))
        {
            return None;
        }
        menu.context(ui, opener, self.stop(ui, None));
        let result = menu.show(ui, opener, self, None);
        menu.store(ui, self.id);
        result
    }

    fn show(self, ui: &mut Ui, role: Role, selected: Option<K>) -> Option<Event<K>> {
        let mut menu = Menu::take(ui, self.id);
        if self.items.is_empty() {
            return None;
        }
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_role(role)
            .accessibility_label(self.name);
        let result = ui
            .scope_builder(group, |ui| {
                if !ui.is_enabled() || !ui.memory(|m| m.allows_interaction(ui.layer_id())) {
                    menu = Menu::default();
                } else if role == Role::MenuBar {
                    menu.keys(ui, &self);
                } else if role == Role::Toolbar
                    && let Some(stop) = self.stop(ui, None)
                    && keyboard::take(ui, Key::F6)
                {
                    keyboard::focus(ui, stop);
                }
                self.row(ui, role, selected, &mut menu)
            })
            .inner;
        menu.store(ui, self.id);
        result
    }

    fn overflow(
        &self,
        ui: &mut Ui,
        selected: Option<K>,
        layout: &ControlLayout,
        menu: &mut Menu,
    ) -> Option<Event<K>> {
        let id = self.id.with("overflow");
        let focused = ui.memory(Memory::focused);
        if menu.open != Some(id) {
            let stop = self.stop(ui, selected);
            if let Some(root) = menu.open.take() {
                menu.toggle(id, Some(root));
            } else if stop.is_some() && stop == focused {
                keyboard::focus(ui, id);
            }
            if menu.collapsed.is_none() || stop == focused || focused != Some(id) {
                menu.collapsed = stop;
            }
        }
        let current = self.items.iter().find(|item| Some(item.key) == selected);
        let label = current.map_or(self.name, |item| item.label);
        let width = ui.available_width().floor().max(layout.minimum.x);
        let tile = Tile::trigger(ui, layout, label, width);
        let (_, rect) = ui.allocate_space(egui::vec2(width, tile.size.y));
        let trigger = Item::command((), self.name);
        let target = Target {
            id,
            rect,
            stop: Some(id),
            role: Role::Button,
        };
        let response = tile.show(ui, target, &trigger, None);
        if response.clicked() || (response.has_focus() && keyboard::take(ui, Key::ArrowDown)) {
            menu.toggle(id, menu.collapsed);
        }
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_has_popup(HasPopup::Menu);
            node.set_expanded(menu.open == Some(id));
            if let Some(item) = current {
                node.set_value(item.label);
            }
        });
        let result = menu.show(ui, &response, *self, selected);
        if let Some(Event::Select(key)) = result {
            menu.collapsed = Some(item::id(self.id, key));
        }
        result
    }

    fn row(
        &self,
        ui: &mut Ui,
        role: Role,
        selected: Option<K>,
        menu: &mut Menu,
    ) -> Option<Event<K>> {
        let layout = ControlLayout::new(ui, ControlRole::Toolbar);
        let tiles: Vec<_> = self
            .items
            .iter()
            .map(|item| Tile::button(ui, &layout, item, role))
            .collect();
        let mut size = Vec2::ZERO;
        for (item, tile) in self.items.iter().zip(&tiles) {
            if size.x > 0.0 {
                size.x += layout.size.gap;
            }
            size.x += tile.size.x;
            if item.close.is_some() {
                size.x += layout.size.gap + layout.minimum.x;
            }
            size.y = size.y.max(tile.size.y);
        }
        if size.x > ui.available_width() {
            return self.overflow(ui, selected, &layout, menu);
        }
        if let Some(id) = menu.collapsed.take() {
            if ui.memory(|mem| mem.has_focus(self.id.with("overflow"))) || menu.open.is_some() {
                keyboard::focus(ui, id);
            }
            menu.dismiss();
        }
        let (_, strip) = ui.allocate_space(size);
        let mut cursor = strip.min;
        let moved = keyboard::navigate(ui, self.id, self.items, false);
        let access = (role == Role::MenuBar && menu.open.is_none())
            .then(|| keyboard::access(ui, self.id, self.items))
            .flatten();
        let stop = self.stop(ui, selected);
        let mut event = None;
        let mut opener = None;
        for (item, tile) in self.items.iter().zip(tiles) {
            let id = item::id(self.id, item.key);
            let rect = Rect::from_min_size(cursor, tile.size);
            let target = Target {
                id,
                rect,
                stop,
                role: item.role(role),
            };
            let response = tile.show(ui, target, item, selected);
            if let Some(label) = item.close {
                let close = Rect::from_min_size(
                    rect.right_top() + egui::vec2(layout.size.gap, 0.0),
                    layout.minimum,
                );
                if tile::close(ui, &layout, &response, label, item.enabled, close) {
                    event = Some(Event::Close(item.key));
                }
                cursor.x += layout.size.gap + close.width();
            }
            if item.separate && cursor != strip.min {
                tile::separator(ui, rect, layout.size.gap, false);
            }
            let activated = response.clicked() || access == Some(id);
            if let Some(children) = item.child(id) {
                if activated || (response.has_focus() && keyboard::take(ui, Key::ArrowDown)) {
                    menu.toggle(id, children.stop(ui, None));
                }
                ui.ctx()
                    .accesskit_node_builder(id, |node| node.set_expanded(menu.open == Some(id)));
                if menu.open == Some(id) {
                    opener = Some((response, children));
                }
            } else if activated || (moved == Some(id) && matches!(item.kind, Kind::Tab)) {
                event = item
                    .event()
                    .filter(|e| !matches!(e, Event::Select(k) if Some(*k) == selected));
            }
            cursor.x += tile.size.x + layout.size.gap;
        }
        if let Some((response, children)) = opener {
            menu.show(ui, &response, children, None)
        } else {
            menu.dismiss();
            event
        }
    }

    pub(super) fn submenu(&self, id: Id) -> Option<Self> {
        self.items.iter().find_map(|item| {
            if item::id(self.id, item.key) == id {
                item.child(id)
            } else {
                None
            }
        })
    }

    pub(super) fn stop(&self, ui: &Ui, selected: Option<K>) -> Option<Id> {
        let focused = ui.memory(Memory::focused);
        let mut available = self.items.iter().filter(|item| item.enabled);
        available
            .clone()
            .find(|item| Some(item::id(self.id, item.key)) == focused)
            .or_else(|| available.clone().find(|item| Some(item.key) == selected))
            .or_else(|| available.next())
            .map(|item| item::id(self.id, item.key))
    }
}

/// Draws the selected task as a named tab panel with a stable content scope.
pub fn tab_panel<R>(
    ui: &mut Ui,
    id: Id,
    name: &str,
    draw: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.scope_builder(
        UiBuilder::new()
            .scope_id(id)
            .accessibility_role(Role::TabPanel)
            .accessibility_label(name),
        draw,
    )
}
