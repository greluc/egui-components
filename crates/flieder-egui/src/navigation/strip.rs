use egui::accesskit::Role;
use egui::{ScrollArea, Ui, Vec2};
use flieder_design::ControlRole;

use super::Item;
use super::face::Face;
use super::item::Kind;
use super::tile::Tile;
use crate::ControlLayout;

pub(super) fn reveal(ui: &Ui, title: egui::Rect) {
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
            (Role::TabList, Presentation::Panels) => ControlRole::PanelTab,
            (Role::TabList, _) => ControlRole::WorkspaceTab,
            _ => ControlRole::Toolbar,
        };
        let layout = ControlLayout::new(ui, control);
        let buttons = items
            .iter()
            .map(|item| {
                let tile = if role == Role::TabList && matches!(item.kind, Kind::Tab) {
                    let face = if matches!(presentation, Presentation::Panels) {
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
        if self.role == Role::Toolbar {
            return;
        }
        let area = ui.available_rect_before_wrap();
        let size = egui::vec2(
            area.width().min(ui.clip_rect().width()).max(self.size.x),
            self.size.y,
        );
        let rect = egui::Rect::from_min_size(area.min, size);
        let colours = crate::workspace::colours(ui);
        let fill = if self.role == Role::MenuBar || matches!(presentation, Presentation::Panels) {
            colours.header
        } else {
            ui.visuals().panel_fill
        };
        ui.painter().rect_filled(rect, 0.0, fill);
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            egui::Stroke::new(1.0, colours.divider),
        );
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
        id: egui::Id,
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
        ScrollArea::horizontal()
            .id_salt(id.with("titles"))
            .min_scrolled_width(0.0)
            .max_width(width)
            .animated(false)
            .show(ui, |ui| draw(ui, self))
            .inner
    }
}
