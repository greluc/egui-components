//! Host-supplied contrast pairs for a complete viewport.

use egui::Visuals;
use flieder_design::{ControlColours, ControlSurfaces, Focus, Mode, Rgb, Selection};

use crate::{ViewTheme, appearance::colour};

/// Opaque background and foreground supplied together by the platform.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColourPair {
    /// Surface behind the text.
    pub fill: Rgb,
    /// Text and symbols on that surface.
    pub ink: Rgb,
}

impl ColourPair {
    /// Keeps the two reported roles together.
    #[must_use]
    pub const fn new(fill: Rgb, ink: Rgb) -> Self {
        Self { fill, ink }
    }
}

/// Complete system colours for a host that reports forced contrast.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ForcedColours {
    /// Window and editable text.
    pub window: ColourPair,
    /// Button face and label.
    pub button: ColourPair,
    /// Selected text and rows.
    pub highlight: ColourPair,
    /// Link ink on the window surface.
    pub hotlight: Rgb,
}

impl ForcedColours {
    pub(super) fn mode(self) -> Mode {
        if self.window.fill.contrast(Rgb::BLACK) < self.window.ink.contrast(Rgb::BLACK) {
            Mode::DarkContrast
        } else {
            Mode::LightContrast
        }
    }

    pub(super) const fn resolve(self, mut theme: ViewTheme, mode: Mode) -> ViewTheme {
        let p = &mut theme.palette;
        p.mode = mode;
        p.canvas = self.window.fill;
        p.panel = self.window.fill;
        p.control = self.window.fill;
        p.text = self.window.ink;
        p.secondary = self.window.ink;
        p.border = self.window.ink;
        p.accent = self.highlight.fill;
        p.accent_fill = self.button.fill;
        p.on_accent = self.button.ink;
        p.selection = self.highlight.fill;
        p.warning = self.window.ink;
        p.error = self.window.ink;
        p.success = self.window.ink;
        let selection = Selection::new(self.highlight.fill, self.highlight.ink, self.window.ink);
        let focus = Focus::new(self.window.ink, self.window.fill);
        let face = self.button.fill;
        theme.controls = Some(
            ControlColours::new(self.hotlight, self.button.ink, focus, selection)
                .with_surfaces(ControlSurfaces::new(face, face, face)),
        );
        theme.forced_colours = Some(self);
        theme
    }

    pub(crate) fn apply(self, visuals: &mut Visuals) {
        let buttons = &mut visuals.widgets;
        for button in [
            &mut buttons.inactive,
            &mut buttons.hovered,
            &mut buttons.active,
            &mut buttons.open,
        ] {
            button.fg_stroke.color = colour(self.button.ink);
        }
        visuals.selection.stroke.color = colour(self.highlight.ink);
        visuals.text_cursor.stroke.color = colour(self.window.ink);
        visuals.table.hovered_row_fill = Some(colour(self.window.fill));
    }
}
