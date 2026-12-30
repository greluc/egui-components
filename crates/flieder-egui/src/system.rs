//! Host-reported preferences that apply independently of the chosen palette.

mod colours;

pub use colours::{ColourPair, ForcedColours};
use egui::{Context, Style, ViewportId};
use flieder_design::{Mode, SystemMode};

use crate::{Motion, ViewTheme};

/// One complete system report in logical units.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Settings {
    /// Host-resolved scheme, including an explicit neutral report.
    pub mode: SystemMode,
    /// Host preference for reduced motion.
    pub motion: Motion,
    /// Minimum caret width in logical points, if reported.
    pub cursor_width: Option<u16>,
    text_scale: f32,
    forced: Option<(Mode, ForcedColours)>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: SystemMode::Unreported,
            motion: Motion::Standard,
            cursor_width: None,
            text_scale: 1.0,
            forced: None,
        }
    }
}

impl Settings {
    /// Accepts a finite, positive factor relative to the host's unscaled type.
    #[must_use]
    pub const fn with_text_scale(mut self, factor: f32) -> Option<Self> {
        if factor.is_finite() && factor > 0.0 {
            self.text_scale = factor;
            Some(self)
        } else {
            None
        }
    }

    /// Returns the current text multiplier.
    #[must_use]
    pub const fn text_scale(self) -> f32 {
        self.text_scale
    }

    /// Sets the minimum caret width independently of the colour preference.
    #[must_use]
    pub const fn with_cursor_width(mut self, points: u16) -> Self {
        self.cursor_width = Some(points);
        self
    }

    /// Supplies complete platform pairs while the system forces its own colours.
    #[must_use]
    pub fn with_forced_colours(mut self, colours: ForcedColours) -> Self {
        self.forced = Some((colours.mode(), colours));
        self
    }

    /// Returns the active system pairs, if supplied.
    #[must_use]
    pub const fn forced_colours(self) -> Option<ForcedColours> {
        match self.forced {
            Some((_, colours)) => Some(colours),
            None => None,
        }
    }

    /// Supplies the current platform motion preference.
    #[must_use]
    pub const fn with_motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// Wakes the affected viewport on a changed report, retaining the last one if absent.
    pub fn update(&mut self, ctx: &Context, viewport: ViewportId, report: Option<Self>) {
        if let Some(next) = report
            && next != *self
        {
            *self = next;
            ctx.request_repaint_of(viewport);
        }
    }

    /// Applies forced colours and motion to a copy of the saved view.
    #[must_use]
    pub const fn resolve(self, mut theme: ViewTheme) -> ViewTheme {
        if matches!(self.motion, Motion::Reduced) {
            theme.motion = Motion::Reduced;
        }
        match self.forced {
            Some((mode, colours)) => colours.resolve(theme, mode),
            None => theme,
        }
    }

    /// Builds a style on a settings change from the original, unscaled host baseline.
    #[must_use]
    pub fn style(self, baseline: &Style, theme: ViewTheme) -> Style {
        let mut style = baseline.clone();
        self.resolve(theme).apply(&mut style);
        for font in style
            .text_styles
            .values_mut()
            .chain(style.override_font_id.iter_mut())
        {
            font.size *= self.text_scale;
        }
        if let Some(width) = self.cursor_width {
            let stroke = &mut style.visuals.text_cursor.stroke;
            stroke.width = stroke.width.max(f32::from(width));
        }
        style
    }
}

/// Tracks a desktop that embeds its initial text factor in display scaling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayScale {
    embedded: Option<f32>,
}

impl Default for DisplayScale {
    fn default() -> Self {
        Self {
            embedded: Some(1.0),
        }
    }
}

impl DisplayScale {
    /// Captures the initial text multiplier for X11 or `XWayland` hosts that include it in DPI.
    #[must_use]
    pub const fn x11() -> Self {
        Self { embedded: None }
    }

    /// Retains the first available report even if it arrives after the initial frame.
    pub const fn observe(&mut self, report: Option<Settings>) {
        if self.embedded.is_none()
            && let Some(settings) = report
        {
            self.embedded = Some(settings.text_scale);
        }
    }

    /// Corrects the saved application zoom while preserving monitor DPI and live text sizing.
    #[must_use]
    pub fn zoom(self, application_zoom: f32) -> f32 {
        application_zoom / self.embedded.unwrap_or(1.0)
    }
}
