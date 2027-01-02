use crate::{ErrorMarker, Mode, Rgb, Surfaces};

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
    /// Link ink and keyboard focus.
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
        Self::brand(Mode::Dark)
    }
}

impl Palette {
    /// Returns a backed marker for neutral light high contrast with the default error ink.
    /// Keep using [`Self::error`] for running text, including the correction beside a marker.
    #[must_use]
    pub fn error_marker(&self) -> Option<ErrorMarker> {
        (self.mode == Mode::LightContrast
            && self.error == base_inks(self.mode).error
            && self.error != self.text)
            .then_some(ErrorMarker {
                ink: Rgb::CORAL,
                fill: Rgb::BLACK,
            })
    }

    pub(crate) fn with_brand_surfaces(mut self, surfaces: Surfaces) -> Self {
        self.canvas = surfaces.canvas;
        self.panel = surfaces.panel;
        self.control = surfaces.control;
        self.selection = surfaces
            .selection
            .unwrap_or_else(|| self.control.tint(Rgb::VIOLET));
        let targets = [self.canvas, self.panel, self.control, self.selection];
        let endpoint = if self.mode.is_dark() {
            Rgb::WHITE
        } else {
            Rgb::BLACK
        };
        for ink in [
            &mut self.accent,
            &mut self.error,
            &mut self.warning,
            &mut self.success,
        ] {
            *ink = fit(*ink, endpoint, &targets, self.mode.text_minimum());
        }
        self.border = fit(
            self.border,
            endpoint,
            &targets,
            crate::metrics::BORDER_MINIMUM,
        );
        self
    }

    /// Adapts the seed to every supported surface without recolouring status messages.
    #[must_use]
    pub fn new(mode: Mode, seed: Rgb) -> Self {
        Self::from_surfaces(mode, seed, Surfaces::for_mode(mode))
    }

    pub(crate) fn from_surfaces(mode: Mode, seed: Rgb, surfaces: Surfaces) -> Self {
        let Surfaces {
            canvas,
            panel,
            control,
            selection,
        } = surfaces;
        let BaseInks {
            text,
            secondary,
            border,
            warning,
            error,
            success,
        } = base_inks(mode);
        let selection = selection.unwrap_or_else(|| control.tint(seed));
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
    // Each tint advances at least one channel towards the black or white endpoint.
    while colour != endpoint
        && surfaces
            .iter()
            .any(|&other| colour.contrast(other) < minimum)
    {
        colour = colour.tint(endpoint);
    }
    colour
}

struct BaseInks {
    text: Rgb,
    secondary: Rgb,
    border: Rgb,
    warning: Rgb,
    error: Rgb,
    success: Rgb,
}

const fn base_inks(mode: Mode) -> BaseInks {
    match mode {
        Mode::Dark => BaseInks {
            text: Rgb::new(248, 246, 255),
            secondary: Rgb::new(205, 200, 219),
            border: Rgb::new(158, 151, 174),
            warning: Rgb::new(255, 207, 123),
            error: Rgb::new(255, 177, 186),
            success: Rgb::new(116, 227, 181),
        },
        Mode::Light => BaseInks {
            text: Rgb::new(30, 25, 42),
            secondary: Rgb::new(75, 70, 91),
            border: Rgb::new(113, 106, 130),
            warning: Rgb::new(107, 60, 0),
            error: Rgb::new(147, 20, 54),
            success: Rgb::new(0, 85, 60),
        },
        Mode::DarkContrast => BaseInks {
            text: Rgb::WHITE,
            secondary: Rgb::WHITE,
            border: Rgb::WHITE,
            warning: Rgb::new(255, 238, 166),
            error: Rgb::new(255, 194, 223),
            success: Rgb::new(186, 255, 0),
        },
        Mode::LightContrast => BaseInks {
            text: Rgb::BLACK,
            secondary: Rgb::BLACK,
            border: Rgb::BLACK,
            warning: Rgb::new(80, 45, 0),
            error: Rgb::new(112, 0, 30),
            success: Rgb::new(0, 60, 43),
        },
    }
}
