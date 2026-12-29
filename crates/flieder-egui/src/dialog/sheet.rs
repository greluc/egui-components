use egui::accesskit::Node;
use egui::{Frame, Modal, Response, ScrollArea, Ui, UiKind};

use super::Outcome;
use crate::{Action, ViewTheme, responsive};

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
        let close = ui.add(Action::new(opener.id.with("dismiss"), dismiss));
        if !active {
            close.request_focus();
        }
        let space = height - close.rect.height() - ui.spacing().item_spacing.y;
        ScrollArea::vertical()
            .min_scrolled_height(1.0)
            .max_height(space.max(1.0))
            .show(ui, |ui| {
                ui.heading(title);
                content(ui);
            });
        close.clicked().then_some(())
    });
    open && matches!(result, Outcome::Pending)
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
