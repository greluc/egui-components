/// How a range affects keys selected before the gesture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RangeMode {
    /// Keep only the keys in this range.
    Replace,
    /// Preserve other selections, including objects outside the filter.
    Add,
}

/// An input gesture expressed in stable object keys.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Request<K> {
    /// Move the cursor without changing selection.
    Focus(K),
    /// Focus and select just this object.
    Choose(K),
    /// Focus this object and invert its membership of the selection.
    Toggle(K),
    /// Use [`State::range`](super::State::range) before sorting or filtering the view.
    Extend {
        /// Object at the fixed end of the range.
        anchor: K,
        /// Object at the moving end, including when moving backwards.
        focused: K,
        /// Whether to retain other selected objects.
        mode: RangeMode,
    },
    /// Ask the host to remove selected objects, leaving the model unchanged.
    Remove,
}
