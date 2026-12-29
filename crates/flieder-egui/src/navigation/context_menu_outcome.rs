use egui::{Id, Ui};

use super::Event;
use super::menu::Menu;

/// Discards a context menu without moving focus back to its opener.
/// Pass the bar ID and clear the host's target before switching views.
pub fn close_context_menu(ui: &Ui, id: Id) {
    if Menu::take(ui, id).open.is_some() {
        ui.ctx().request_repaint();
    }
}

/// What remains of a context menu after this frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum ContextMenuOutcome<K> {
    /// Keep the original target for the next frame.
    Open,
    /// Discard the target without running a command.
    Closed,
    /// Take the original target and handle the chosen event once.
    Chosen(Event<K>),
}

impl<K: Copy> ContextMenuOutcome<K> {
    pub(super) const fn event(self) -> Option<Event<K>> {
        match self {
            Self::Chosen(event) => Some(event),
            Self::Open | Self::Closed => None,
        }
    }
}
