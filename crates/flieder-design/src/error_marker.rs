use crate::Rgb;

/// Paired colours for a correction symbol or a short, passive error label.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct ErrorMarker {
    /// Symbol and label colour on the marker's own fill.
    pub ink: Rgb,
    /// Opaque backing for the entire symbol or label.
    pub fill: Rgb,
}
