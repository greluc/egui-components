//! A single keyboard stop for a labelled group of mutually exclusive choices.

mod segment;
mod segment_layout;

pub use segment::{Kind, Segment, preview, show};

/// Feedback painted on one option in a read-only sample.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum PreviewState {
    /// No interaction.
    Rest,
    /// Pointer over the option.
    Hovered,
    /// Primary pointer held down.
    Pressed,
    /// Keyboard focus ring.
    Focused,
    /// Unavailable option.
    Disabled,
}

/// A selection and an independent visual target for one group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preview<K> {
    /// Key with the selection indicator.
    pub selected: K,
    /// Key to illustrate, leaving the other options at rest.
    pub target: K,
    /// Feedback for the target if it is available.
    pub state: PreviewState,
}
