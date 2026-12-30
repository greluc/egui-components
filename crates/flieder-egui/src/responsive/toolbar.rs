use egui::{Align, AsIdSalt, Id, Layout, Rect, Ui, UiBuilder, pos2};

use crate::ControlLayout;
use crate::navigation::{Bar, Event};

/// Draws measured groups once, wrapping before a group that would overflow.
#[must_use]
pub struct Toolbar<'a> {
    ui: &'a mut Ui,
    id: Id,
    bounds: Rect,
    rows: usize,
    primary: bool,
    x: f32,
    y: f32,
}
/// Space reserved by the current toolbar pass.
#[derive(Clone, Copy, Debug)]
pub struct ToolbarLayout {
    /// Number of occupied lines.
    pub rows: usize,
    /// Full allocation before the next item gap.
    pub bounds: Rect,
    /// Height left for the next panel.
    pub remaining: f32,
}
impl<'a> Toolbar<'a> {
    /// Starts at the current cursor in a vertical parent.
    pub fn new(ui: &'a mut Ui, id: Id) -> Self {
        let start = ui.available_rect_before_wrap().min;
        Self {
            ui,
            id,
            bounds: Rect::from_min_max(start, start),
            rows: 0,
            primary: false,
            x: start.x,
            y: start.y,
        }
    }
    /// Draws a group of known natural width with a stable identity.
    pub fn group<R>(&mut self, key: Id, width: f32, draw: impl FnOnce(&mut Ui) -> R) -> R {
        let available = self.ui.available_rect_before_wrap();
        let width = width.max(0.0).min(available.width().max(0.0));
        if self.rows == 0 {
            self.rows = 1;
        } else if self.x + width > available.right() {
            self.rows += 1;
            self.x = available.left();
            self.y = self.bounds.bottom() + self.ui.spacing().item_spacing.y;
        }
        let slot = Rect::from_min_max(
            pos2(self.x, self.y),
            pos2(self.x + width, self.y + self.ui.spacing().interact_size.y),
        );
        let mut child = self.ui.new_child(
            UiBuilder::new()
                .scope_id(self.id.with(key))
                .max_rect(slot)
                .layout(Layout::left_to_right(Align::Center).with_main_wrap(true)),
        );
        let result = draw(&mut child);
        self.bounds = self
            .bounds
            .union(child.min_rect())
            .union(Rect::from_min_max(slot.min, slot.right_top()));
        self.x = slot.right().max(child.min_rect().right()) + self.ui.spacing().item_spacing.x;
        result
    }
    /// Fits commands in the remaining space and routes overflow to a named menu.
    /// Start a trailing command group with [`crate::navigation::Item::group_start`].
    /// Draw search first with [`Self::group`]. Keep protected controls in their reserved region.
    pub fn commands<K: Copy + Eq + AsIdSalt>(
        &mut self,
        bar: Bar<'_, K>,
        more: &str,
    ) -> Option<Event<K>> {
        let minimum = ControlLayout::new(self.ui, flieder_design::ControlRole::Toolbar)
            .minimum
            .x;
        let available = self.ui.available_rect_before_wrap();
        let remaining = available.right() - self.x;
        let width = if remaining < minimum {
            available.width()
        } else {
            remaining
        };
        let trailing = self.rows > 0;
        let mut primary = self.primary;
        let result = self.group(bar.group_id(), width, |ui| {
            bar.commands(ui, more, &mut primary, trailing)
        });
        self.primary = primary;
        result
    }

    /// Advances the parent past the actual content, including wrapped labels.
    #[must_use]
    pub fn finish(self) -> ToolbarLayout {
        if self.rows > 0 {
            self.ui.advance_cursor_after_rect(self.bounds);
        }
        ToolbarLayout {
            bounds: self.bounds,
            rows: self.rows,
            remaining: self.ui.available_height(),
        }
    }
}
