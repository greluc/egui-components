use crate::{Mode, Palette, Rgb};

/// Resolved ink and surface roles for a printed table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TableColours {
    /// Column heading ink.
    pub heading: Rgb,
    /// Repeating column heading background.
    pub header: Rgb,
    /// Body text on either row surface.
    pub text: Rgb,
    /// Page and first row background.
    pub paper: Rgb,
    /// Alternate row background.
    pub stripe: Rgb,
    /// Decorative line between data rows.
    pub divider: Rgb,
}

impl TableColours {
    /// Returns the surface for a zero-based data row, excluding repeated headers.
    #[must_use]
    pub const fn row(self, index: usize) -> Rgb {
        if index.is_multiple_of(2) {
            self.paper
        } else {
            self.stripe
        }
    }
}

impl Mode {
    /// Resolves publication colours independently of personal interface accents.
    #[must_use]
    pub fn document_table(self) -> TableColours {
        let palette = Palette::brand(self);
        let (paper, stripe) = if self.is_dark() {
            (palette.canvas, palette.panel)
        } else {
            (palette.panel, palette.canvas)
        };
        TableColours {
            heading: Rgb::LIME,
            header: Rgb::AUBERGINE,
            text: palette.text,
            paper,
            stripe,
            divider: palette.workspace().divider,
        }
    }
}
