use crate::{Mode, Rgb};

/// Resolved semantic colours for one mode and accent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Palette {
    /// Lightness and contrast used to resolve this palette.
    pub mode: Mode,
    /// Workspace background.
    pub canvas: Rgb,
    /// Window and notice background.
    pub panel: Rgb,
    /// Resting control surface.
    pub control: Rgb,
    /// Selected row or toggle background.
    pub selection: Rgb,
    /// Primary label and value colour.
    pub text: Rgb,
    /// Explanatory label colour.
    pub secondary: Rgb,
    /// Control boundaries and separators.
    pub border: Rgb,
    /// Link ink, focus and primary action outline.
    pub accent: Rgb,
    /// Primary action surface, distinct from link ink.
    pub accent_fill: Rgb,
    /// Text over a primary action.
    pub on_accent: Rgb,
    /// Non-critical warning ink.
    pub warning: Rgb,
    /// Error message ink.
    pub error: Rgb,
    /// Successful operation ink.
    pub success: Rgb,
}

impl Default for Palette {
    fn default() -> Self {
        Self::new(Mode::Dark, Rgb::VIOLET)
    }
}

impl Palette {
    /// Adapts the seed to every supported surface without recolouring status messages.
    #[must_use]
    pub fn new(mode: Mode, seed: Rgb) -> Self {
        let Base {
            canvas,
            panel,
            control,
            text,
            secondary,
            border,
            warning,
            error,
            success,
        } = base(mode);
        let selection = control.tint(seed);
        let target = if mode.is_dark() {
            Rgb::WHITE
        } else {
            Rgb::BLACK
        };
        let minimum = mode.text_minimum();
        let accent = fit(seed, target, &[control, selection, panel, canvas], minimum);
        let (on_accent, endpoint) = if seed.contrast(Rgb::BLACK) > seed.contrast(Rgb::WHITE) {
            (Rgb::BLACK, Rgb::WHITE)
        } else {
            (Rgb::WHITE, Rgb::BLACK)
        };
        let accent_fill = fit(seed, endpoint, &[on_accent], minimum);
        Self {
            mode,
            canvas,
            panel,
            control,
            selection,
            text,
            secondary,
            border,
            accent,
            accent_fill,
            on_accent,
            warning,
            error,
            success,
        }
    }
}

fn fit(mut colour: Rgb, endpoint: Rgb, surfaces: &[Rgb], minimum: f64) -> Rgb {
    // Each tint advances at least one channel towards a passing black or white endpoint.
    while colour != endpoint
        && surfaces
            .iter()
            .any(|&other| colour.contrast(other) < minimum)
    {
        colour = colour.tint(endpoint);
    }
    colour
}

struct Base {
    canvas: Rgb,
    panel: Rgb,
    control: Rgb,
    text: Rgb,
    secondary: Rgb,
    border: Rgb,
    warning: Rgb,
    error: Rgb,
    success: Rgb,
}

fn base(mode: Mode) -> Base {
    match mode {
        Mode::Dark => Base {
            canvas: Rgb::new(20, 18, 27),
            panel: Rgb::new(31, 28, 41),
            control: Rgb::new(44, 40, 56),
            text: Rgb::new(248, 246, 255),
            secondary: Rgb::new(205, 200, 219),
            border: Rgb::new(158, 151, 174),
            warning: Rgb::new(255, 207, 123),
            error: Rgb::new(255, 177, 186),
            success: Rgb::new(116, 227, 181),
        },
        Mode::Light => Base {
            canvas: Rgb::new(246, 245, 250),
            panel: Rgb::WHITE,
            control: Rgb::new(239, 237, 245),
            text: Rgb::new(30, 25, 42),
            secondary: Rgb::new(75, 70, 91),
            border: Rgb::new(113, 106, 130),
            warning: Rgb::new(107, 60, 0),
            error: Rgb::new(147, 20, 54),
            success: Rgb::new(0, 85, 60),
        },
        Mode::DarkContrast => Base {
            canvas: Rgb::BLACK,
            panel: Rgb::BLACK,
            control: Rgb::new(16, 16, 16),
            text: Rgb::WHITE,
            secondary: Rgb::WHITE,
            border: Rgb::WHITE,
            warning: Rgb::new(255, 232, 133),
            error: Rgb::new(255, 195, 205),
            success: Rgb::new(143, 255, 201),
        },
        Mode::LightContrast => Base {
            canvas: Rgb::WHITE,
            panel: Rgb::WHITE,
            control: Rgb::new(248, 248, 248),
            text: Rgb::BLACK,
            secondary: Rgb::BLACK,
            border: Rgb::BLACK,
            warning: Rgb::new(80, 45, 0),
            error: Rgb::new(112, 0, 30),
            success: Rgb::new(0, 60, 43),
        },
    }
}
