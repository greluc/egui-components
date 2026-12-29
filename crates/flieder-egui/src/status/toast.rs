use std::time::Duration;

use egui::{Align2, Area, Frame, Id, Memory, Order, Response, ScrollArea, Sense, Ui, UiKind, Vec2};

use crate::{Action, ViewTheme};

/// The current or final state of a single queued toast.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ToastOutcome {
    /// The current message remains open.
    Visible,
    /// The user closed the message.
    Dismissed,
    /// The active viewing time reached the host's limit.
    Expired,
}

#[derive(Debug, Default)]
pub(super) struct Toast {
    elapsed: Duration,
    last_tick: Option<f64>,
    pub(super) focus: bool,
    previous: Option<Id>,
}

impl Toast {
    pub(super) fn show(
        &mut self,
        ui: &Ui,
        id: Id,
        message: &str,
        close: &str,
        timeout: Duration,
    ) -> ToastOutcome {
        let bounds = ui
            .max_rect()
            .intersect(ui.clip_rect())
            .intersect(ui.ctx().content_rect());
        if !bounds.is_positive() {
            self.last_tick = None;
            return ToastOutcome::Visible;
        }
        let frame = Frame::popup(ui.style());
        let width = bounds.width().min(ui.spacing().tooltip_width);
        let content = egui::vec2(width, bounds.height()) - frame.total_margin().sum();
        let area = Area::new(id)
            .order(Order::Foreground)
            .info(ViewTheme::detached_info(ui, UiKind::GenericArea))
            .movable(false)
            .sense(Sense::hover())
            .fade_in(false)
            .constrain_to(bounds)
            .anchor(Align2::RIGHT_BOTTOM, Vec2::ZERO)
            .default_width(width)
            .enabled(
                ui.is_enabled() && ui.memory(|memory| memory.allows_interaction(ui.layer_id())),
            )
            .show(ui.ctx(), |overlay| {
                overlay.set_style(ui.style().clone());
                overlay.style_mut().interaction.selectable_labels = false;
                frame
                    .show(overlay, |ui| surface(ui, id, message, close, content))
                    .inner
            });
        if self.dismiss(ui, &area.inner) {
            return ToastOutcome::Dismissed;
        }
        let now = ui.input(|input| input.time);
        if let Some(last) = self.last_tick.replace(now) {
            let delta = Duration::try_from_secs_f64(now - last).unwrap_or_default();
            self.elapsed = self.elapsed.saturating_add(delta);
        }
        if area.response.contains_pointer() || area.inner.has_focus() {
            self.last_tick = None;
            return ToastOutcome::Visible;
        }
        if self.elapsed >= timeout {
            return ToastOutcome::Expired;
        }
        ui.ctx()
            .request_repaint_after(timeout.saturating_sub(self.elapsed));
        ToastOutcome::Visible
    }

    fn dismiss(&mut self, ui: &Ui, close: &Response) -> bool {
        if !close.enabled() || !ui.memory(|memory| memory.allows_interaction(close.layer_id)) {
            return false;
        }
        let current = ui.memory(Memory::focused);
        // egui can clear focus before delivering Escape to the widget.
        let cleared = close.lost_focus() && current.is_none();
        if !cleared && current != Some(close.id) {
            self.previous = current;
        }
        if self.focus {
            close.request_focus();
            self.focus = false;
        }
        if !close.has_focus() && !cleared {
            return close.clicked();
        }
        if close.clicked() || Action::take_escape(ui) {
            ui.memory_mut(|memory| {
                if let Some(id) = self.previous {
                    memory.request_focus(id);
                } else {
                    memory.surrender_focus(close.id);
                }
            });
            return true;
        }
        false
    }
}

fn surface(ui: &mut Ui, id: Id, message: &str, close: &str, content: Vec2) -> Response {
    ui.set_width(content.x.max(1.0));
    let button = ui.add(Action::new(id.with("close"), close));
    let space = content.y - button.rect.height() - ui.spacing().item_spacing.y;
    ScrollArea::vertical()
        .min_scrolled_height(1.0)
        .max_height(space.max(1.0))
        .show_viewport(ui, |ui, viewport| {
            super::show(ui, id.with("message"), message);
            if button.has_focus() {
                super::reading_keys(ui, viewport.height());
            }
        });
    button
}
