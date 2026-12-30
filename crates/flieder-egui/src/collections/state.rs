use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::Hash;

use super::keyboard::Search;
use super::projection::{IndexRef, Projection};
use super::viewport::Viewport;
use super::{DataError, Direction, IndexedFrame, Sort};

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

#[derive(Clone, Copy, Debug)]
pub(super) struct Bookmark<K> {
    pub current: Option<K>,
    pub first: Option<K>,
    count: usize,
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
    pub(super) resume_cell: bool,
    pub(super) search: Search,
    pub(super) bookmark: Option<Bookmark<K>>,
    expanded: HashSet<K>,
    pub(super) selected: HashSet<K>,
    pub(super) preferred: Option<K>,
    pub(super) anchor: Option<K>,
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
            resume_cell: false,
            search: Search::default(),
            bookmark: None,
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

    /// Borrows a flat view for one frame, retaining only stable keys and interaction state.
    /// Both lookups must agree on unique keys. Use the returned frame for focus and ranges.
    pub fn indexed<'frame>(
        &'frame mut self,
        count: usize,
        key: &'frame dyn Fn(usize) -> K,
        position: &'frame dyn Fn(K) -> Option<usize>,
        sort: Option<Sort>,
    ) -> IndexedFrame<'frame, K> {
        let index = IndexRef {
            count,
            key,
            position,
        };
        self.reproject(Some(index), |state| {
            if state.bookmark.is_none() {
                state.rows = Projection::empty();
            }
            state.sort = sort;
        });
        IndexedFrame {
            state: self,
            index: Some(index),
        }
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
        self.bookmark.map_or_else(
            || self.rows.lookup(None).get(self.index).map(|row| row.key),
            |b| b.current,
        )
    }

    /// Moves the cursor to a visible object and reveals it on the next frame.
    pub fn focus(&mut self, key: K) -> bool {
        IndexedFrame::stored(self).focus(key)
    }

    /// Returns both endpoints and the intervening visible keys in display order.
    /// A missing endpoint produces an empty range.
    pub fn range(&self, anchor: K, focused: K) -> impl Iterator<Item = K> + '_ {
        self.rows.lookup(None).range(anchor, focused)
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
                && current.is_some_and(|active| self.rows.lookup(None).find(active).is_none())
                && let Some(parent) = self.rows.lookup(None).find(key)
            {
                self.index = parent;
                self.viewport.reveal = true;
            }
        }
    }

    fn update(&mut self, change: impl FnOnce(&mut Self)) {
        self.reproject(None, change);
    }

    fn reproject(&mut self, index: Option<IndexRef<'_, K>>, change: impl FnOnce(&mut Self)) {
        let first = self.bookmark.map_or_else(
            || {
                self.rows
                    .lookup(None)
                    .get(self.viewport.first())
                    .map(|row| row.key)
            },
            |b| b.first,
        );
        let visible = self.viewport.contains(self.index);
        let current = self.preferred.or_else(|| self.current());
        change(self);
        self.rows.refresh(&self.expanded);
        let rows = self.rows.lookup(index);
        self.preferred = current;
        let active = current
            .and_then(|key| rows.find(key))
            .unwrap_or_else(|| self.index.min(rows.len().saturating_sub(1)));
        let top = first.and_then(|key| rows.find(key));
        if index.is_none()
            || self.bookmark.is_none_or(|b| b.count != rows.len())
            || active != self.index
            || top != Some(self.viewport.first())
        {
            self.viewport.restore(top);
            self.viewport.reveal |= visible && current.is_some();
        }
        self.index = active;
        self.bookmark = index.map(|_| Bookmark {
            current: rows.get(active).map(|row| row.key),
            first: rows.get(self.viewport.first()).map(|row| row.key),
            count: rows.len(),
        });
    }
}
