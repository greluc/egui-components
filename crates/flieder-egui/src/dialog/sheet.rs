use egui::accesskit::Node;
use egui::{
    Align, Frame, Key, Modal, Modifiers, Response, ScrollArea, TextStyle, Ui, UiBuilder, UiKind,
};
use flieder_design::ControlRole;

use super::Outcome;
use crate::{Action, ControlLayout, ViewTheme, responsive};

const MAX_WIDTH: f32 = 560.0;

/// Shows a read-only preview and returns whether it should remain open.
/// Call each frame, including when closed, to restore focus to the same opener.
#[must_use]
pub fn preview(
    parent: &Ui,
    opener: &Response,
    open: bool,
    title: &str,
    dismiss: &str,
    content: impl FnOnce(&mut Ui),
) -> bool {
    let result = show(parent, opener, open, title, |ui, active, height| {
        let button = |ui: &mut Ui| {
            let close = ui.add(Action::new(opener.id.with("dismiss"), dismiss));
            if !active {
                close.request_focus();
            }
            close
        };
        let mut page = ui.available_rect_before_wrap();
        page.set_height(height);
        let fixed = match placement(ui, height, dismiss) {
            Placement::Above => {
                let close = button(ui);
                page.min.y = close.rect.bottom() + ui.spacing().item_spacing.y;
                Some(close)
            }
            Placement::Beside => {
                let close = button(ui);
                page.min.x = close.rect.right() + ui.spacing().item_spacing.x;
                Some(close)
            }
            Placement::Scrolling => None,
        };
        ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
            let mut scroll = ScrollArea::vertical()
                .min_scrolled_height(1.0)
                .max_height(page.height().max(1.0));
            if !active {
                scroll = scroll.vertical_scroll_offset(0.0);
            }
            scroll
                .show_viewport(ui, |ui, viewport| {
                    let close = fixed.unwrap_or_else(|| button(ui));
                    ui.heading(title);
                    content(ui);
                    if close.has_focus() {
                        reading_keys(ui, viewport.height());
                    }
                    close.clicked().then_some(())
                })
                .inner
        })
        .inner
    });
    open && matches!(result, Outcome::Pending)
}

enum Placement {
    Above,
    Beside,
    Scrolling,
}

fn placement(ui: &Ui, height: f32, dismiss: &str) -> Placement {
    let action = ControlLayout::new(ui, ControlRole::Action);
    let padding = ui.spacing().button_padding * 2.0;
    let gap = ui.spacing().item_spacing;
    let width = ui.available_width();
    let label = ui.painter().layout(
        dismiss.to_owned(),
        action.font,
        ui.visuals().text_color(),
        (width - padding.x).max(1.0),
    );
    let target = action.minimum.max(label.size() + padding);
    let first_lines =
        ui.text_style_height(&TextStyle::Heading) + gap.y + ui.text_style_height(&TextStyle::Body);
    if target.y + gap.y + first_lines <= height {
        Placement::Above
    } else if target.y <= height && target.x + gap.x + action.minimum.x <= width {
        Placement::Beside
    } else {
        Placement::Scrolling
    }
}

fn reading_keys(ui: &Ui, page: f32) {
    let take = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if take(Key::Home) {
        ui.scroll_to_rect(ui.min_rect(), Some(Align::TOP));
    } else if take(Key::End) {
        ui.scroll_to_rect(ui.min_rect(), Some(Align::BOTTOM));
    } else if take(Key::PageUp) {
        ui.scroll_with_delta(egui::vec2(0.0, page));
    } else if take(Key::PageDown) {
        ui.scroll_with_delta(egui::vec2(0.0, -page));
    }
}

pub(super) fn show<K>(
    parent: &Ui,
    opener: &Response,
    open: bool,
    title: &str,
    draw: impl FnOnce(&mut Ui, bool, f32) -> Option<K>,
) -> Outcome<K> {
    let ctx = parent.ctx();
    let id = opener.id.with("preview");
    let base = Modal::default_area(id);
    let active = ctx.memory(|memory| memory.top_modal_layer() == Some(base.layer()));
    if !open {
        if active {
            opener.request_focus();
            ctx.request_repaint();
        }
        return Outcome::Pending;
    }
    let bounds = responsive::modal_bounds(parent);
    let area = base
        .constrain_to(bounds)
        .info(ViewTheme::detached_info(parent, UiKind::Modal))
        .accessible_name(title)
        .fade_in(false);
    let frame = Frame::popup(parent.style());
    let available =
        bounds.size() - frame.total_margin().sum() - parent.spacing().item_spacing * 2.0;
    let result = Modal::new(id).area(area).frame(frame).show(ctx, |ui| {
        ui.set_style(parent.style().clone());
        ui.set_width(available.x.clamp(1.0, MAX_WIDTH));
        draw(ui, active, available.y.max(1.0))
    });
    ctx.accesskit_node_builder(id, Node::set_modal);
    let outcome = if result.should_close() {
        Outcome::Dismissed
    } else if let Some(key) = result.inner {
        Outcome::Chosen(key)
    } else {
        return Outcome::Pending;
    };
    ctx.request_repaint();
    outcome
}
