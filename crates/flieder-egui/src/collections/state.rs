use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::Hash;

use egui::Modifiers;

use super::collection::Changes;
use super::keyboard::Search;
use super::projection::Projection;
use super::viewport::Viewport;
use super::{DataError, Direction, RangeMode, Request, Sort};

/// Which rows may be selected at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection {
    /// Read-only table, list or tree.
    None,
    /// One object at a time.
    Single,
    /// Support range selection and independent toggles.
    Multiple,
}

/// Host-owned projection and interaction state for one view.
#[derive(Clone, Debug)]
pub struct State<K> {
    pub(super) rows: Projection<K>,
    pub(super) selection: Selection,
    pub(super) index: usize,
    pub(super) column: usize,
    pub(super) viewport: Viewport,
    pub(super) sort: Option<Sort>,
    pub(super) header: Option<usize>,
    pub(super) search: Search,
    expanded: HashSet<K>,
    selected: HashSet<K>,
    preferred: Option<K>,
    anchor: Option<K>,
}

impl<K: Copy + Eq + Hash> State<K> {
    /// Creates an empty view.
    #[must_use]
    pub fn new(selection: Selection) -> Self {
        Self {
            rows: Projection::empty(),
            selection,
            index: 0,
            column: 0,
            viewport: Viewport::default(),
            sort: None,
            header: None,
            search: Search::default(),
            expanded: HashSet::new(),
            selected: HashSet::new(),
            preferred: None,
            anchor: None,
        }
    }

    /// Replaces the filtered view, retaining selection and focus by key.
    ///
    /// # Errors
    ///
    /// Duplicate keys leave the view unchanged.
    pub fn set_rows(&mut self, keys: impl IntoIterator<Item = K>) -> Result<(), DataError> {
        self.set_tree(keys.into_iter().map(|key| (key, 0)))
    }

    /// Installs a flat snapshot with unique keys and a reverse lookup, retaining focus by key.
    /// Replace the snapshot after sorting or filtering. Both lookups must agree for its lifetime.
    pub fn set_indexed(
        &mut self,
        count: usize,
        key: impl Fn(usize) -> K + Send + Sync + 'static,
        position: impl Fn(K) -> Option<usize> + Send + Sync + 'static,
        sort: Option<Sort>,
    ) {
        self.update(|state| {
            state.rows = Projection::indexed(count, key, position);
            state.sort = sort;
        });
    }

    /// Supplies nodes in preorder with zero-based depths and initially collapsed branches.
    ///
    /// # Errors
    ///
    /// Duplicate keys or missing parents leave the view unchanged.
    pub fn set_tree(
        &mut self,
        nodes: impl IntoIterator<Item = (K, usize)>,
    ) -> Result<(), DataError> {
        self.set_loaded_tree(nodes.into_iter().map(|(key, depth)| (key, depth, false)))
    }

    /// Sets loaded nodes in preorder with a branch flag for children supplied on expansion.
    ///
    /// # Errors
    /// Returns an error for duplicate keys or a missing parent, leaving the view unchanged.
    pub fn set_loaded_tree(
        &mut self,
        nodes: impl IntoIterator<Item = (K, usize, bool)>,
    ) -> Result<(), DataError> {
        let rows = Projection::from_preorder(nodes)?;
        self.update(|state| state.rows = rows);
        Ok(())
    }

    /// Sorts each sibling group using the host's ascending comparison.
    /// This materialises an indexed view. Use [`Self::set_indexed`] to retain external ordering.
    pub fn sort_by(&mut self, sort: Sort, mut compare: impl FnMut(&K, &K) -> Ordering) {
        self.update(|state| {
            state.rows.sort(|left, right| match sort.direction {
                Direction::Ascending => compare(left, right),
                Direction::Descending => compare(right, left),
            });
            state.sort = Some(sort);
        });
    }

    /// Returns the applied order, including its heading index.
    #[must_use]
    pub const fn sort(&self) -> Option<Sort> {
        self.sort
    }

    /// Returns the active visible object.
    #[must_use]
    pub fn current(&self) -> Option<K> {
        self.rows.get(self.index).map(|row| row.key)
    }

    /// Moves the cursor to a visible object and reveals it on the next frame.
    pub fn focus(&mut self, key: K) -> bool {
        let Some(index) = self.rows.find(key) else {
            return false;
        };
        self.move_to(index);
        true
    }

    /// Returns both endpoints and the intervening visible keys in display order.
    /// A missing endpoint produces an empty range.
    pub fn range(&self, anchor: K, focused: K) -> impl Iterator<Item = K> + '_ {
        self.rows.range(anchor, focused)
    }

    /// Reports selection even when the object is filtered out.
    #[must_use]
    pub fn is_selected(&self, key: K) -> bool {
        self.selected.contains(&key)
    }

    /// Includes hidden selections in unspecified order.
    pub fn selected(&self) -> impl Iterator<Item = K> + '_ {
        self.selected.iter().copied()
    }

    /// Changes one object's selection, including objects outside the filter.
    pub fn set_selected(&mut self, key: K, selected: bool) {
        if selected && self.selection != Selection::None {
            if self.selection == Selection::Single {
                self.selected.clear();
            }
            self.selected.insert(key);
            self.anchor = Some(key);
        } else {
            self.selected.remove(&key);
        }
    }

    /// Reports the stored disclosure state.
    #[must_use]
    pub fn is_expanded(&self, key: K) -> bool {
        self.expanded.contains(&key)
    }

    /// Expands or collapses a branch without discarding its selected descendants.
    pub fn set_expanded(&mut self, key: K, expanded: bool) {
        if expanded != self.is_expanded(key) {
            let current = self.current();
            self.update(|state| {
                if expanded {
                    state.expanded.insert(key);
                } else {
                    state.expanded.remove(&key);
                }
            });
            if !expanded
                && current.is_some_and(|active| self.rows.find(active).is_none())
                && let Some(parent) = self.rows.find(key)
            {
                self.index = parent;
                self.viewport.reveal = true;
            }
        }
    }

    fn update(&mut self, change: impl FnOnce(&mut Self)) {
        let first = self.rows.get(self.viewport.first());
        let visible = self.viewport.contains(self.index);
        let current = self.preferred.or_else(|| self.current());
        change(self);
        self.rows.refresh(&self.expanded);
        self.preferred = current;
        self.index = current
            .and_then(|key| self.rows.find(key))
            .unwrap_or_else(|| self.index.min(self.rows.len().saturating_sub(1)));
        self.viewport
            .restore(first.and_then(|row| self.rows.find(row.key)));
        self.viewport.reveal |= visible && current.is_some();
    }

    pub(super) fn move_to(&mut self, index: usize) {
        self.header = None;
        self.index = index.min(self.rows.len().saturating_sub(1));
        self.preferred = self.current();
        self.anchor = self.preferred;
        self.viewport.reveal = true;
    }

    pub(super) fn choose(
        &mut self,
        index: usize,
        modifiers: Modifiers,
        changes: &mut Changes<'_, K>,
    ) {
        let previous = self.current();
        let anchor = self.anchor;
        self.move_to(index);
        let Some(key) = self.current() else { return };
        let request = match self.selection {
            Selection::None => Request::Focus(key),
            Selection::Multiple if modifiers.shift => {
                let anchor = anchor
                    .filter(|&key| self.rows.find(key).is_some())
                    .or(previous)
                    .unwrap_or(key);
                self.anchor = Some(anchor);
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
                self.selected.clear();
                self.selected.insert(key);
            }
            Request::Toggle(key) => self.set_selected(key, !self.is_selected(key)),
            Request::Extend {
                anchor,
                focused,
                mode,
            } => {
                if mode == RangeMode::Replace {
                    self.selected.clear();
                }
                self.selected.extend(self.rows.range(anchor, focused));
            }
            Request::Focus(_) | Request::Remove => {}
        }
    }
}
