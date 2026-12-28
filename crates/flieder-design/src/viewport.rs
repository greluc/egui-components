/// Available width in logical units after zoom and persistent insets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Viewport {
    /// One task at a time.
    Compact,
    /// One pane with room for wider controls.
    Medium,
    /// List and detail can share space.
    Expanded,
    /// A supporting region may fit.
    Large,
    /// Extra space for inspectors and working canvases.
    Wide,
}

impl Viewport {
    /// Lower bounds for medium, expanded, large and wide layouts.
    pub const THRESHOLDS: [u16; 4] = [600, 840, 1200, 1600];

    /// Chooses a width class without inferring the input device.
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        let [medium, expanded, large, wide] = Self::THRESHOLDS.map(f32::from);
        if !width.is_finite() || width < medium {
            Self::Compact
        } else if width < expanded {
            Self::Medium
        } else if width < large {
            Self::Expanded
        } else if width < wide {
            Self::Large
        } else {
            Self::Wide
        }
    }

    /// Fits up to three related panes, retaining one wrapping pane for narrow content.
    /// Include localised text, focus clearance and padding in the minimum pane width.
    #[must_use]
    pub fn columns(width: f32, minimum: f32, gap: f32, panes: usize) -> usize {
        if panes == 0 {
            return 0;
        }
        let class = Self::from_width(width);
        if !minimum.is_finite() || minimum <= 0.0 || !gap.is_finite() || gap < 0.0 {
            return 1;
        }
        match class {
            Self::Compact | Self::Medium => 1,
            Self::Large | Self::Wide if panes >= 3 && width >= minimum.mul_add(3.0, 2.0 * gap) => 3,
            Self::Expanded | Self::Large | Self::Wide => {
                if panes >= 2 && width >= minimum.mul_add(2.0, gap) {
                    2
                } else {
                    1
                }
            }
        }
    }
}
