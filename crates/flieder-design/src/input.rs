/// Input capabilities available simultaneously, independent of screen size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    /// Only precise pointing devices and keyboard input are available.
    Precise,
    /// Direct touch input is confirmed.
    Touch,
}

/// Simultaneous input capabilities reported by the host.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Capabilities {
    /// There is no reliable device information.
    #[default]
    Unknown,
    /// Only precise pointing and keyboard input are available.
    Precise,
    /// Direct touch is confirmed with no known precise pointer.
    Touch,
    /// Precise pointing and direct touch are both confirmed.
    Hybrid,
}

impl Capabilities {
    /// Returns whether a device report or direct contact confirms touch input.
    #[must_use]
    pub const fn has_touch(self) -> bool {
        matches!(self, Self::Touch | Self::Hybrid)
    }
}
