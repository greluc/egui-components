/// A finite physical position within the marker's available travel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    x: f32,
    y: f32,
}

impl Position {
    /// Clamps each coordinate to the unit interval, mapping non-finite inputs to zero.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self {
            x: unit(x),
            y: unit(y),
        }
    }

    /// Fraction from the left edge towards the right edge.
    #[must_use]
    pub const fn x(self) -> f32 {
        self.x
    }

    /// Fraction from the top edge towards the bottom edge.
    #[must_use]
    pub const fn y(self) -> f32 {
        self.y
    }
}

const fn unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
