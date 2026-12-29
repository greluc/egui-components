/// The four resolved lightness and contrast combinations.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Mode {
    /// Dark surfaces with regular contrast.
    #[default]
    Dark,
    /// Light surfaces with regular contrast.
    Light,
    /// Dark surfaces with enhanced contrast.
    DarkContrast,
    /// Light surfaces with enhanced contrast.
    LightContrast,
}

impl Mode {
    /// Stable presentation order for a mode chooser.
    pub const ALL: [Self; 4] = [
        Self::Dark,
        Self::Light,
        Self::DarkContrast,
        Self::LightContrast,
    ];

    /// Returns the stable key shared by token consumers and web mode selectors.
    #[must_use]
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::DarkContrast => "dark-contrast",
            Self::LightContrast => "light-contrast",
        }
    }

    /// Whether the controls sit on dark surfaces.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark | Self::DarkContrast)
    }

    /// Whether the text and stroke requirements are enhanced.
    #[must_use]
    pub const fn is_contrast(self) -> bool {
        matches!(self, Self::DarkContrast | Self::LightContrast)
    }

    /// Minimum unrounded ratio for text, including secondary labels.
    #[must_use]
    pub const fn text_minimum(self) -> f64 {
        if self.is_contrast() { 7.0 } else { 4.5 }
    }
}

/// A report from the host, separate from the user's saved choice.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum SystemMode {
    /// The platform supplied no scheme information.
    #[default]
    Unreported,
    /// The platform explicitly permits either scheme.
    NoPreference,
    /// The platform provided a resolved colour mode.
    Preferred(Mode),
}

/// A stored choice independent of the current desktop appearance.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Preference {
    /// Follow the platform's resolved mode when available.
    #[default]
    System,
    /// Keep a manual choice across desktop changes.
    Fixed(Mode),
}

impl Preference {
    /// Applies distinct host choices for an unavailable signal and an explicitly neutral scheme.
    #[must_use]
    pub const fn resolve_report(self, report: SystemMode, unreported: Mode, neutral: Mode) -> Mode {
        match self {
            Self::Fixed(mode) => mode,
            Self::System => match report {
                SystemMode::Unreported => unreported,
                SystemMode::NoPreference => neutral,
                SystemMode::Preferred(mode) => mode,
            },
        }
    }

    /// Applies a host fallback only when the system has no preference.
    #[must_use]
    pub fn resolve(self, system: Option<Mode>, fallback: Mode) -> Mode {
        match self {
            Self::System => system.unwrap_or(fallback),
            Self::Fixed(mode) => mode,
        }
    }
}
