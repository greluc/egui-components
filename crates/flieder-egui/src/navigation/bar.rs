use egui::accesskit::{HasPopup, Role};
use egui::{
    AsIdSalt, Id, InnerResponse, Key, Memory, PointerButton, Pos2, Rect, Response, Shape, Ui,
    UiBuilder,
};
use flieder_design::ControlRole;

use super::face::Face;
use super::item::{self, Kind};
use super::menu::Menu;
use super::strip::{MenuSpace, Presentation, Strip};
use super::target::Target;
use super::tile::{self, Tile};
use super::{ContextMenuOutcome, Event, Item, keyboard};
use crate::collections::MenuPlace;
use crate::{ControlLayout, Density};

/// One labelled group with a single keyboard tab stop.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Bar<'a, K> {
    pub(super) id: Id,
    pub(super) name: &'a str,
    pub(super) items: &'a [Item<'a, K>],
    pub(super) focus_disabled: bool,
    pub(super) preselect: bool,
    pub(super) explain: &'a str,
    pub(super) dismiss: &'a str,
}

impl<'a, K: Copy + Eq + AsIdSalt> Bar<'a, K> {
    /// Borrows the group name and items for this frame.
    /// Use a unique viewport ID and distinct stable keys for sibling entries.
    pub const fn new(id: Id, name: &'a str, items: &'a [Item<'a, K>]) -> Self {
        Self {
            id,
            name,
            items,
            focus_disabled: false,
            preselect: true,
            explain: "?",
            dismiss: "×",
        }
    }

    /// Includes disabled commands in open menus' focus order without enabling activation.
    pub const fn focus_disabled(mut self) -> Self {
        self.focus_disabled = true;
        self
    }

    /// Names the help and close buttons for menu explanations in the host's language.
    /// The compact captions remain `?` and `×`. F1 opens help on a focused command.
    pub const fn reason_actions(mut self, explain: &'a str, dismiss: &'a str) -> Self {
        self.explain = explain;
        self.dismiss = dismiss;
        self
    }

    /// Keeps focus on the title or context menu after a pointer or touch opening.
    /// Keyboard and assistive opening still focus the first eligible item.
    pub const fn without_pointer_preselection(mut self) -> Self {
        self.preselect = false;
        self
    }

    /// Measures the full horizontal workspace bar before choosing a compact header.
    /// Include the caller's outer spacing and any separate commands in the space check.
    #[must_use]
    pub fn tabs_width(&self, ui: &Ui, selected: K) -> f32 {
        let mut strip = Strip::measure(
            ui,
            self.items,
            Role::TabList,
            Some(&selected),
            Presentation::Overflow,
        );
        strip.arrange(f32::INFINITY);
        strip.size.x
    }

    /// Shows the current selection and returns a request to change tabs or invoke a command.
    /// Partial tabs keep their full accessible name and offer the full title on hover.
    pub fn tabs(self, ui: &mut Ui, selected: K) -> Option<Event<K>> {
        self.show(ui, Role::TabList, Some(selected), Presentation::Overflow)
    }

    /// Keeps draggable panel titles in a scrollable row and reports the dragged key.
    /// The host owns pane selection, drag IDs, drop policy and window focus order.
    pub fn panel_tabs(self, ui: &mut Ui, selected: K) -> Option<Event<K>> {
        self.show(ui, Role::TabList, Some(selected), Presentation::Panels)
    }

    /// Reserves the measured command width outside the scrollable panel titles.
    /// Touch preserves the full gap when the commands move to their own row.
    pub fn panel_tabs_with<R>(
        self,
        ui: &mut Ui,
        selected: K,
        width: f32,
        actions: impl FnOnce(&mut Ui) -> R,
    ) -> (Option<Event<K>>, R) {
        if ui.spacing().interact_size.y < Density::Touch.target() {
            return self.panel_header(ui, selected, width, 0.0, actions);
        }
        let area = ui.available_rect_before_wrap();
        let visible = area.intersect(ui.clip_rect());
        let gap = Density::Touch.gap();
        if visible.width() < area.width()
            && visible.width() >= width.max(ui.spacing().interact_size.x)
        {
            let bounds = Rect::from_x_y_ranges(visible.x_range(), area.y_range());
            return ui
                .scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
                    self.panel_header(ui, selected, width, gap, actions)
                })
                .inner;
        }
        self.panel_header(ui, selected, width, gap, actions)
    }

    fn panel_header<R>(
        self,
        ui: &mut Ui,
        selected: K,
        width: f32,
        minimum_gap: f32,
        actions: impl FnOnce(&mut Ui) -> R,
    ) -> (Option<Event<K>>, R) {
        let minimum = ControlLayout::new(ui, ControlRole::PanelTab).minimum;
        let span = ui.available_rect_before_wrap().x_range();
        let remaining = ui.available_width() - width;
        let titles =
            |ui: &mut Ui| self.show(ui, Role::TabList, Some(selected), Presentation::PanelTitles);
        // The menu determines the final height, but both controls paint above this surface.
        let background = [Shape::Noop, Shape::Noop].map(|shape| ui.painter().add(shape));
        let header = if remaining < minimum.x + minimum_gap {
            ui.vertical(|ui| {
                let gap = ui.spacing().item_spacing.y;
                ui.spacing_mut().item_spacing.y = gap.max(minimum_gap);
                let tabs = titles(ui);
                let commands = ui.horizontal(|ui| {
                    ui.add_space(remaining.max(0.0));
                    actions(ui)
                });
                (tabs, commands.inner)
            })
        } else {
            ui.horizontal(|ui| {
                let gap = ui.spacing().item_spacing.x;
                let space = (remaining - gap.max(minimum_gap)).max(minimum.x);
                ui.spacing_mut().item_spacing.x = remaining - space;
                let tabs = ui
                    .allocate_ui(egui::vec2(space, minimum.y), |ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        ui.set_min_width(space);
                        titles(ui)
                    })
                    .inner;
                ui.spacing_mut().item_spacing.x = gap;
                (tabs, actions(ui))
            })
        };
        let rect = Rect::from_x_y_ranges(span, header.response.rect.y_range());
        let surface = Presentation::PanelTitles.surface(ui, rect);
        for (index, shape) in background.into_iter().zip(surface) {
            ui.painter().set(index, shape);
        }
        header.inner
    }

    /// Routes a host focus request to an enabled title before drawing its row.
    pub fn focus_item(&self, ui: &Ui, key: K) {
        if ui.is_enabled()
            && ui.memory(|mem| mem.allows_interaction(ui.layer_id()))
            && self
                .items
                .iter()
                .any(|entry| entry.key == key && entry.enabled)
        {
            keyboard::focus(ui, item::id(self.id, key));
        }
    }

    /// Draws the in-window menu bar with F10, Alt and mnemonic navigation.
    pub fn menu_bar(self, ui: &mut Ui) -> Option<Event<K>> {
        self.show(ui, Role::MenuBar, None, Presentation::Overflow)
    }

    /// Wraps complete titles when space permits and scrolls a single row otherwise.
    /// Reserve room for at least one menu row in addition to the fixed and work areas.
    pub fn responsive_menu_bar(self, ui: &mut Ui, space: MenuSpace) -> Option<Event<K>> {
        self.show(ui, Role::MenuBar, None, Presentation::Titles(space))
    }

    /// Shows a named command region and accepts an unhandled F6 to focus it.
    pub fn toolbar(self, ui: &mut Ui) -> Option<Event<K>> {
        self.show(ui, Role::Toolbar, None, Presentation::Overflow)
    }

    /// Attaches a context menu to a focusable control drawn every frame.
    #[must_use]
    pub fn context_menu(self, ui: &Ui, opener: &Response) -> Option<Event<K>> {
        self.show_context(ui, opener, || Menu::context_position(ui, opener))
            .event()
    }

    /// Opens a composite control's menu at a requested anchor.
    /// Pass the same opener and `None` on subsequent frames to keep the menu interactive.
    /// Use [`Self::context_menu_outcome_at`] to distinguish dismissal from an open menu.
    #[must_use]
    pub fn context_menu_at(
        self,
        ui: &Ui,
        opener: &Response,
        request: Option<Pos2>,
    ) -> Option<Event<K>> {
        self.context_menu_outcome_at(ui, opener, request).event()
    }

    /// Reports whether a context menu remains open, closes or returns a choice.
    /// Pass the anchor once and keep the same opener and menu ID while open.
    /// An explicit point counts as a pointer request. Use [`Self::context_menu_for`] for mixed input.
    /// Call [`crate::navigation::close_context_menu`] before switching views.
    pub fn context_menu_outcome_at(
        self,
        ui: &Ui,
        opener: &Response,
        request: Option<Pos2>,
    ) -> ContextMenuOutcome<K> {
        self.context_menu_for(ui, opener, request.map(MenuPlace::Pointer))
    }

    /// Preserves the input source when opening a context menu for a row or canvas.
    /// Pass the placement once, then `None` with the same opener and menu ID while open.
    pub fn context_menu_for(
        self,
        ui: &Ui,
        opener: &Response,
        request: Option<MenuPlace>,
    ) -> ContextMenuOutcome<K> {
        self.show_context(ui, opener, || request)
    }

    fn show_context(
        self,
        ui: &Ui,
        opener: &Response,
        position: impl FnOnce() -> Option<MenuPlace>,
    ) -> ContextMenuOutcome<K> {
        let mut menu = Menu::take(ui, self.id);
        if !opener.enabled()
            || self.items.is_empty()
            || !ui.memory(|m| m.allows_interaction(opener.layer_id))
        {
            return ContextMenuOutcome::Closed;
        }
        if let Some(position) = position() {
            let start = if !self.preselect && matches!(position, MenuPlace::Pointer(_)) {
                keyboard::focus(ui, Menu::popup_id(opener.id));
                None
            } else {
                self.menu_stop(ui, None)
            };
            menu.open_context(opener.id, start, position.anchor());
        }
        if let Some(event) = menu.show(ui, opener, self, None) {
            return ContextMenuOutcome::Chosen(event);
        }
        if menu.open == Some(opener.id) {
            menu.store(ui, self.id);
            ContextMenuOutcome::Open
        } else {
            ContextMenuOutcome::Closed
        }
    }

    fn show(
        self,
        ui: &mut Ui,
        role: Role,
        selected: Option<K>,
        presentation: Presentation,
    ) -> Option<Event<K>> {
        let mut menu = Menu::take(ui, self.id);
        if self.items.is_empty() {
            return None;
        }
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_role(role)
            .accessibility_label(self.name);
        let result = ui.scope_builder(group, |ui| {
            if !ui.is_enabled() || !ui.memory(|m| m.allows_interaction(ui.layer_id())) {
                menu = Menu::default();
            } else if role == Role::MenuBar {
                menu.keys(ui, &self, matches!(presentation, Presentation::Titles(_)));
            } else if role == Role::Toolbar
                && let Some(stop) = self.stop(ui, None)
                && keyboard::take(ui, Key::F6)
            {
                keyboard::focus(ui, stop);
            }
            let mut strip = Strip::measure(ui, self.items, role, selected.as_ref(), presentation);
            let space = match presentation {
                Presentation::Overflow => {
                    strip.arrange(f32::INFINITY);
                    if strip.size.x <= ui.available_width() {
                        return self.row(ui, strip, selected, &mut menu, presentation);
                    }
                    if !strip.can_scroll_tabs(ui.available_width()) {
                        return self.overflow(ui, selected, &strip.layout, &mut menu);
                    }
                    None
                }
                Presentation::Titles(space) => Some(space),
                Presentation::Panels | Presentation::PanelTitles => None,
            };
            strip.responsive(ui, self.id, space, |ui, strip| {
                self.row(ui, strip, selected, &mut menu, presentation)
            })
        });
        if role == Role::TabList {
            // The horizontal title scroller consumes both axes of a scroll request.
            if let Some(id) = menu.visible
                && ui.memory(|memory| memory.has_focus(id))
                && let Some(tab) = ui.ctx().read_response(id)
            {
                crate::reveal_vertical_focus(ui, id, tab.rect);
            }
            let visible = result.response.rect.intersect(ui.clip_rect());
            ui.ctx().accesskit_node_builder(result.response.id, |node| {
                if visible.is_positive() {
                    node.set_bounds(crate::accesskit_bounds(visible));
                }
                if !result.response.enabled() {
                    node.set_disabled();
                }
            });
        }
        menu.store(ui, self.id);
        result.inner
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
            draggable: false,
        };
        let response = tile.show(ui, target, &trigger, None);
        if response.clicked()
            || (menu.open != Some(id) && response.has_focus() && keyboard::take(ui, Key::ArrowDown))
        {
            let start = if !self.preselect && response.clicked_by(PointerButton::Primary) {
                None
            } else {
                menu.collapsed
            };
            menu.toggle(id, start);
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
        strip: Strip,
        selected: Option<K>,
        menu: &mut Menu,
        presentation: Presentation,
    ) -> Option<Event<K>> {
        strip.background(ui, presentation);
        let Strip {
            buttons,
            size,
            layout,
            role,
        } = strip;
        if let Some(id) = menu.collapsed.take() {
            if ui.memory(|mem| mem.has_focus(self.id.with("overflow"))) || menu.open.is_some() {
                keyboard::focus(ui, id);
            }
            menu.dismiss();
        }
        let (_, strip) = ui.allocate_space(size);
        let extent = egui::vec2(ui.clip_rect().width(), size.x);
        let scrollable = role == Role::TabList || !matches!(presentation, Presentation::Overflow);
        let resized = scrollable && menu.title_extent.replace(extent) != Some(extent);
        let moved = keyboard::navigate(ui, self, false);
        let access = (role == Role::MenuBar && menu.open.is_none())
            .then(|| keyboard::access(ui, self.id, self.items))
            .flatten();
        let stop = self.stop(ui, selected);
        let changed = menu.visible != stop;
        menu.visible = stop;
        let mut event = None;
        let mut opener = None;
        for (item, button) in self.items.iter().zip(buttons) {
            let mut tile = button.tile;
            let id = item::id(self.id, item.key);
            if role == Role::MenuBar {
                tile.face = Some(Face::Title {
                    open: menu.open == Some(id),
                });
            }
            let rect = Rect::from_min_size(strip.min + button.offset, tile.size);
            let target = Target {
                id,
                rect,
                stop,
                role: item.role(role),
                draggable: presentation.is_panel() && matches!(item.kind, Kind::Tab),
            };
            let surface = if target.role == Role::Tab {
                layout.surface(rect)
            } else {
                rect
            };
            if tile.is_tab() {
                tile.fit_tab(ui, &layout, surface);
            }
            let response = tile.show_on(ui, target, surface, item, selected);
            if let Some(label) = item.close {
                let close = Rect::from_min_size(
                    rect.right_top() + egui::vec2(layout.size.gap, 0.0),
                    layout.minimum,
                );
                if tile::close(ui, &layout, &response, label, item.enabled, close) {
                    event = Some(Event::Close(item.key));
                }
            }
            if item.separate && button.offset.x > 0.0 {
                tile::separator(ui, rect, layout.size.gap, false);
            }
            let activated = response.clicked() || access == Some(id);
            if scrollable
                && ((resized && response.has_focus())
                    || (role == Role::TabList && response.gained_focus())
                    || (role == Role::TabList && (changed || resized) && Some(id) == stop)
                    || activated
                    || menu.open == Some(id))
            {
                super::strip::reveal(ui, rect);
            }
            if response.drag_started() {
                event = Some(Event::Drag(item.key));
            } else if let Some(children) = self.child(item) {
                menu.title(
                    ui,
                    &response,
                    &children,
                    activated,
                    matches!(presentation, Presentation::Titles(_)),
                );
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
        }
        if let Some((response, children)) = opener {
            menu.show(ui, &response, children, None)
        } else {
            menu.dismiss();
            event
        }
    }

    pub(super) fn child(&self, item: &Item<'a, K>) -> Option<Self> {
        if item.enabled
            && let Kind::Submenu(items) = item.kind
        {
            Some(Self {
                id: item::id(self.id, item.key),
                name: item.label,
                items,
                ..*self
            })
        } else {
            None
        }
    }

    pub(super) fn submenu(&self, id: Id) -> Option<Self> {
        self.items
            .iter()
            .find(|item| item::id(self.id, item.key) == id)
            .and_then(|item| self.child(item))
    }

    pub(super) fn stop(&self, ui: &Ui, selected: Option<K>) -> Option<Id> {
        self.stop_matching(ui, selected, |item| item.enabled)
    }

    pub(super) const fn menu_eligible(&self, item: &Item<'_, K>) -> bool {
        item.enabled
            || (self.focus_disabled
                && matches!(item.kind, Kind::Command | Kind::Check(_) | Kind::Radio(_)))
    }

    pub(super) fn menu_last(&self) -> Option<Id> {
        self.items
            .iter()
            .rfind(|entry| self.menu_eligible(entry))
            .map(|entry| item::id(self.id, entry.key))
    }

    pub(super) fn menu_stop(&self, ui: &Ui, selected: Option<K>) -> Option<Id> {
        self.stop_matching(ui, selected, |item| self.menu_eligible(item))
    }

    fn stop_matching(
        &self,
        ui: &Ui,
        selected: Option<K>,
        eligible: impl Fn(&Item<'_, K>) -> bool,
    ) -> Option<Id> {
        let focused = ui.memory(Memory::focused);
        let mut available = self.items.iter().filter(|item| eligible(item));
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
    let result = ui.scope_builder(
        UiBuilder::new()
            .scope_id(id)
            .accessibility_role(Role::TabPanel)
            .accessibility_label(name),
        draw,
    );
    crate::group_bounds(ui, id, result.response.interact_rect);
    result
}
