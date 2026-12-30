use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::hash::Hash;
use std::sync::Arc;

/// Invalid input order for a collection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DataError {
    /// A stable key occurs more than once.
    DuplicateKey,
    /// A node is missing its parent in the supplied preorder.
    MissingParent,
}

impl Display for DataError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::DuplicateKey => "Duplicate collection key",
            Self::MissingParent => "Tree depth skips a parent",
        })
    }
}

impl Error for DataError {}

#[derive(Clone, Copy, Debug)]
pub(super) struct Entry<K> {
    pub key: K,
    pub parent: Option<K>,
    pub depth: usize,
    pub branch: bool,
}

#[derive(Clone)]
struct Index<K> {
    count: usize,
    key: Arc<dyn Fn(usize) -> K + Send + Sync>,
    position: Arc<dyn Fn(K) -> Option<usize> + Send + Sync>,
}

impl<K> fmt::Debug for Index<K> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Index")
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
pub(super) struct Projection<K> {
    index: Option<Index<K>>,
    entries: Vec<Entry<K>>,
    visible: Vec<usize>,
    pub depth: usize,
}

impl<K: Copy + Eq + Hash> Projection<K> {
    pub(super) const fn empty() -> Self {
        Self {
            index: None,
            entries: Vec::new(),
            visible: Vec::new(),
            depth: 0,
        }
    }

    pub(super) fn indexed(
        count: usize,
        key: impl Fn(usize) -> K + Send + Sync + 'static,
        position: impl Fn(K) -> Option<usize> + Send + Sync + 'static,
    ) -> Self {
        Self {
            index: Some(Index {
                count,
                key: Arc::new(key),
                position: Arc::new(position),
            }),
            ..Self::empty()
        }
    }

    pub(super) fn from_preorder(
        data: impl IntoIterator<Item = (K, usize, bool)>,
    ) -> Result<Self, DataError> {
        let data = data.into_iter();
        let mut keys = HashSet::with_capacity(data.size_hint().0);
        let mut entries: Vec<Entry<K>> = Vec::with_capacity(data.size_hint().0);
        let mut path = Vec::new();
        for (key, depth, branch) in data {
            if !keys.insert(key) {
                return Err(DataError::DuplicateKey);
            }
            if depth > path.len() {
                return Err(DataError::MissingParent);
            }
            if depth == path.len()
                && let Some(previous) = entries.last_mut()
            {
                previous.branch = true;
            }
            path.truncate(depth);
            entries.push(Entry {
                key,
                parent: path.last().copied(),
                depth,
                branch,
            });
            path.push(key);
        }
        Ok(Self {
            index: None,
            entries,
            visible: Vec::new(),
            depth: 0,
        })
    }

    pub(super) fn refresh(&mut self, expanded: &HashSet<K>) {
        self.visible.clear();
        self.depth = 0;
        let mut maximum = 0;
        for (index, item) in self.entries.iter().enumerate() {
            if item.depth <= maximum {
                self.visible.push(index);
                self.depth = self.depth.max(item.depth);
                maximum = item.depth + usize::from(item.branch && expanded.contains(&item.key));
            }
        }
    }

    pub(super) fn lookup<'a>(&'a self, borrowed: Option<IndexRef<'a, K>>) -> Lookup<'a, K> {
        Lookup {
            index: borrowed.or_else(|| {
                self.index.as_ref().map(|source| IndexRef {
                    count: source.count,
                    key: source.key.as_ref(),
                    position: source.position.as_ref(),
                })
            }),
            stored: self,
        }
    }

    pub(super) fn sort(&mut self, mut compare: impl FnMut(&K, &K) -> Ordering) {
        if self.index.is_some() {
            let rows = self.lookup(None);
            self.entries = (0..rows.len())
                .filter_map(|index| rows.get(index))
                .collect();
            self.index = None;
        }
        let by_key = |a: &Entry<K>, b: &Entry<K>| compare(&a.key, &b.key);
        if !self.entries.iter().any(|entry| entry.branch) {
            self.entries.sort_by(by_key);
            return;
        }
        let mut siblings: HashMap<_, Vec<_>> = HashMap::new();
        for entry in self.entries.drain(..) {
            siblings.entry(entry.parent).or_default().push(entry);
        }
        let mut by_key = by_key;
        for group in siblings.values_mut() {
            group.sort_by(&mut by_key);
        }
        let mut stack: Vec<_> = siblings
            .remove(&None)
            .unwrap_or_default()
            .into_iter()
            .rev()
            .collect();
        while let Some(entry) = stack.pop() {
            self.entries.push(entry);
            if let Some(children) = siblings.remove(&Some(entry.key)) {
                stack.extend(children.into_iter().rev());
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct IndexRef<'a, K> {
    pub count: usize,
    pub key: &'a dyn Fn(usize) -> K,
    pub position: &'a dyn Fn(K) -> Option<usize>,
}

#[derive(Clone, Copy)]
pub(super) struct Lookup<'a, K> {
    index: Option<IndexRef<'a, K>>,
    stored: &'a Projection<K>,
}

impl<'a, K: Copy + Eq> Lookup<'a, K> {
    pub(super) const fn len(self) -> usize {
        if let Some(source) = self.index {
            source.count
        } else {
            self.stored.visible.len()
        }
    }

    pub(super) fn get(self, index: usize) -> Option<Entry<K>> {
        if let Some(source) = self.index {
            return (index < source.count).then(|| Entry {
                key: (source.key)(index),
                parent: None,
                depth: 0,
                branch: false,
            });
        }
        self.stored
            .visible
            .get(index)
            .and_then(|&row| self.stored.entries.get(row))
            .copied()
    }

    pub(super) fn range(self, first: K, last: K) -> impl Iterator<Item = K> + 'a {
        let indices = match (self.find(first), self.find(last)) {
            (Some(a), Some(b)) => a.min(b)..a.max(b) + 1,
            _ => 0..0,
        };
        indices.filter_map(move |index| self.get(index).map(|row| row.key))
    }

    pub(super) fn find(self, key: K) -> Option<usize> {
        if let Some(source) = self.index {
            return (source.position)(key).filter(|&i| i < source.count && (source.key)(i) == key);
        }
        self.stored
            .visible
            .iter()
            .position(|&i| self.stored.entries.get(i).is_some_and(|row| row.key == key))
    }
}
