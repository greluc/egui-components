//! Modal previews with a single return path.

use egui::accesskit::Node;
use egui::{Frame, Modal, Response, ScrollArea, Ui};

use crate::{Action, ViewTheme};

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
    let ctx = parent.ctx();
    let id = opener.id.with("preview");
    let base = Modal::default_area(id);
    let active = ctx.memory(|memory| memory.top_modal_layer() == Some(base.layer()));
    if !open {
        if active {
            opener.request_focus();
            ctx.request_repaint();
        }
        return false;
    }
    let area = base
        .info(ViewTheme::modal_info(parent))
        .accessible_name(title)
        .fade_in(false);
    let frame = Frame::popup(parent.style());
    let available = ctx.content_rect().size()
        - frame.total_margin().sum()
        - parent.spacing().item_spacing * 2.0;
    let result = Modal::new(id).area(area).frame(frame).show(ctx, |ui| {
        ui.set_style(parent.style().clone());
        ui.set_width(available.x.clamp(1.0, MAX_WIDTH));
        let close = ui.add(Action::new(id.with("dismiss"), dismiss));
        if !active {
            close.request_focus();
        }
        let space = available.y - close.rect.height() - ui.spacing().item_spacing.y;
        ScrollArea::vertical()
            .max_height(space.max(1.0))
            .show(ui, |ui| {
                ui.heading(title);
                content(ui);
            });
        close.clicked()
    });
    ctx.accesskit_node_builder(id, Node::set_modal);
    let keep_open = !(result.inner || result.should_close());
    if !keep_open {
        ctx.request_repaint();
    }
    keep_open
}
