use egui::{AsIdSalt, Frame, Id, Response, ScrollArea, Ui};
use flieder_design::Palette;

use super::sheet;
use crate::Action;

/// Result of a host-owned modal decision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome<K> {
    /// No new event.
    Pending,
    /// The user dismissed the modal without choosing an action.
    Dismissed,
    /// The user activated this command.
    Chosen(K),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind<'a> {
    Standard,
    Primary(&'a Palette),
    Destructive,
    Cancel,
}

/// An independently identified action in a decision dialog.
#[derive(Clone, Copy, Debug)]
pub struct Choice<'a, K> {
    pub(super) key: K,
    pub(super) label: &'a str,
    pub(super) kind: Kind<'a>,
}

impl<'a, K: Copy> Choice<'a, K> {
    /// Adds an ordinary secondary action.
    #[must_use]
    pub const fn new(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            kind: Kind::Standard,
        }
    }

    /// Nominates a safe, likely default.
    #[must_use]
    pub const fn primary(key: K, label: &'a str, palette: &'a Palette) -> Self {
        Self {
            key,
            label,
            kind: Kind::Primary(palette),
        }
    }

    /// Marks an irreversible choice and suppresses the dialog default.
    #[must_use]
    pub const fn destructive(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            kind: Kind::Destructive,
        }
    }

    /// Provides a safe place to start in a destructive dialog.
    #[must_use]
    pub const fn cancel(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            kind: Kind::Cancel,
        }
    }

    pub(super) const fn action(self, id: Id) -> Action<'a> {
        match self.kind {
            Kind::Primary(palette) => Action::primary(id, self.label, palette),
            Kind::Destructive => Action::destructive(id, self.label),
            Kind::Cancel | Kind::Standard => Action::new(id, self.label),
        }
    }
}

/// Shows a scrollable decision with initial focus on a safe primary or cancel button.
/// Give each choice a distinct key, supply a cancel action and keep calling when closed.
#[must_use]
pub fn decide<K: Copy + AsIdSalt>(
    parent: &Ui,
    opener: &Response,
    open: bool,
    title: &str,
    choices: &[Choice<'_, K>],
) -> Outcome<K> {
    let irreversible = choices
        .iter()
        .any(|choice| matches!(choice.kind, Kind::Destructive));
    let safe = choices
        .iter()
        .position(|choice| !irreversible && matches!(choice.kind, Kind::Primary(_)))
        .or_else(|| {
            choices
                .iter()
                .position(|choice| matches!(choice.kind, Kind::Cancel))
        });
    sheet::show(
        parent,
        opener.into(),
        open,
        title,
        sheet::Kind::Preview,
        |ui, active, height| {
            ScrollArea::vertical()
                .min_scrolled_height(1.0)
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    Frame::new()
                        .inner_margin(sheet::CONTENT_MARGIN)
                        .show(ui, |ui| {
                            ui.heading(title);
                            let mut picked = None;
                            for (index, choice) in choices.iter().enumerate() {
                                let id = opener.id.with(choice.key);
                                let button = ui.add(choice.action(id));
                                if !active && Some(index) == safe {
                                    button.request_focus();
                                }
                                if button.gained_focus() || (!active && Some(index) == safe) {
                                    button.scroll_to_me(None);
                                }
                                if active && button.clicked() {
                                    picked = Some(choice.key);
                                }
                            }
                            picked
                        })
                        .inner
                })
                .inner
        },
    )
}
