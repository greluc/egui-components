use crate::{Mode, Rgb};

/// Product backgrounds used to resolve the accent for a mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Surfaces {
    /// Workspace background.
    pub canvas: Rgb,
    /// Window and notice background.
    pub panel: Rgb,
    /// Resting control surface.
    pub control: Rgb,
    /// Selected row or toggle background, derived from the control and seed when absent.
    pub selection: Option<Rgb>,
}

impl Surfaces {
    /// Returns the backgrounds for personal seeds and theme files with automatic selection tinting.
    #[must_use]
    pub const fn for_mode(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self {
                canvas: Rgb::new(20, 18, 27),
                panel: Rgb::new(31, 28, 41),
                control: Rgb::new(44, 40, 56),
                selection: None,
            },
            Mode::Light => Self {
                canvas: Rgb::new(246, 245, 250),
                panel: Rgb::WHITE,
                control: Rgb::new(239, 237, 245),
                selection: None,
            },
            Mode::DarkContrast => Self {
                canvas: Rgb::BLACK,
                panel: Rgb::BLACK,
                control: Rgb::new(16, 16, 16),
                selection: None,
            },
            Mode::LightContrast => Self {
                canvas: Rgb::WHITE,
                panel: Rgb::WHITE,
                control: Rgb::new(248, 248, 248),
                selection: None,
            },
        }
    }
}
