use std::sync::Arc;

use egui::accesskit::Role;
use egui::epaint::text::Glyph;
use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, Galley, Id, Rect, Response, Shape, Stroke, StrokeKind, Ui, Vec2};
use flieder_design::metrics;

use super::face::Face;
use super::item::{Kind, Reason};
use super::target::{self, Target};
use super::{Item, Priority};
#[cfg(feature = "icons")]
use crate::icons::IconSize;
use crate::{ControlLayout, ViewTheme, appearance};
#[cfg(feature = "icons")]
use egui::{Image, TextureHandle};

pub(super) fn separator(ui: &Ui, rect: Rect, gap: f32, vertical: bool) {
    let points = if vertical {
        let edge = rect.translate(egui::vec2(0.0, -gap * 0.5));
        [edge.left_top(), edge.right_top()]
    } else {
        let edge = rect.translate(egui::vec2(-gap * 0.5, 0.0));
        [edge.left_top(), edge.left_bottom()]
    };
    ui.painter()
        .line_segment(points, ui.visuals().widgets.noninteractive.bg_stroke);
}

pub(super) struct Tile {
    pub(super) size: Vec2,
    text: Arc<Galley>,
    pub(super) face: Option<Face>,
    #[cfg(feature = "icons")]
    leading: f32,
    padding: Vec2,
    chevron: f32,
    shortcut: Option<Arc<Galley>>,
    reason: Option<Arc<Galley>>,
    stacked: bool,
    pub(super) context: bool,
    #[cfg(feature = "icons")]
    icon: Option<TextureHandle>,
}

impl Tile {
    pub(super) fn new(ui: &Ui, layout: &ControlLayout, label: &str, width: f32) -> Self {
        let padding = layout.padding * 2.0;
        let text = ui.painter().layout(
            label.to_owned(),
            layout.font.clone(),
            Color32::PLACEHOLDER,
            (width - padding.x).max(1.0),
        );
        let size = (text.size() + padding).ceil().max(layout.minimum);
        Self {
            size,
            text,
            chevron: 0.0,
            face: None,
            #[cfg(feature = "icons")]
            leading: 0.0,
            padding: layout.padding,
            shortcut: None,
            reason: None,
            stacked: false,
            context: false,
            #[cfg(feature = "icons")]
            icon: None,
        }
    }

    pub(super) fn with_label<K>(
        ui: &Ui,
        layout: &ControlLayout,
        item: &Item<'_, K>,
        face: Option<Face>,
        active: bool,
    ) -> Self {
        let mut tile = Self::new(ui, layout, item.label, f32::INFINITY);
        tile.face = face;
        if matches!(face, Some(Face::Panel | Face::Primary | Face::Workspace)) {
            let mut font = crate::typography::semibold(ui.style());
            font.size = layout.font.size;
            let bold =
                ui.painter()
                    .layout_no_wrap(item.label.to_owned(), font, Color32::PLACEHOLDER);
            tile.size = tile.size.max((bold.size() + layout.padding * 2.0).ceil());
            if active {
                tile.text = bold;
            }
        }
        #[cfg(feature = "icons")]
        if let Some(icon) = item.icon
            && let Ok(texture) = icon.texture(ui, IconSize::Medium)
        {
            tile.icon = Some(texture);
            tile.leading = IconSize::Medium.points() + layout.size.gap;
            tile.size.x += tile.leading;
            tile.size.y = tile.size.y.max(IconSize::Medium.points());
        }
        if face == Some(Face::Panel) {
            let width = ui.available_width().floor().max(layout.minimum.x);
            tile.size.x = tile.size.x.min(width);
        }
        tile
    }

    pub(super) const fn is_tab(&self) -> bool {
        matches!(self.face, Some(Face::Panel | Face::Workspace))
    }

    pub(super) fn fit_tab(&mut self, ui: &Ui, layout: &ControlLayout, rect: Rect) {
        let width = rect.intersect(ui.clip_rect()).width();
        let required = self.padding.x.mul_add(2.0, self.text.size().x);
        #[cfg(feature = "icons")]
        let required = required + self.leading;
        if width <= 0.0 || width >= required {
            return;
        }
        // Keep the title distinguishable from an adjacent ellipsis menu.
        let initial = self
            .text
            .rows
            .first()
            .and_then(|row| row.glyphs.first())
            .map_or(0.0, Glyph::max_x);
        let font = self
            .text
            .job
            .sections
            .first()
            .map_or(&layout.font, |section| &section.format.font_id);
        let ellipsis = ui.fonts_mut(|fonts| fonts.glyph_width(font, '…'));
        let prefix = (initial + ellipsis).ceil().min(self.text.size().x);
        let content = self.padding.x.mul_add(-2.0, width).max(prefix.min(width));
        #[cfg(feature = "icons")]
        let content = if self.leading + prefix > content {
            self.leading = 0.0;
            if self.face == Some(Face::Workspace)
                && self.icon.is_some()
                && width >= IconSize::Medium.points()
            {
                return;
            }
            self.icon = None;
            content
        } else {
            content - self.leading
        };
        if self.text.size().x > content {
            let mut job = (*self.text.job).clone();
            job.wrap = TextWrapping::truncate_at_width(content);
            if content < prefix {
                job.wrap.overflow_character = None;
            }
            self.text = ui.painter().layout_job(job);
        }
    }

    fn content(&self, ui: &Ui, rect: Rect, ink: Color32) {
        let rect = if self.is_tab() {
            let visible = rect.intersect(ui.clip_rect());
            if !visible.is_positive() {
                return;
            }
            Rect::from_x_y_ranges(visible.x_range(), rect.y_range())
        } else {
            rect
        };
        #[cfg(feature = "icons")]
        if let Some(texture) = &self.icon {
            let mut caption = rect;
            let (centre, size) = if self.leading > 0.0 {
                let side = IconSize::Medium.points();
                let offset = (self.leading + self.text.size().x - side) * 0.5;
                caption.min.x += self.leading;
                (rect.center() - egui::vec2(offset, 0.0), side)
            } else if self.is_tab() {
                (rect.center(), IconSize::Medium.points())
            } else {
                (rect.center(), IconSize::Large.points())
            };
            let area = Rect::from_center_size(centre, Vec2::splat(size));
            Image::from_texture((texture.id(), area.size()))
                .tint(ink)
                .paint_at(ui, area);
            if self.leading > 0.0 {
                self.caption(ui, caption, ink);
            }
            return;
        }
        self.caption(ui, rect, ink);
    }

    pub(super) fn button<K>(
        ui: &Ui,
        layout: &ControlLayout,
        item: &Item<'_, K>,
        role: Role,
    ) -> Self {
        #[cfg(feature = "icons")]
        if role == Role::Toolbar
            && let Some(icon) = item.icon
            && let Ok(texture) = icon.texture(ui, IconSize::Large)
        {
            let mut tile = Self::new(ui, layout, "", f32::INFINITY);
            tile.size = layout.minimum;
            tile.icon = Some(texture);
            return tile;
        }
        if role == Role::MenuBar || !matches!(item.kind, Kind::Submenu(_)) {
            Self::new(ui, layout, item.label, f32::INFINITY)
        } else {
            let mut tile = Self::trigger(ui, layout, item.label, f32::INFINITY);
            tile.size.x += tile.chevron;
            tile
        }
    }

    pub(super) fn menu<K>(ui: &Ui, layout: &ControlLayout, item: &Item<'_, K>, width: f32) -> Self {
        let padding = layout.padding * 2.0;
        let submenu = matches!(item.kind, Kind::Submenu(_));
        let chevron = if submenu { layout.font.size } else { 0.0 };
        let mut tile = Self::new(ui, layout, item.label, width - chevron);
        let content = (width - padding.x).max(1.0);
        if submenu {
            tile.chevron = -chevron;
        } else if let Some(shortcut) = item.shortcut {
            let text = ui.painter().layout(
                shortcut.to_owned(),
                layout.font.clone(),
                Color32::PLACEHOLDER,
                content,
            );
            if text.size().x + tile.text.size().x + layout.size.gap > content {
                tile.stacked = true;
                tile.size.y = (tile.text.size().y + text.size().y + padding.y)
                    .ceil()
                    .max(layout.minimum.y);
            }
            tile.shortcut = Some(text);
        }
        if let Some(Reason::Inline(reason)) = item.reason {
            let text = ui.painter().layout(
                reason.to_owned(),
                layout.font.clone(),
                Color32::PLACEHOLDER,
                content,
            );
            tile.size.y += text.size().y.ceil();
            tile.reason = Some(text);
        }
        tile
    }

    pub(super) fn trigger(ui: &Ui, layout: &ControlLayout, label: &str, width: f32) -> Self {
        let chevron = layout.font.size;
        let mut tile = Self::new(ui, layout, label, f32::INFINITY);
        let content = layout.padding.x.mul_add(-2.0, width - chevron).max(1.0);
        if tile.text.size().x > content {
            let mut job = LayoutJob::simple(
                label.to_owned(),
                layout.font.clone(),
                Color32::PLACEHOLDER,
                content,
            );
            job.wrap = TextWrapping::truncate_at_width(content);
            tile.text = ui.painter().layout_job(job);
            tile.size = layout.minimum;
        }
        tile.chevron = chevron;
        tile
    }

    pub(super) fn show<K: Copy + Eq>(
        &self,
        ui: &Ui,
        target: Target,
        item: &Item<'_, K>,
        selected: Option<K>,
    ) -> Response {
        self.show_on(ui, target, target.rect, item, selected)
    }

    pub(super) fn show_on<K: Copy + Eq>(
        &self,
        ui: &Ui,
        target: Target,
        surface: Rect,
        item: &Item<'_, K>,
        selected: Option<K>,
    ) -> Response {
        let active = match item.kind {
            Kind::Tab => selected.as_ref() == Some(&item.key),
            Kind::Check(checked) | Kind::Radio(checked) => checked,
            Kind::Command | Kind::Submenu(_) => false,
        };
        let response = target.interact(ui, item, active);
        self.paint(ui, &response, surface, active, item);
        #[cfg(feature = "icons")]
        let icon_only = self.icon.is_some() && self.leading == 0.0;
        #[cfg(not(feature = "icons"))]
        let icon_only = false;
        let response = if icon_only
            || (self.is_tab()
                && (self.text.elided
                    || surface.intersect(ui.clip_rect()).width() < surface.width()))
            || (target.role == Role::Button && item.shortcut.is_some())
        {
            response.on_hover_ui(|ui| {
                ui.label(item.label);
                if let Some(shortcut) = item.shortcut {
                    ui.label(shortcut);
                }
            })
        } else {
            response
        };
        target::paint_focus(ui, &response, surface, target.role);
        response
    }

    fn caption(&self, ui: &Ui, mut rect: Rect, ink: Color32) {
        let painter = ui.painter();
        if let Some(reason) = &self.reason {
            rect.max.y -= reason.size().y.ceil();
            let padding = self.padding;
            painter.galley(
                rect.left_bottom() + egui::vec2(padding.x, -padding.y),
                Arc::clone(reason),
                ink,
            );
        }
        let offset = egui::vec2(self.chevron.abs() * 0.5, 0.0);
        if let Some(shortcut) = &self.shortcut {
            let padding = self.padding.x;
            let dy = if self.stacked {
                shortcut.size().y * 0.5
            } else {
                0.0
            };
            let text_y = self.text.size().y.mul_add(-0.5, rect.center().y - dy);
            let shortcut_y = if self.stacked {
                text_y + self.text.size().y
            } else {
                shortcut.size().y.mul_add(-0.5, rect.center().y)
            };
            painter.galley(
                egui::pos2(rect.left() + padding, text_y),
                Arc::clone(&self.text),
                ink,
            );
            painter.galley(
                egui::pos2(rect.right() - padding - shortcut.size().x, shortcut_y),
                Arc::clone(shortcut),
                ink,
            );
        } else if self.context {
            let start = rect.left_center() + egui::vec2(self.padding.x, -self.text.rect.center().y);
            painter.galley(start, Arc::clone(&self.text), ink);
        } else {
            let position = rect.center() - offset - self.text.rect.center().to_vec2();
            if self.is_tab() {
                let bounds = self.text.mesh_bounds.translate(position.to_vec2());
                if bounds.left() < rect.left() || bounds.right() > rect.right() {
                    return;
                }
            }
            painter.galley(position, Arc::clone(&self.text), ink);
        }
        if self.chevron != 0.0 {
            let centre = rect.right_center() - offset - egui::vec2(self.padding.x, 0.0);
            let half = self.chevron.abs() * 0.25;
            let point = |x, y| {
                if self.chevron > 0.0 {
                    centre + egui::vec2(x, y)
                } else {
                    centre + egui::vec2(y, x)
                }
            };
            painter.add(Shape::line(
                vec![
                    point(-half, -half * 0.5),
                    point(0.0, half * 0.5),
                    point(half, -half * 0.5),
                ],
                Stroke::new(2.0, ink),
            ));
        }
    }

    fn paint<K>(&self, ui: &Ui, response: &Response, rect: Rect, active: bool, item: &Item<'_, K>) {
        let visuals = ui.style().interact(response);
        let painter = ui.painter();
        let enabled = item.enabled && ui.is_enabled();
        let ink = self.face.map_or_else(
            || {
                let (fill, ink) = if active {
                    ViewTheme::controls(ui.stack()).map_or_else(
                        || {
                            (
                                ui.visuals()
                                    .table
                                    .selected_row_fill
                                    .unwrap_or_else(|| ui.visuals().widgets.active.bg_fill),
                                ui.visuals().text_color(),
                            )
                        },
                        |pack| {
                            (
                                appearance::colour(pack.selection.fill),
                                appearance::colour(pack.selection.ink),
                            )
                        },
                    )
                } else {
                    (visuals.weak_bg_fill, visuals.text_color())
                };
                if !self.context
                    || active
                    || response.hovered()
                    || response.is_pointer_button_down_on()
                {
                    painter.rect(
                        rect,
                        visuals.corner_radius,
                        fill,
                        visuals.bg_stroke,
                        StrokeKind::Inside,
                    );
                }
                ink
            },
            |face| face.paint(ui, response, rect, active, enabled),
        );
        let ink = if enabled && item.priority == Priority::Destructive {
            ui.visuals().error_fg_color
        } else {
            ink
        };
        self.content(ui, rect, ink);
        let edge = rect.shrink(4.0);
        if active && matches!(self.face, None | Some(Face::Primary)) {
            painter.line_segment(
                [edge.left_bottom(), edge.right_bottom()],
                Stroke::new(f32::from(metrics::SELECTION_WIDTH), ink),
            );
        }
        if !enabled {
            painter.extend(Shape::dashed_line(
                &[edge.left_top(), edge.right_top()],
                Stroke::new(1.0, ink),
                4.0,
                3.0,
            ));
        }
    }
}

pub(super) fn back(ui: &mut Ui, layout: &ControlLayout, bar: Id, name: &str) -> bool {
    let id = bar.with("back");
    let width = ui.available_width().max(layout.minimum.x);
    let tile = Tile::new(ui, layout, name, layout.font.size.mul_add(-2.0, width));
    let (_, rect) = ui.allocate_space(egui::vec2(width, tile.size.y));
    let target = Target {
        id,
        rect,
        stop: None,
        role: Role::MenuItem,
        draggable: false,
    };
    let item = Item::command((), name);
    let response = tile.show(ui, target, &item, None);
    let origin = rect.left_center() + egui::vec2(layout.padding.x, 0.0);
    let size = layout.font.size * 0.4;
    let points = vec![
        origin + egui::vec2(size, -size),
        origin,
        origin + egui::vec2(size, size),
    ];
    ui.painter().add(Shape::line(
        points,
        Stroke::new(2.0, ui.style().interact(&response).text_color()),
    ));
    response.clicked()
}

pub(super) fn close(
    ui: &Ui,
    layout: &ControlLayout,
    tab: &Response,
    label: &str,
    enabled: bool,
    rect: Rect,
) -> bool {
    let id = tab.id.with("close");
    let mut button = Item::command((), label);
    button.enabled = enabled;
    let tile = Tile::new(ui, layout, "", rect.width());
    let target = Target {
        id,
        rect,
        stop: None,
        role: Role::Button,
        draggable: false,
    };
    let surface = layout.surface(rect);
    let response = tile.show_on(ui, target, surface, &button, None);
    let mark = Rect::from_center_size(surface.center(), Vec2::splat(layout.font.size * 0.75));
    let stroke = Stroke::new(2.0, ui.style().interact(&response).text_color());
    ui.painter()
        .line_segment([mark.left_top(), mark.right_bottom()], stroke);
    ui.painter()
        .line_segment([mark.left_bottom(), mark.right_top()], stroke);
    let clicked = response.on_hover_text(label).clicked();
    if clicked {
        tab.request_focus();
    }
    clicked || (enabled && tab.has_focus() && super::keyboard::take(ui, egui::Key::Delete))
}
