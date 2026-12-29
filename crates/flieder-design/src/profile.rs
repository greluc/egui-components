use crate::{ContrastError, Input, Mode, Palette, Rgb, Surfaces};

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
    /// Keeps touch targets large on hybrid devices even when a mouse is in use.
    #[must_use]
    pub const fn for_input(self, input: Input) -> Self {
        match input {
            Input::Precise => self,
            Input::Touch => Self::Touch,
        }
    }

    /// Minimum control height in logical points before host scaling.
    #[must_use]
    pub const fn target(self) -> f32 {
        match self {
            Self::Compact => 28.0,
            Self::Comfortable => 36.0,
            Self::Touch => 48.0,
        }
    }

    /// Horizontal and vertical spacing between neighbouring controls.
    #[must_use]
    pub const fn gap(self) -> f32 {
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
    brand: bool,
}

impl Default for Profile {
    fn default() -> Self {
        Self::brand(Density::Comfortable)
    }
}

impl Profile {
    /// Combines an opaque accent and a density preset.
    #[must_use]
    pub const fn new(accent: Rgb, density: Density) -> Self {
        Self {
            accent,
            density,
            brand: false,
        }
    }

    pub(crate) const fn brand(density: Density) -> Self {
        Self {
            accent: Rgb::VIOLET,
            density,
            brand: true,
        }
    }

    fn uses_brand(self) -> bool {
        self.brand && self.accent == Rgb::VIOLET
    }

    /// Returns the profile's starting surfaces for product overrides.
    #[must_use]
    pub fn surfaces(self, mode: Mode) -> Surfaces {
        let mut surfaces = Surfaces::for_mode(mode);
        if self.uses_brand() {
            match mode {
                Mode::Dark => {
                    surfaces.canvas = Rgb::new(0x16, 0x18, 0x1c);
                    surfaces.panel = Rgb::new(0x22, 0x25, 0x2a);
                }
                Mode::Light => surfaces.canvas = Rgb::new(0xf1, 0xf2, 0xf4),
                Mode::DarkContrast | Mode::LightContrast => {}
            }
        }
        surfaces
    }

    /// Selects the personal profile, then the team profile, then the product default.
    #[must_use]
    pub fn resolve(personal: Option<Self>, team: Option<Self>, product: Self) -> Self {
        personal.or(team).unwrap_or(product)
    }

    /// Resolves the selected accent against the user's mode.
    #[must_use]
    pub fn palette(self, mode: Mode) -> Palette {
        self.resolve_palette(mode, self.surfaces(mode))
    }

    fn resolve_palette(self, mode: Mode, surfaces: Surfaces) -> Palette {
        let mut palette = Palette::from_surfaces(mode, self.accent, surfaces);
        if self.uses_brand() {
            palette.accent_fill = Rgb::LIME;
            palette.on_accent = Rgb::AUBERGINE;
        }
        palette
    }

    /// Resolves the accent against product surfaces and checks all resulting pairs.
    ///
    /// # Errors
    ///
    /// Returns the first pair below the minimum for the chosen mode.
    ///
    /// # Examples
    ///
    /// ```
    /// use flieder_design::{Density, Mode, Rgb, Theme};
    ///
    /// let profile = Theme::Sky.profile(Density::Comfortable);
    /// let mut surfaces = profile.surfaces(Mode::Dark);
    /// surfaces.canvas = Rgb::new(0x12, 0x20, 0x2d);
    /// let palette = profile.palette_with_surfaces(Mode::Dark, surfaces)?;
    /// assert_eq!(palette.canvas, surfaces.canvas);
    /// # Ok::<(), flieder_design::ContrastError>(())
    /// ```
    pub fn palette_with_surfaces(
        self,
        mode: Mode,
        surfaces: Surfaces,
    ) -> Result<Palette, ContrastError> {
        let palette = self.resolve_palette(mode, surfaces);
        palette.validate()?;
        Ok(palette)
    }
}
