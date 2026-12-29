/// Input capabilities available simultaneously, independent of screen size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    /// Only precise pointing devices and keyboard input are available.
    Precise,
    /// A touch screen or another coarse pointer is available.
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
    /// Touch or another coarse pointer is the sole pointing method.
    Touch,
    /// Precise and coarse pointing are available together.
    Hybrid,
}
