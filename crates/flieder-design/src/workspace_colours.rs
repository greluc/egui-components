use crate::{Mode, Palette, Rgb};

/// Workspace layers and command states derived from an opaque palette.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceColours<T = Rgb> {
    /// Project and window headings.
    pub header: T,
    /// Decorative panel boundary.
    pub frame: T,
    /// Decorative row or section divider.
    pub divider: T,
    /// Diagram and plan background.
    pub plot: T,
    /// Reference grid without semantic content.
    pub grid: T,
    /// Active workspace in the application header.
    pub nav_marker: T,
    /// Local view, inspector or selection marker.
    pub marker: T,
    /// Boundary of a primary command at rest.
    pub primary_edge: T,
    /// Primary surface under the pointer.
    pub primary_hover: T,
    /// Boundary of a hovered or pressed primary command.
    pub primary_hover_edge: T,
    /// Primary surface during a press.
    pub primary_pressed: T,
}

impl<T> WorkspaceColours<T> {
    /// Converts all roles to a renderer's native colour type.
    #[must_use]
    pub fn map<U>(self, convert: impl Fn(T) -> U) -> WorkspaceColours<U> {
        WorkspaceColours {
            header: convert(self.header),
            frame: convert(self.frame),
            divider: convert(self.divider),
            plot: convert(self.plot),
            grid: convert(self.grid),
            nav_marker: convert(self.nav_marker),
            marker: convert(self.marker),
            primary_edge: convert(self.primary_edge),
            primary_hover: convert(self.primary_hover),
            primary_hover_edge: convert(self.primary_hover_edge),
            primary_pressed: convert(self.primary_pressed),
        }
    }
}

impl Palette {
    /// Enumerates the stable portable keys for exporters and embedded pages.
    pub fn roles(&self) -> impl Iterator<Item = (&'static str, Rgb)> {
        let w = self.workspace();
        [
            ("canvas", self.canvas),
            ("panel", self.panel),
            ("control", self.control),
            ("selection", self.selection),
            ("text", self.text),
            ("secondary", self.secondary),
            ("border", self.border),
            ("accent", self.accent),
            ("accent-fill", self.accent_fill),
            ("on-accent", self.on_accent),
            ("warning", self.warning),
            ("error", self.error),
            ("success", self.success),
            ("header", w.header),
            ("frame", w.frame),
            ("divider", w.divider),
            ("plot", w.plot),
            ("grid", w.grid),
            ("nav-marker", w.nav_marker),
            ("marker", w.marker),
            ("primary-edge", w.primary_edge),
            ("primary-hover", w.primary_hover),
            ("primary-hover-edge", w.primary_hover_edge),
            ("primary-pressed", w.primary_pressed),
        ]
        .into_iter()
    }

    /// Resolves shared layers, retaining the validated pairs of a personal palette.
    #[must_use]
    pub fn workspace(&self) -> WorkspaceColours {
        if *self != Self::brand(self.mode) {
            return WorkspaceColours {
                header: self.panel,
                frame: self.border,
                divider: self.border,
                plot: self.canvas,
                grid: self.border,
                nav_marker: self.accent,
                marker: self.accent,
                primary_edge: self.border,
                primary_hover: self.accent_fill,
                primary_hover_edge: self.border,
                primary_pressed: self.accent_fill,
            };
        }
        match self.mode {
            Mode::Dark => WorkspaceColours {
                header: Rgb::new(0x17, 0x18, 0x1a),
                frame: Rgb::new(0x38, 0x49, 0x55),
                divider: Rgb::new(0x38, 0x49, 0x55),
                plot: Rgb::new(0x15, 0x21, 0x2b),
                grid: Rgb::new(0x25, 0x35, 0x41),
                nav_marker: Rgb::LIME,
                marker: self.accent,
                primary_edge: Rgb::LIME,
                primary_hover: Rgb::new(0xc5, 0xf7, 0x89),
                primary_hover_edge: Rgb::LIME,
                primary_pressed: Rgb::new(0x98, 0xd4, 0x48),
            },
            Mode::Light => WorkspaceColours {
                header: Rgb::WHITE,
                frame: Rgb::new(0xce, 0xd5, 0xde),
                divider: Rgb::new(0xce, 0xd5, 0xde),
                plot: Rgb::new(0xe9, 0xed, 0xf0),
                grid: Rgb::new(0xdd, 0xe2, 0xe8),
                nav_marker: self.accent,
                marker: self.accent,
                primary_edge: self.accent_fill,
                primary_hover: Rgb::new(0x52, 0x2e, 0x81),
                primary_hover_edge: Rgb::new(0x52, 0x2e, 0x81),
                primary_pressed: Rgb::new(0x2c, 0x14, 0x4e),
            },
            Mode::DarkContrast | Mode::LightContrast => WorkspaceColours {
                header: self.panel,
                frame: self.border,
                divider: self.border,
                plot: self.canvas,
                grid: self.border,
                nav_marker: self.accent,
                marker: self.accent,
                primary_edge: self.border,
                primary_hover: Rgb::new(0x52, 0x2e, 0x81),
                primary_hover_edge: self.border,
                primary_pressed: Rgb::new(0x2c, 0x14, 0x4e),
            },
        }
    }
}
