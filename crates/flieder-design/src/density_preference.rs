use crate::{Capabilities, Density};

/// A person's saved control size, independent of the current devices and palette.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DensityPreference {
    /// Use the desktop default on precise-only devices and touch sizing elsewhere.
    #[default]
    Automatic,
    /// Use smaller controls wherever a precise pointer is available.
    Compact,
    /// Use regular controls wherever a precise pointer is available.
    Comfortable,
    /// Use the largest targets on all devices.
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
            (Capabilities::Unknown | Capabilities::Touch, _)
            | (_, Self::Touch)
            | (Capabilities::Hybrid, Self::Automatic) => Density::Touch,
            (Capabilities::Precise, Self::Automatic) => desktop,
            (_, Self::Compact) => Density::Compact,
            (_, Self::Comfortable) => Density::Comfortable,
        }
    }
}
