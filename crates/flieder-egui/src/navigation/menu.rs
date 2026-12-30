use egui::accesskit::{Action, Role};
use egui::{
    AsIdSalt, Frame, Id, Key, Memory, Modifiers, Popup, PopupCloseBehavior, PopupKind, Pos2, Rect,
    Response, ScrollArea, Ui, UiKind,
};
use flieder_design::{ControlRole, metrics};

use super::explanation::Explanation;
use super::menu_row::{self, MenuRow};
use super::reason_tooltip::{ReasonTooltip, Reasons};
use super::target::Target;
use super::tile::Tile;
use super::{Bar, Event, Item, item, keyboard, tile};
use crate::collections::MenuPlace;
use crate::{ControlLayout, ViewTheme};

#[derive(Clone, Default)]
pub(super) struct Menu {
    pub(super) open: Option<Id>,
    pub(super) collapsed: Option<Id>,
    pub(super) visible: Option<Id>,
    pub(super) title_extent: Option<egui::Vec2>,
    trail: Vec<Id>,
    pending: Option<Id>,
    restore: Option<Id>,
    alt: keyboard::Alt,
    context: Option<Pos2>,
    popup_rect: Option<Rect>,
    explanation: Option<Explanation>,
}

impl Menu {
    pub(super) fn popup_id(opener: Id) -> Id {
        opener.with("menu")
    }

    pub(super) fn take(ui: &Ui, id: Id) -> Self {
        ui.data_mut(|data| data.remove_temp(id)).unwrap_or_default()
    }

    pub(super) fn store(self, ui: &Ui, id: Id) {
        ui.data_mut(|data| data.insert_temp(id, self));
    }

    pub(super) fn dismiss(&mut self) {
        self.context = None;
        self.popup_rect = None;
        self.explanation = None;
        self.open = None;
        self.pending = None;
        self.trail.clear();
    }

    pub(super) fn context_position(ui: &Ui, opener: &Response) -> Option<MenuPlace> {
        ui.ctx()
            .accesskit_node_builder(opener.id, |node| node.add_action(Action::ShowContextMenu));
        let keyboard = opener.has_focus()
            && (keyboard::take(ui, Key::Menu)
                || ui.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::F10)));
        let access = ui
            .input(|input| input.has_accesskit_action_request(opener.id, Action::ShowContextMenu));
        if keyboard || access {
            Some(MenuPlace::Keyboard(opener.rect))
        } else {
            opener.secondary_clicked().then(|| {
                MenuPlace::Pointer(
                    opener
                        .interact_pointer_pos()
                        .unwrap_or_else(|| opener.rect.left_bottom()),
                )
            })
        }
    }

    pub(super) fn open_context(&mut self, opener: Id, start: Option<Id>, position: Pos2) {
        self.dismiss();
        self.open = Some(opener);
        self.pending = start;
        self.context = Some(position);
    }

    pub(super) fn toggle(&mut self, opener: Id, focus: Option<Id>) {
        let closing = self.open == Some(opener);
        self.dismiss();
        if !closing {
            self.open = Some(opener);
            self.pending = focus;
        }
    }

    pub(super) fn take_tab(&self, ui: &Ui) -> bool {
        self.open.is_some()
            && self.explanation.is_none()
            && ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Tab)
                    || input.consume_key(Modifiers::SHIFT, Key::Tab)
            })
    }

    pub(super) fn keys<K: Copy + Eq + AsIdSalt>(
        &mut self,
        ui: &Ui,
        bar: &Bar<'_, K>,
        responsive: bool,
    ) {
        if self.explanation.is_some() {
            return;
        }
        let stop = bar.stop(ui, None);
        let on_bar = ui.memory(|mem| {
            let active = |id| mem.has_focus(id) || mem.had_focus_last_frame(id);
            stop.is_some_and(active) || active(bar.id.with("overflow"))
        });
        if responsive && self.open.is_none() && !on_bar {
            let current = ui.memory(Memory::focused);
            // A text field can surrender focus on press, before the title's click.
            if current.is_some() || !ui.input(|i| i.pointer.any_down() || i.pointer.any_released())
            {
                self.restore = current;
            }
        }
        let toggle = self.alt.enters_bar(ui);
        let leave = responsive && self.take_tab(ui);
        if leave
            || (toggle && (on_bar || self.open.is_some()))
            || (self.open.is_none() && on_bar && keyboard::take(ui, Key::Escape))
        {
            self.dismiss();
            if let Some(id) = self.restore.take() {
                keyboard::focus(ui, id);
            } else if let Some(id) = ui.memory(Memory::focused) {
                ui.memory_mut(|mem| mem.surrender_focus(id));
            }
        } else if toggle && let Some(stop) = stop {
            if !responsive {
                self.restore = ui.memory(Memory::focused);
            }
            keyboard::focus(ui, stop);
        } else if responsive
            && self.trail.is_empty()
            && let Some(open) = self.open
        {
            self.switch_title(ui, bar, open);
        }
    }

    fn switch_title<K: Copy + Eq + AsIdSalt>(&mut self, ui: &Ui, bar: &Bar<'_, K>, open: Id) {
        let Some(index) = bar
            .items
            .iter()
            .position(|i| item::id(bar.id, i.key) == open)
        else {
            return;
        };
        let child = ui
            .memory(Memory::focused)
            .and_then(|id| bar.submenu(open)?.submenu(id));
        let forward = if keyboard::take(ui, Key::ArrowLeft) {
            false
        } else if child.is_none() && keyboard::take(ui, Key::ArrowRight) {
            true
        } else {
            return;
        };
        if let Some(next) = keyboard::neighbour(bar.items, index, forward, |i| {
            i.enabled && matches!(i.kind, item::Kind::Submenu(_))
        }) && let Some(next) = bar.child(next)
            && next.id != open
        {
            self.toggle(next.id, next.menu_stop(ui, None));
        }
    }

    pub(super) fn title<K: Copy + Eq + AsIdSalt>(
        &mut self,
        ui: &Ui,
        response: &Response,
        children: &Bar<'_, K>,
        activated: bool,
        responsive: bool,
    ) {
        if self.explanation.is_some() {
            return;
        }
        let hover = responsive
            && self.open.is_some_and(|id| id != response.id)
            && response.hovered()
            && ui.input(|input| {
                !input.any_touches()
                    && input
                        .events
                        .iter()
                        .any(|e| matches!(e, egui::Event::PointerMoved(_)))
            });
        let on_closed_title = self.open != Some(response.id) && response.has_focus();
        if !children.preselect && (hover || response.clicked_by(egui::PointerButton::Primary)) {
            self.toggle(response.id, None);
            keyboard::focus(ui, response.id);
        } else if activated || hover || (on_closed_title && keyboard::take(ui, Key::ArrowDown)) {
            self.toggle(response.id, children.menu_stop(ui, None));
        } else if responsive && on_closed_title && keyboard::take(ui, Key::ArrowUp) {
            self.toggle(response.id, children.menu_last());
        }
    }

    fn close(&mut self, ui: &Ui, opener: Id) {
        self.dismiss();
        keyboard::focus(ui, opener);
        ui.ctx().request_repaint();
    }

    fn enter_commands<K: Copy + Eq + AsIdSalt>(
        &mut self,
        ui: &Ui,
        opener: &Response,
        bar: &Bar<'_, K>,
        selected: Option<K>,
        popup_id: Id,
    ) {
        let on_menu = ui.memory(|mem| mem.has_focus(popup_id));
        if self.pending.is_none() && (on_menu || opener.has_focus()) {
            if keyboard::take(ui, Key::ArrowDown) || keyboard::take(ui, Key::Home) {
                self.pending = bar.menu_stop(ui, selected);
            } else if keyboard::take(ui, Key::ArrowUp) || keyboard::take(ui, Key::End) {
                self.pending = bar.menu_last();
            } else if on_menu {
                keyboard::take(ui, Key::Enter);
                keyboard::take(ui, Key::Space);
                self.pending = Some(popup_id);
            }
        }
    }

    pub(super) fn show<K: Copy + Eq + AsIdSalt>(
        &mut self,
        ui: &Ui,
        opener: &Response,
        mut bar: Bar<'_, K>,
        selected: Option<K>,
    ) -> Option<Event<K>> {
        if self.open != Some(opener.id) {
            return None;
        }
        if self.explanation.is_none()
            && (keyboard::take(ui, Key::Escape) || keyboard::take(ui, Key::ArrowLeft))
        {
            if let Some(parent) = self.trail.pop() {
                self.pending = Some(parent);
            } else {
                self.close(ui, opener.id);
                return None;
            }
        }
        let mut parent = None;
        for &id in &self.trail {
            parent = Some(bar.name);
            let Some(child) = bar.submenu(id) else {
                self.close(ui, opener.id);
                return None;
            };
            bar = child;
        }
        let popup_id = Self::popup_id(opener.id);
        if self.explanation.is_none() {
            self.enter_commands(ui, opener, &bar, selected, popup_id);
        }
        let style = ui.style().clone();
        let popup = Popup::from_response(opener)
            .info(ViewTheme::detached_info(ui, UiKind::Menu))
            .id(popup_id)
            .kind(PopupKind::Menu)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .accessible_name(bar.name)
            .style(move |target: &mut egui::Style| target.clone_from(&style));
        let popup = if let Some(pos) = self.context {
            popup.at_position(pos)
        } else {
            popup
        };
        let mut reasons = Reasons {
            host: ui,
            menu: self.popup_rect,
            tooltip: None,
        };
        let frame = Frame::popup(ui.style());
        let screen = ui.ctx().content_rect();
        let margins = frame.total_margin().sum();
        let bounds = screen.size() - margins;
        let mut layout = ControlLayout::new(ui, ControlRole::Toolbar);
        let width = if self.context.is_some() {
            layout.size.gap = f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH) + 1.0;
            parent.map_or(layout.minimum.x, |name| {
                layout
                    .font
                    .size
                    .mul_add(2.0, Tile::new(ui, &layout, name, f32::INFINITY).size.x)
            })
        } else {
            ui.spacing().menu_width
        };
        let (popup, height) = if self.explanation.is_some() {
            (popup, bounds.y)
        } else {
            ReasonTooltip::fit_menu(ui, popup, &bar, bounds.y, layout.minimum.y.ceil())
        };
        let result = popup.show(|ui| {
            if let Some(page) = &mut self.explanation {
                if !page.show(ui, &bar, bounds) {
                    self.pending = Some(page.owner);
                    self.explanation = None;
                    ui.ctx().request_repaint();
                }
                return None;
            }
            let scroll = menu_area(ui, &bar, &layout, bounds, height, width, &reasons);
            let outer = ui.clip_rect();
            scroll
                .show(ui, |ui| {
                    let edge = f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH);
                    let clip = ui.clip_rect().expand2(egui::vec2(0.0, edge));
                    ui.set_clip_rect(clip.intersect(outer));
                    self.column(ui, &bar, parent, selected, &layout, &mut reasons)
                })
                .inner
        })?;
        self.record_bounds(ui, popup_id, result.response.rect);
        if result.response.should_close() || result.inner.is_some() {
            let target = if result.inner.is_some() {
                self.restore.take().unwrap_or(opener.id)
            } else {
                opener.id
            };
            self.close(ui, target);
        } else if let Some(tooltip) = reasons.tooltip {
            tooltip.show(ui, result.response.rect);
        }
        result.inner
    }

    fn record_bounds(&mut self, ui: &Ui, popup_id: Id, rect: Rect) {
        let visible = rect.intersect(ui.ctx().content_rect());
        ui.ctx().accesskit_node_builder(popup_id, |node| {
            node.set_bounds(crate::accesskit_bounds(visible));
            node.set_clips_children();
        });
        if self.popup_rect.replace(rect) != Some(rect) {
            ui.ctx().request_repaint();
        }
        if ui.memory(|mem| mem.has_focus(popup_id)) {
            // Register the focusable menu itself while no command has focus.
            ui.ctx().check_for_id_clash(popup_id, rect, "menu");
        }
    }

    fn column<K: Copy + Eq + AsIdSalt>(
        &mut self,
        ui: &mut Ui,
        bar: &Bar<'_, K>,
        parent: Option<&str>,
        selected: Option<K>,
        layout: &ControlLayout,
        reasons: &mut Reasons<'_>,
    ) -> Option<Event<K>> {
        if !ui.is_sizing_pass()
            && let Some(id) = self.pending.take()
        {
            keyboard::focus(ui, id);
        }
        let _moved = keyboard::navigate(ui, bar, true);
        let access = keyboard::access(ui, bar.id, bar.items);
        let stop = bar.menu_stop(ui, selected);
        ui.spacing_mut().item_spacing.y = layout.size.gap;
        if let Some(name) = parent
            && tile::back(ui, layout, bar.id, name)
        {
            self.pending = self.trail.pop();
            ui.ctx().request_repaint();
            return None;
        }
        let mut event = None;
        for (index, item) in bar.items.iter().enumerate() {
            let id = item::id(bar.id, item.key);
            let width = ui.available_width().max(layout.minimum.x);
            let mut entry = *item;
            if self.context.is_some() {
                entry.shortcut = None;
            }
            let tip = ReasonTooltip::for_item(reasons.host, id, entry.reason);
            let help = tip.as_ref().is_some_and(|tip| reasons.needs_button(tip));
            let MenuRow {
                mut tile,
                rect,
                help,
            } = MenuRow::allocate(ui, layout, &entry, width, help);
            tile.context = true;
            if index > 0 && item.separate {
                tile::separator(ui, rect, layout.size.gap, true);
            }
            let target = Target {
                id,
                rect,
                stop,
                role: item.role(Role::Menu),
                draggable: false,
            };
            let response = tile.show(ui, target, item, selected);
            if let Some(button) = help {
                if menu_row::requested(ui, layout, &response, button, bar.explain, item.label) {
                    self.explanation = Some(Explanation::new(id));
                    ui.ctx().request_repaint();
                }
            } else if let Some(tip) = tip
                && (response.contains_pointer()
                    || (reasons.tooltip.is_none() && response.has_focus()))
            {
                reasons.tooltip = Some(tip);
            }
            if !item.enabled && bar.menu_eligible(item) && ui.is_enabled() {
                if response.contains_pointer() && ui.input(|input| input.pointer.primary_clicked())
                {
                    keyboard::focus(ui, id);
                }
                ui.ctx()
                    .accesskit_node_builder(id, |node| node.add_action(Action::Focus));
            }
            if let Some(label) = item.close {
                let close = Tile::new(ui, layout, label, width);
                let (_, rect) = ui.allocate_space(egui::vec2(width, close.size.y));
                let target = Target {
                    id: id.with("close"),
                    rect,
                    stop: None,
                    role: Role::MenuItem,
                    draggable: false,
                };
                let mut command = Item::command((), label);
                command.enabled = item.enabled;
                if close.show(ui, target, &command, None).clicked()
                    || (response.has_focus() && keyboard::take(ui, Key::Delete))
                {
                    event = Some(Event::Close(item.key));
                }
            }
            let activated = response.clicked() || access == Some(id);
            if let Some(child) = bar.child(item) {
                if activated || (response.has_focus() && keyboard::take(ui, Key::ArrowRight)) {
                    self.trail.push(id);
                    self.pending = child.menu_stop(ui, None);
                    ui.ctx().request_repaint();
                }
            } else if activated {
                event = item.event();
            }
        }
        event
    }
}

fn menu_area<K: Copy + AsIdSalt>(
    ui: &mut Ui,
    bar: &Bar<'_, K>,
    layout: &ControlLayout,
    bounds: egui::Vec2,
    height: f32,
    mut width: f32,
    reasons: &Reasons<'_>,
) -> ScrollArea {
    let mut minimum_height = -layout.size.gap;
    for item in bar.items {
        let tile = Tile::button(ui, layout, item, Role::Menu);
        let owner = item::id(bar.id, item.key);
        let help = ReasonTooltip::for_item(reasons.host, owner, item.reason)
            .is_some_and(|tip| reasons.needs_button(&tip));
        let extra = if help {
            layout.minimum.x + layout.size.gap
        } else {
            0.0
        };
        width = width.max(tile.size.x + extra);
        minimum_height += tile.size.y + layout.size.gap;
        for text in item
            .close
            .into_iter()
            .chain(item.reason.and_then(item::Reason::inline))
        {
            let extra = Tile::new(ui, layout, text, f32::INFINITY);
            width = width.max(extra.size.x);
            minimum_height += extra.size.y + layout.size.gap;
        }
    }
    let width = width.min(bounds.x.floor()).max(layout.minimum.x);
    ui.set_width(width);
    // Retain a compact scroll area if even unwrapped rows cannot fit.
    if height >= minimum_height && height > ui.available_height() {
        ui.set_max_height(height);
    }
    ScrollArea::vertical()
        .id_salt(bar.id)
        .max_height(height.max(0.0))
        .min_scrolled_height(layout.minimum.y.min(height.max(0.0)))
        .animated(false)
}
