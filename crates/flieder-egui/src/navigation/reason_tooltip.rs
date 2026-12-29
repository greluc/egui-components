use std::sync::Arc;

use egui::{
    Area, FontSelection, Frame, Galley, Id, Label, Order, Popup, Pos2, Rect, RectAlign, Sense, Ui,
    UiKind, Vec2,
};

use super::Item;
use super::item::Reason;

pub(super) struct ReasonTooltip<'text> {
    pub(super) owner: Id,
    pub(super) text: &'text str,
}

impl ReasonTooltip<'_> {
    pub(super) fn fit_menu<'popup, K>(
        ui: &Ui,
        popup: Popup<'popup>,
        items: &[Item<'_, K>],
        available: f32,
        minimum: f32,
    ) -> (Popup<'popup>, f32) {
        let reasons = items.iter().filter_map(|item| match item.reason {
            Some(Reason::Tooltip(reason)) => Some(reason),
            Some(Reason::Inline(_)) | None => None,
        });
        let mut reasons = reasons.peekable();
        if reasons.peek().is_none() {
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
        let pixel = 1.0 / ui.ctx().pixels_per_point();
        let mut reserve = 0.0_f32;
        for reason in reasons {
            let size = (layout(ui, reason, screen.width() - margins.x).size() + margins).ceil();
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

    pub(super) fn show(self, ui: &Ui, menu: Rect) {
        let frame = frame(ui);
        let screen = ui.ctx().content_rect();
        let margins = frame.total_margin().sum();
        let text = layout(ui, self.text, screen.width() - margins.x);
        let size = (text.size() + margins).ceil();
        let Some(position) = position(screen, menu, size, ui.spacing().item_spacing.y) else {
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
            .default_size(size)
            .show(ui.ctx(), |ui| {
                frame.show(ui, |ui| {
                    ui.add(Label::new(text).selectable(false).sense(Sense::hover()));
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
