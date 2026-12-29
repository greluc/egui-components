use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::Hash;

use egui::Modifiers;

use super::keyboard::Search;
use super::projection::Projection;
use super::viewport::Viewport;
use super::{DataError, Direction, Sort};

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

    /// Supplies nodes in preorder with zero-based depths and initially collapsed branches.
    ///
    /// # Errors
    ///
    /// Duplicate keys or missing parents leave the view unchanged.
    pub fn set_tree(
        &mut self,
        nodes: impl IntoIterator<Item = (K, usize)>,
    ) -> Result<(), DataError> {
        let rows = Projection::from_preorder(nodes)?;
        self.update(|state| state.rows = rows);
        Ok(())
    }

    /// Sorts each sibling group using the host's ascending comparison.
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
            self.update(|state| {
                if expanded {
                    state.expanded.insert(key);
                } else {
                    state.expanded.remove(&key);
                }
            });
        }
    }

    fn update(&mut self, change: impl FnOnce(&mut Self)) {
        let first = self.rows.get(self.viewport.first());
        let visible = (self.viewport.first()..self.viewport.first() + self.viewport.page())
            .contains(&self.index);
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
        self.viewport.reveal = true;
    }

    pub(super) fn choose(&mut self, index: usize, modifiers: Modifiers) {
        let previous = self.current();
        self.move_to(index);
        let Some(key) = self.current() else { return };
        if self.selection == Selection::None {
            return;
        }
        let multiple = self.selection == Selection::Multiple;
        if !multiple || !modifiers.command {
            self.selected.clear();
        }
        if multiple && modifiers.shift {
            let anchor = self.anchor.or(previous).unwrap_or(key);
            self.anchor = Some(anchor);
            let start = self.rows.find(anchor).unwrap_or(self.index);
            for i in start.min(self.index)..=start.max(self.index) {
                if let Some(row) = self.rows.get(i) {
                    self.selected.insert(row.key);
                }
            }
        } else {
            self.set_selected(key, !self.is_selected(key));
        }
    }
}
