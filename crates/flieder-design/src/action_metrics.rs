/// Optional per-role minimum height and padding in logical points.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct ActionMetrics {
    /// Minimum height before text measurement and density floors.
    pub height: u8,
    /// Space on each side of the label.
    pub horizontal: u8,
    /// Space above and below the label.
    pub vertical: u8,
}

impl ActionMetrics {
    /// Sets the height and per-side padding for one role.
    #[must_use]
    pub const fn new(height: u8, horizontal: u8, vertical: u8) -> Self {
        Self {
            height,
            horizontal,
            vertical,
        }
    }
}
