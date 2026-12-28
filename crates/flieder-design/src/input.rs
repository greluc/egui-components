/// Input capabilities available simultaneously, independent of screen size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    /// Only precise pointing devices and keyboard input are available.
    Precise,
    /// A touch screen or another coarse pointer is available.
    Touch,
}
