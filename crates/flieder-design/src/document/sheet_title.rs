/// A single semibold title above a fixed drawing field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SheetTitle {
    /// Type size in print points.
    pub size_pt: u8,
    /// Full height of the title line in print points.
    pub line_height_pt: u8,
    /// Minimum gap below the line in millimetres.
    pub gap_mm: u8,
    /// Fixed height above the drawing field in millimetres, including the gap.
    pub reserved_mm: u8,
}

impl SheetTitle {
    /// Returns the occupied height including the gap, before rounding to device units.
    #[must_use]
    pub fn height_mm(self) -> f64 {
        f64::from(self.line_height_pt) * 25.4 / 72.0 + f64::from(self.gap_mm)
    }
}

/// Title over a calibrated drawing or full-size template, independent of orientation.
/// Keep the drawing at its reserved position and use a shorter title if the line wraps.
pub const SHEET_TITLE: SheetTitle = SheetTitle {
    size_pt: 20,
    line_height_pt: 30,
    gap_mm: 3,
    reserved_mm: 14,
};
