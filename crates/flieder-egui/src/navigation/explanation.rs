use egui::{AsIdSalt, EventFilter, Id, Key, Modifiers, Ui, Vec2};

use super::item::{self, Reason};
use super::{Bar, keyboard};
use crate::{Action, status};

#[derive(Clone, Copy)]
pub(super) struct Explanation {
    pub(super) owner: Id,
    opening: bool,
}

impl Explanation {
    pub(super) const fn new(owner: Id) -> Self {
        Self {
            owner,
            opening: true,
        }
    }

    pub(super) fn show<K: Copy + AsIdSalt>(
        &mut self,
        ui: &mut Ui,
        bar: &Bar<'_, K>,
        bounds: Vec2,
    ) -> bool {
        let Some(command) = bar
            .items
            .iter()
            .find(|item| item::id(bar.id, item.key) == self.owner)
        else {
            return false;
        };
        let Some(Reason::Tooltip(reason)) = command.reason else {
            return false;
        };
        ui.set_width(
            bounds
                .x
                .floor()
                .min(ui.spacing().tooltip_width.max(ui.spacing().menu_width)),
        );
        ui.set_max_height(bounds.y.floor());
        let close =
            ui.add(Action::new(self.owner.with("dismiss"), "×").accessible_name(bar.dismiss));
        let reading = status::read_message(
            ui,
            self.owner.with("reading"),
            command.label,
            reason,
            self.opening,
        );
        if !ui.is_sizing_pass() {
            let switch = ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Tab)
                    || input.consume_key(Modifiers::SHIFT, Key::Tab)
            });
            let focus = if !self.opening && (switch != close.has_focus()) {
                close.id
            } else {
                reading.id
            };
            self.opening = false;
            keyboard::focus(ui, focus);
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    focus,
                    EventFilter {
                        tab: true,
                        escape: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                    },
                );
            });
        }
        !close.clicked() && !keyboard::take(ui, Key::Escape)
    }
}
