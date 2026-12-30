use egui::accesskit::{Action, ActionData, Role, ScrollUnit};
use egui::emath::GuiRounding;
use egui::{Id, Rect, ScrollArea, Shape, Stroke, Ui, Vec2};
use flieder_design::ControlRole;

use super::Item;
use super::face::Face;
use super::item::Kind;
use super::tile::Tile;
use crate::ControlLayout;

pub(super) fn reveal(ui: &Ui, title: Rect) {
    let clip = ui.clip_rect();
    let tolerance = 0.5 / ui.ctx().pixels_per_point();
    let clipped =
        title.left() < clip.left() - tolerance || title.right() > clip.right() + tolerance;
    if clipped && (title.width() <= clip.width() || !clip.intersects(title)) {
        ui.scroll_to_rect(title, Some(egui::Align::Center));
    }
}

/// Logical space shared by a menu bar, fixed controls and a scrollable task.
#[derive(Clone, Copy, Debug)]
pub struct MenuSpace {
    /// Width and height after zoom and window insets, including the menu.
    pub available: Vec2,
    /// Height reserved for fixed controls, status and their surrounding gaps.
    pub fixed_height: f32,
    /// Height to leave for work, at least one full control target.
    pub content_height: f32,
}

#[derive(Clone, Copy)]
pub(super) enum Presentation {
    Overflow,
    Titles(MenuSpace),
    Panels,
    PanelTitles,
}

impl Presentation {
    pub(super) const fn is_panel(self) -> bool {
        matches!(self, Self::Panels | Self::PanelTitles)
    }

    pub(super) fn surface(self, ui: &Ui, rect: Rect) -> [Shape; 2] {
        let colours = crate::workspace::colours(ui);
        let fill = if self.is_panel() {
            ui.visuals().window_fill
        } else {
            colours.header
        };
        [
            Shape::rect_filled(rect, 0.0, fill),
            Shape::hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0, colours.divider),
            ),
        ]
    }
}

pub(super) struct Button {
    pub tile: Tile,
    pub offset: Vec2,
    width: f32,
}

pub(super) struct Strip {
    pub buttons: Vec<Button>,
    pub size: Vec2,
    pub layout: ControlLayout,
    pub role: Role,
}

impl Strip {
    pub(super) fn measure<K: Eq>(
        ui: &Ui,
        items: &[Item<'_, K>],
        role: Role,
        selected: Option<&K>,
        presentation: Presentation,
    ) -> Self {
        let control = match (role, presentation) {
            (Role::TabList, kind) if kind.is_panel() => ControlRole::PanelTab,
            (Role::TabList, _) => ControlRole::WorkspaceTab,
            _ => ControlRole::Toolbar,
        };
        let layout = ControlLayout::new(ui, control);
        let buttons = items
            .iter()
            .map(|item| {
                let tile = if role == Role::TabList && matches!(item.kind, Kind::Tab) {
                    let face = if presentation.is_panel() {
                        Face::Panel
                    } else {
                        Face::Workspace
                    };
                    Tile::with_label(ui, &layout, item, Some(face), selected == Some(&item.key))
                } else {
                    Tile::button(ui, &layout, item, role)
                };
                let mut width = tile.size.x;
                if item.close.is_some() {
                    width += layout.size.gap + layout.minimum.x;
                }
                Button {
                    tile,
                    width,
                    offset: Vec2::ZERO,
                }
            })
            .collect();
        Self {
            buttons,
            size: Vec2::ZERO,
            layout,
            role,
        }
    }

    pub(super) fn can_scroll_tabs(&self, width: f32) -> bool {
        self.role == Role::TabList
            && self.buttons.iter().all(|button| button.width <= width)
            && self
                .buttons
                .iter()
                .zip(self.buttons.iter().skip(1))
                .any(|(a, b)| a.width + self.layout.size.gap + b.width <= width)
    }

    pub(super) fn background(&self, ui: &Ui, presentation: Presentation) {
        if self.role == Role::Toolbar || matches!(presentation, Presentation::PanelTitles) {
            return;
        }
        let area = ui.available_rect_before_wrap();
        let size = egui::vec2(
            area.width().min(ui.clip_rect().width()).max(self.size.x),
            self.size.y,
        );
        let rect = Rect::from_min_size(area.min, size);
        ui.painter().extend(presentation.surface(ui, rect));
    }

    pub(super) fn arrange(&mut self, width: f32) {
        let gap = self.layout.size.gap;
        let mut cursor = Vec2::ZERO;
        self.size = Vec2::ZERO;
        for button in &mut self.buttons {
            if cursor.x > 0.0 && cursor.x + button.width > width {
                cursor = egui::vec2(0.0, self.size.y + gap);
            }
            button.offset = cursor;
            self.size.x = self.size.x.max(cursor.x + button.width);
            self.size.y = self.size.y.max(cursor.y + button.tile.size.y);
            cursor.x += button.width + gap;
        }
    }

    pub(super) fn responsive<R>(
        mut self,
        ui: &mut Ui,
        id: Id,
        space: Option<MenuSpace>,
        draw: impl FnOnce(&mut Ui, Self) -> R,
    ) -> R {
        let mut width = ui.available_width().max(0.0);
        if let Some(space) = space {
            width = space.available.x.min(width).max(0.0);
            let budget = space.available.y.min(ui.available_height())
                - space.fixed_height.max(0.0)
                - space.content_height.max(self.layout.minimum.y)
                - ui.spacing().item_spacing.y;
            self.arrange(width);
            if self.size.x <= width && self.size.y <= budget {
                return draw(ui, self);
            }
        }
        self.arrange(f32::INFINITY);
        if self.size.x <= width {
            return draw(ui, self);
        }
        let tabs = self.role == Role::TabList;
        if tabs {
            // Match the physical pixel grid used by the scroll area's translated origin.
            let scale = ui.pixels_per_point();
            for button in &mut self.buttons {
                button.offset.x = button.offset.x.round_to_pixels(scale);
            }
            if let Some(last) = self.buttons.last() {
                self.size.x = last.offset.x + last.width;
            }
        }
        let enabled = tabs && ui.is_enabled() && ui.memory(|m| m.allows_interaction(ui.layer_id()));
        let area = ScrollArea::horizontal()
            .id_salt(id.with("titles"))
            .min_scrolled_width(0.0)
            .max_width(width)
            .animated(false)
            .show_viewport(ui, |ui, viewport| {
                if enabled {
                    assistive_scroll(ui, id, viewport.width(), self.layout.minimum.x);
                }
                (draw(ui, self), viewport.left())
            });
        let (result, rendered) = area.inner;
        if tabs {
            let limit = (area.content_size.x - area.inner_rect.width()).max(0.0);
            // The final scroll state can already refer to the next frame.
            let offset = rendered.clamp(0.0, limit);
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_clips_children();
                node.set_scroll_x_min(0.0);
                node.set_scroll_x_max(limit.into());
                node.set_scroll_x(offset.into());
                if enabled && limit > 0.0 {
                    node.add_child_action(Action::ScrollIntoView);
                    if offset > 0.0 {
                        node.add_action(Action::ScrollLeft);
                    }
                    if offset < limit {
                        node.add_action(Action::ScrollRight);
                    }
                }
            });
        }
        result
    }
}

fn assistive_scroll(ui: &Ui, id: Id, page: f32, item: f32) {
    let mut delta = 0.0;
    ui.input_mut(|input| {
        input.consume_accesskit_action_requests(id, |request| {
            let step = if matches!(request.data, Some(ActionData::ScrollUnit(ScrollUnit::Item))) {
                item.min(page)
            } else {
                page
            };
            if request.action == Action::ScrollLeft {
                delta += step;
            } else if request.action == Action::ScrollRight {
                delta -= step;
            } else {
                return false;
            }
            true
        });
    });
    if delta != 0.0 {
        ui.scroll_with_delta(egui::vec2(delta, 0.0));
    }
}
