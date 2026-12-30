use egui::accesskit::{HasPopup, Role};
use egui::{AsIdSalt, Id, Key, Memory, PointerButton, Rect, Ui, UiBuilder, Vec2, vec2};
use flieder_design::ControlRole;

use super::face::Face;
use super::item::{self, Kind};
use super::menu::Menu;
use super::target::Target;
use super::tile::{self, Tile};
use super::{Bar, Event, Item, Priority, keyboard};
use crate::ControlLayout;

struct Command<'a, K> {
    item: Item<'a, K>,
    tile: Option<Tile>,
}

impl<'a, K: Copy> Command<'a, K> {
    fn new(ui: &Ui, layout: &ControlLayout, item: Item<'a, K>, primary: &mut bool) -> Self {
        let eligible = !matches!(item.kind, Kind::Submenu(_) | Kind::Tab)
            && !matches!(item.priority, Priority::Occasional | Priority::Destructive)
            && item.reason.is_none();
        let tile = eligible.then(|| {
            let main = item.priority == Priority::Primary && !*primary;
            *primary |= main;
            Tile::with_label(ui, layout, &item, main.then_some(Face::Primary), main)
        });
        Self { item, tile }
    }
}

struct Row<'a, K> {
    direct: Vec<(Item<'a, K>, Tile)>,
    overflow: Vec<Item<'a, K>>,
    trigger: Tile,
    size: Vec2,
    gap: f32,
}

impl<'a, K: Copy + Eq + AsIdSalt> Row<'a, K> {
    fn measure(ui: &Ui, items: &[Item<'a, K>], primary: &mut bool) -> Self {
        let layout = ControlLayout::new(ui, ControlRole::Toolbar);
        let gap = layout.size.gap;
        let trigger = Tile::new(ui, &layout, "", f32::INFINITY);
        let mut commands: Vec<_> = items
            .iter()
            .map(|&item| Command::new(ui, &layout, item, primary))
            .collect();
        let width = ui.available_width();
        let fits = commands
            .iter()
            .try_fold(vec2(-gap, layout.minimum.y), |size, command| {
                let tile = command.tile.as_ref()?;
                let next = size.x + gap + tile.size.x;
                (next <= width).then_some(vec2(next, size.y.max(tile.size.y)))
            });
        let mut size = fits.unwrap_or(trigger.size);
        if fits.is_none() {
            for main in [true, false] {
                for command in &mut commands {
                    if let Some(tile) = &command.tile
                        && (tile.face == Some(Face::Primary)) == main
                    {
                        let next = size.x + gap + tile.size.x;
                        if next <= width {
                            size = vec2(next, size.y.max(tile.size.y));
                        } else {
                            command.tile = None;
                        }
                    }
                }
            }
        }
        let mut direct = Vec::new();
        let mut overflow = Vec::new();
        for command in commands {
            if let Some(tile) = command.tile {
                direct.push((command.item, tile));
            } else {
                overflow.push(command.item);
            }
        }
        Self {
            direct,
            overflow,
            trigger,
            size,
            gap,
        }
    }

    fn stops(&self, id: Id) -> impl DoubleEndedIterator<Item = Id> + Clone {
        self.direct
            .iter()
            .filter(|(item, _)| item.enabled)
            .map(move |(entry, _)| item::id(id, entry.key))
            .chain((!self.overflow.is_empty()).then_some(id.with("overflow")))
    }

    fn route(&self, ui: &Ui, bar: &Bar<'_, K>, menu: &mut Menu) -> Option<Id> {
        let trigger = bar.id.with("overflow");
        let stops = self.stops(bar.id);
        let first = stops.clone().next();
        if !ui.is_enabled() || !ui.memory(|m| m.allows_interaction(ui.layer_id())) {
            menu.dismiss();
            return first;
        }
        if menu.take_tab(ui) {
            menu.dismiss();
            keyboard::focus(ui, trigger);
        }
        let focused = ui.memory(Memory::focused);
        let direct = |id| id != trigger && stops.clone().any(|button| button == id);
        let restore = if first.is_some() && keyboard::take(ui, Key::F6) {
            first
        } else if focused == Some(trigger) {
            menu.collapsed
                .filter(|&id| direct(id))
                .or_else(|| first.filter(|_| self.overflow.is_empty()))
        } else {
            None
        };
        if let Some(id) = restore {
            menu.dismiss();
            menu.collapsed = None;
            keyboard::focus(ui, id);
        } else if let Some(id) = focused
            && self.overflow.iter().any(|i| item::id(bar.id, i.key) == id)
        {
            menu.collapsed = Some(id);
            if menu.open.is_none() {
                keyboard::focus(ui, trigger);
            }
        } else if self.overflow.is_empty() || focused.is_some_and(direct) {
            menu.dismiss();
            menu.collapsed = None;
        }
        let _moved = keyboard::navigate_stops(ui, stops.clone(), false);
        let focused = ui.memory(Memory::focused);
        stops.into_iter().find(|id| Some(*id) == focused).or(first)
    }

    fn show(
        mut self,
        ui: &mut Ui,
        bar: Bar<'a, K>,
        more: &str,
        trailing: bool,
        menu: &mut Menu,
    ) -> Option<Event<K>> {
        let stop = self.route(ui, &bar, menu);
        let (_, area) = ui.allocate_space(vec2(ui.available_width().max(self.size.x), self.size.y));
        let mut x = area.left();
        let mut spare = (area.width() - self.size.x).max(0.0);
        let mut event = None;
        for (index, (item, tile)) in self.direct.iter().enumerate() {
            let split = (index == 0 && trailing) || item.separate;
            let extra = if split {
                std::mem::take(&mut spare)
            } else {
                0.0
            };
            x += extra;
            let rect = Rect::from_min_size(egui::pos2(x, area.top()), tile.size);
            let target = Target {
                id: item::id(bar.id, item.key),
                rect,
                stop,
                role: item.role(Role::Toolbar),
                draggable: false,
            };
            if index > 0 && item.separate && extra < self.gap {
                tile::separator(ui, rect, self.gap, false);
            }
            if tile.show(ui, target, item, None).clicked() && event.is_none() {
                menu.dismiss();
                menu.collapsed = None;
                event = item.event();
            }
            x = rect.right() + self.gap;
        }
        if self.overflow.is_empty() {
            return event;
        }
        let hidden = Bar {
            name: more,
            items: &self.overflow,
            ..bar
        };
        let id = hidden.id.with("overflow");
        let rect = Rect::from_min_size(
            egui::pos2(area.right() - self.trigger.size.x, area.top()),
            self.trigger.size,
        );
        let target = Target {
            id,
            rect,
            stop,
            role: Role::Button,
            draggable: false,
        };
        self.trigger.face = Some(Face::Title {
            open: menu.open == Some(id),
        });
        let response = self
            .trigger
            .show(ui, target, &Item::command((), more), None);
        for offset in [-6.0, 0.0, 6.0] {
            ui.painter().circle_filled(
                rect.center() + vec2(offset, 0.0),
                1.5,
                ui.visuals().text_color(),
            );
        }
        if event.is_none()
            && (response.clicked()
                || (menu.open != Some(id)
                    && response.has_focus()
                    && keyboard::take(ui, Key::ArrowDown)))
        {
            let start = if !bar.preselect && response.clicked_by(PointerButton::Primary) {
                None
            } else {
                menu.collapsed
                    .filter(|&target| {
                        hidden.items.iter().any(|entry| {
                            item::id(bar.id, entry.key) == target && hidden.menu_eligible(entry)
                        })
                    })
                    .or_else(|| hidden.menu_stop(ui, None))
            };
            menu.toggle(id, start);
        }
        let choice = menu.show(ui, &response, hidden, None);
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_has_popup(HasPopup::Menu);
            node.set_expanded(menu.open == Some(id));
        });
        event.or(choice)
    }
}

impl<K: Copy + Eq + AsIdSalt> Bar<'_, K> {
    pub(crate) const fn group_id(&self) -> Id {
        self.id
    }

    pub(crate) fn commands(
        self,
        ui: &mut Ui,
        more: &str,
        primary: &mut bool,
        trailing: bool,
    ) -> Option<Event<K>> {
        let mut menu = Menu::take(ui, self.id);
        if self.items.is_empty() {
            return None;
        }
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_role(Role::Toolbar)
            .accessibility_label(self.name);
        let result = ui
            .scope_builder(group, |ui| {
                Row::measure(ui, self.items, primary).show(ui, self, more, trailing, &mut menu)
            })
            .inner;
        menu.store(ui, self.id);
        result
    }
}
