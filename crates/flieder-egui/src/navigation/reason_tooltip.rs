use std::sync::Arc;

use egui::{
    Area, AsIdSalt, FontSelection, Frame, Galley, Id, Label, Memory, Order, Popup, Pos2, Rect,
    RectAlign, Sense, Ui, UiKind, Vec2,
};

use super::Bar;
use super::item::{self, Reason};

pub(super) struct ReasonTooltip {
    owner: Id,
    text: Arc<Galley>,
    size: Vec2,
}

pub(super) struct Reasons<'ui> {
    pub(super) host: &'ui Ui,
    pub(super) menu: Option<Rect>,
    pub(super) tooltip: Option<ReasonTooltip>,
}

impl Reasons<'_> {
    pub(super) fn needs_button(&self, tip: &ReasonTooltip) -> bool {
        self.menu
            .is_some_and(|menu| tip.position(self.host, menu).is_none())
    }
}

impl ReasonTooltip {
    pub(super) fn for_item(ui: &Ui, owner: Id, reason: Option<Reason<'_>>) -> Option<Self> {
        let Reason::Tooltip(text) = reason? else {
            return None;
        };
        let margins = frame(ui).total_margin().sum();
        let text = layout(ui, text, ui.ctx().content_rect().width() - margins.x);
        let size = (text.size() + margins).ceil();
        Some(Self { owner, text, size })
    }

    pub(super) fn fit_menu<'popup, K: Copy + AsIdSalt>(
        ui: &Ui,
        popup: Popup<'popup>,
        bar: &Bar<'_, K>,
        available: f32,
        minimum: f32,
    ) -> (Popup<'popup>, f32) {
        if !bar
            .items
            .iter()
            .any(|entry| matches!(entry.reason, Some(Reason::Tooltip(_))))
        {
            return (popup, available);
        }
        let Some(rect) = popup.get_popup_rect() else {
            return (popup, available);
        };
        let screen = ui.ctx().content_rect();
        let top_left = rect
            .min
            .clamp(screen.min, screen.max - rect.size().min(screen.size()));
        let free_width =
            (top_left.x - screen.left()).max(screen.right() - top_left.x - rect.width());
        let margins = frame(ui).total_margin().sum();
        let gap = ui.spacing().item_spacing.y;
        if free_width >= ui.spacing().tooltip_width + margins.x + gap {
            return (popup, available);
        }
        let above = top_left.y - screen.top();
        let minimum = ui
            .memory(Memory::focused)
            .filter(|&id| {
                bar.items
                    .iter()
                    .any(|entry| item::id(bar.id, entry.key) == id)
            })
            .and_then(|id| ui.ctx().read_response(id))
            .map_or(minimum, |row| minimum.max(row.rect.height().ceil()));
        let pixel = 1.0 / ui.ctx().pixels_per_point();
        let mut reserve = 0.0_f32;
        for entry in bar.items {
            let Some(Self { size, .. }) =
                Self::for_item(ui, item::id(bar.id, entry.key), entry.reason)
            else {
                continue;
            };
            if free_width < size.x + gap && size.y + pixel + minimum <= available {
                let spare = available - minimum - size.y;
                let clear = if spare - above >= pixel {
                    spare - above
                } else {
                    spare
                };
                reserve = reserve.max(size.y + gap.min(clear));
            }
        }
        let height = available - reserve;
        if above >= reserve {
            return (popup, height);
        }
        if height - above >= minimum {
            return (popup, height - above);
        }
        // Move only when neither side of the anchor fits the explanation and a full target.
        let position = egui::pos2(top_left.x, screen.top() + reserve);
        (popup.at_position(position).align_alternatives(&[]), height)
    }

    fn position(&self, ui: &Ui, menu: Rect) -> Option<Pos2> {
        position(
            ui.ctx().content_rect(),
            menu,
            self.size,
            ui.spacing().item_spacing.y,
        )
    }

    pub(super) fn show(self, ui: &Ui, menu: Rect) {
        let frame = frame(ui);
        let Some(position) = self.position(ui, menu) else {
            return;
        };
        Area::new(self.owner.with("reason"))
            .kind(UiKind::Tooltip)
            .accessibility_parent(self.owner)
            .order(Order::Tooltip)
            .interactable(false)
            .fade_in(false)
            .constrain(false)
            .fixed_pos(position)
            .default_size(self.size)
            .show(ui.ctx(), |ui| {
                frame.show(ui, |ui| {
                    ui.add(
                        Label::new(self.text)
                            .selectable(false)
                            .sense(Sense::hover()),
                    );
                });
            });
    }
}

fn frame(ui: &Ui) -> Frame {
    Frame::popup(ui.style()).inner_margin(ui.spacing().button_padding)
}

fn layout(ui: &Ui, text: &str, width: f32) -> Arc<Galley> {
    ui.painter().layout(
        text.to_owned(),
        FontSelection::Default.resolve(ui.style()),
        ui.visuals().text_color(),
        ui.spacing().tooltip_width.min(width).max(1.0),
    )
}

fn position(screen: Rect, menu: Rect, size: Vec2, gap: f32) -> Option<Pos2> {
    if size.x > screen.width() || size.y > screen.height() {
        return None;
    }
    for align in [
        RectAlign::RIGHT_START,
        RectAlign::LEFT_START,
        RectAlign::BOTTOM_START,
        RectAlign::TOP_START,
    ] {
        let candidate = align.align_rect(&menu, size, gap);
        let origin = candidate.min.clamp(screen.min, screen.max - size);
        if !Rect::from_min_size(origin, size).intersects(menu) {
            return Some(origin);
        }
    }
    None
}
