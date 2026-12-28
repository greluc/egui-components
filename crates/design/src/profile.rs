use crate::{Mode, Palette, Rgb};

/// Control sizes in logical points before host scaling.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Density {
    /// Dense desktop controls.
    Compact,
    /// Standard desktop controls.
    #[default]
    Comfortable,
    /// Larger targets for touch input.
    Touch,
}

impl Density {
    /// Minimum control height in logical points before host scaling.
    #[must_use]
    pub fn target(self) -> f32 {
        match self {
            Self::Compact => 28.0,
            Self::Comfortable => 36.0,
            Self::Touch => 44.0,
        }
    }

    /// Horizontal and vertical spacing between neighbouring controls.
    #[must_use]
    pub fn gap(self) -> f32 {
        match self {
            Self::Compact => 6.0,
            Self::Comfortable => 8.0,
            Self::Touch => 12.0,
        }
    }
}

/// A personal or team profile independent of accessibility preferences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Profile {
    /// The original accent seed, retained across mode changes.
    pub accent: Rgb,
    /// Preferred spacing before any host-specific target adjustment.
    pub density: Density,
}

impl Default for Profile {
    fn default() -> Self {
        Self::new(Rgb::VIOLET, Density::Comfortable)
    }
}

impl Profile {
    /// Combines an opaque accent and a density preset.
    #[must_use]
    pub fn new(accent: Rgb, density: Density) -> Self {
        Self { accent, density }
    }

    /// Selects the personal profile, then the team profile, then the product default.
    #[must_use]
    pub fn resolve(personal: Option<Self>, team: Option<Self>, product: Self) -> Self {
        personal.or(team).unwrap_or(product)
    }

    /// Resolves the selected accent against the user's mode.
    #[must_use]
    pub fn palette(self, mode: Mode) -> Palette {
        Palette::new(mode, self.accent)
    }
}
