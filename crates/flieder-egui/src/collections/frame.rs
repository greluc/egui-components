use std::hash::Hash;

use egui::{AsIdSalt, Modifiers, Ui};

use super::collection::Changes;
use super::projection::{IndexRef, Lookup};
use super::{Collection, Outcome, RangeMode, Request, Selection, State};

/// A flat projection with two lookups borrowed for the current frame.
/// Focus and selection persist in the caller's [`State`].
#[must_use]
pub struct IndexedFrame<'frame, K> {
    pub(super) state: &'frame mut State<K>,
    pub(super) index: Option<IndexRef<'frame, K>>,
}

impl<K: Copy + Eq + AsIdSalt> IndexedFrame<'_, K> {
    /// Draws visible records with selection stored in the view state.
    pub fn show<T: AsRef<str>>(
        &mut self,
        ui: &mut Ui,
        view: Collection<'_>,
        text: impl FnMut(K, usize) -> T,
    ) -> Outcome<K> {
        view.render(ui, self, None, text)
    }

    /// Draws visible records with host-owned selection, returning requests in input order.
    pub fn show_external<T: AsRef<str>>(
        &mut self,
        ui: &mut Ui,
        view: Collection<'_>,
        selected: impl Fn(K) -> bool,
        text: impl FnMut(K, usize) -> T,
    ) -> Outcome<K> {
        view.render(ui, self, Some(&selected), text)
    }
}

impl<'frame, K: Copy + Eq + Hash> IndexedFrame<'frame, K> {
    pub(super) const fn stored(state: &'frame mut State<K>) -> Self {
        Self { state, index: None }
    }

    pub(super) fn rows(&self) -> Lookup<'_, K> {
        self.state.rows.lookup(self.index)
    }

    /// Returns the active object in this projection.
    #[must_use]
    pub fn current(&self) -> Option<K> {
        self.state.current()
    }

    /// Moves focus to a visible object by stable key.
    pub fn focus(&mut self, key: K) -> bool {
        let Some(index) = self.rows().find(key) else {
            return false;
        };
        self.move_to(index);
        true
    }

    /// Returns both endpoints and the intervening visible keys in display order.
    pub fn range(&self, anchor: K, focused: K) -> impl Iterator<Item = K> + '_ {
        self.rows().range(anchor, focused)
    }

    pub(super) fn move_to(&mut self, index: usize) {
        self.state.header = None;
        self.state.index = index.min(self.rows().len().saturating_sub(1));
        let key = self.rows().get(self.state.index).map(|row| row.key);
        if let Some(bookmark) = &mut self.state.bookmark {
            bookmark.current = key;
        }
        self.state.preferred = key;
        self.state.anchor = self.state.preferred;
        self.state.viewport.reveal = true;
    }

    pub(super) fn choose(
        &mut self,
        index: usize,
        modifiers: Modifiers,
        changes: &mut Changes<'_, K>,
    ) {
        let previous = self.state.current();
        let anchor = self.state.anchor;
        self.move_to(index);
        let Some(key) = self.state.current() else {
            return;
        };
        let request = match self.state.selection {
            Selection::None => Request::Focus(key),
            Selection::Multiple if modifiers.shift => {
                let anchor = anchor
                    .filter(|&key| self.rows().find(key).is_some())
                    .or(previous)
                    .unwrap_or(key);
                self.state.anchor = Some(anchor);
                let mode = if modifiers.command {
                    RangeMode::Add
                } else {
                    RangeMode::Replace
                };
                Request::Extend {
                    anchor,
                    focused: key,
                    mode,
                }
            }
            Selection::Multiple if modifiers.command => Request::Toggle(key),
            Selection::Single | Selection::Multiple => Request::Choose(key),
        };
        if changes.external.is_none() {
            self.select(request);
        }
        changes.requests.push(request);
    }

    fn select(&mut self, request: Request<K>) {
        match request {
            Request::Choose(key) => {
                self.state.selected.clear();
                self.state.selected.insert(key);
            }
            Request::Toggle(key) => self.state.set_selected(key, !self.state.is_selected(key)),
            Request::Extend {
                anchor,
                focused,
                mode,
            } => {
                if mode == RangeMode::Replace {
                    self.state.selected.clear();
                }
                self.state
                    .selected
                    .extend(self.state.rows.lookup(self.index).range(anchor, focused));
            }
            Request::Focus(_) | Request::Remove => {}
        }
    }
}
