use crate::{Capabilities, Density, Input};

/// A person's saved control size, independent of the current devices and palette.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DensityPreference {
    /// Use the desktop default until direct touch is confirmed.
    #[default]
    Automatic,
    /// Use smaller controls unless touch is the only known input.
    Compact,
    /// Use regular controls unless touch is the only known input.
    Comfortable,
    /// Prefer the largest targets while touch is available.
    Touch,
}

impl DensityPreference {
    /// Returns the explicit choice for a resolved size.
    #[must_use]
    pub const fn fixed(density: Density) -> Self {
        match density {
            Density::Compact => Self::Compact,
            Density::Comfortable => Self::Comfortable,
            Density::Touch => Self::Touch,
        }
    }

    /// Resolves the saved choice from simultaneous capabilities, independent of the last event.
    #[must_use]
    pub const fn resolve(self, capabilities: Capabilities, desktop: Density) -> Density {
        match (capabilities, self) {
            (Capabilities::Touch, _) | (Capabilities::Hybrid, Self::Automatic | Self::Touch) => {
                Density::Touch
            }
            (_, Self::Automatic | Self::Touch) => desktop.for_input(Input::Precise),
            (_, Self::Compact) => Density::Compact,
            (_, Self::Comfortable) => Density::Comfortable,
        }
    }
}
