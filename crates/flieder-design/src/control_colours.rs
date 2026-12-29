use crate::Rgb;

/// The two strokes of a keyboard focus outline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Focus {
    /// Outer stroke next to the surrounding surface.
    pub ring: Rgb,
    /// Inner stroke next to the control.
    pub inner: Rgb,
}

impl Focus {
    /// Pairs the outer and inner tones.
    #[must_use]
    pub const fn new(ring: Rgb, inner: Rgb) -> Self {
        Self { ring, inner }
    }
}

/// A selected item's colours, independent of marked text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Selection {
    /// Selected background.
    pub fill: Rgb,
    /// Text and symbols on the selected background.
    pub ink: Rgb,
    /// Leading mark on the surrounding surface, outside the fill.
    pub indicator: Rgb,
}

impl Selection {
    /// Groups the selected pair and its external marker.
    #[must_use]
    pub const fn new(fill: Rgb, ink: Rgb, indicator: Rgb) -> Self {
        Self {
            fill,
            ink,
            indicator,
        }
    }
}

/// Button and row backgrounds independent of editable fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct ControlSurfaces {
    /// Resting button surface.
    pub raised: Rgb,
    /// Background under the pointer.
    pub hovered: Rgb,
    /// Background while pressed or open.
    pub pressed: Rgb,
}

impl ControlSurfaces {
    /// Groups the three interactive backgrounds of a pack.
    #[must_use]
    pub const fn new(raised: Rgb, hovered: Rgb, pressed: Rgb) -> Self {
        Self {
            raised,
            hovered,
            pressed,
        }
    }
}

/// Pack roles for controls that distinguish outlines, links and selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct ControlColours {
    /// Link text on a normal surface.
    pub link: Rgb,
    /// Primary action outline.
    pub edge: Rgb,
    /// Keyboard focus strokes.
    pub focus: Focus,
    /// Selected item colours.
    pub selection: Selection,
    /// Independent interaction backgrounds, falling back to the common palette.
    pub surfaces: Option<ControlSurfaces>,
}

impl ControlColours {
    /// Combines the independent roles of one resolved pack.
    #[must_use]
    pub const fn new(link: Rgb, edge: Rgb, focus: Focus, selection: Selection) -> Self {
        Self {
            link,
            edge,
            focus,
            selection,
            surfaces: None,
        }
    }

    /// Uses distinct colours for resting, hovered and pressed controls.
    #[must_use]
    pub const fn with_surfaces(mut self, surfaces: ControlSurfaces) -> Self {
        self.surfaces = Some(surfaces);
        self
    }
}
