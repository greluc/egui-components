use crate::{Density, Message, Profile, Rgb};

/// An accent choice independent of display mode, density and language.
///
/// ```
/// use flieder_design::{Density, Mode, Theme};
///
/// let profile = Theme::Violet.profile(Density::Comfortable);
/// let palette = profile.palette(Mode::DarkContrast);
/// assert_eq!(palette.mode, Mode::DarkContrast);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Theme {
    /// Shared preset with lime actions in Dark and violet actions in Light.
    #[default]
    Violet,
    /// Sky blue.
    Sky,
    /// Blue-green.
    Teal,
    /// Warm orange.
    Orange,
    /// An opaque accent supplied by the user or team.
    Custom(Rgb),
}

impl Theme {
    /// Built-in choices in stable presentation order.
    pub const BUILT_INS: [Self; 4] = [Self::Violet, Self::Sky, Self::Teal, Self::Orange];

    /// Returns the stable key for the kind of theme.
    /// Store the accent alongside `custom` to distinguish individual colours.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::Sky => "sky",
            Self::Teal => "teal",
            Self::Orange => "orange",
            Self::Custom(_) => "custom",
        }
    }

    /// Returns the shared message for the theme chooser.
    #[must_use]
    pub const fn label(self) -> Message {
        match self {
            Self::Violet => Message::Violet,
            Self::Sky => Message::Sky,
            Self::Teal => Message::Teal,
            Self::Orange => Message::Orange,
            Self::Custom(_) => Message::Custom,
        }
    }

    /// Returns the original seed before adapting it to the chosen mode.
    #[must_use]
    pub const fn accent(self) -> Rgb {
        match self {
            Self::Violet => Rgb::VIOLET,
            Self::Sky => Rgb::SKY,
            Self::Teal => Rgb::TEAL,
            Self::Orange => Rgb::ORANGE,
            Self::Custom(colour) => colour,
        }
    }

    /// Combines the theme's unmodified seed with a density preference.
    #[must_use]
    pub const fn profile(self, density: Density) -> Profile {
        match self {
            Self::Violet => Profile::brand(density),
            Self::Sky | Self::Teal | Self::Orange | Self::Custom(_) => {
                Profile::new(self.accent(), density)
            }
        }
    }
}
