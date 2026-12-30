/// A title or section level within a publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Heading {
    /// Document title on paper.
    Title,
    /// Title of a table of contents.
    Contents,
    /// Chapter.
    H1,
    /// Section.
    H2,
    /// Subsection.
    H3,
    /// Fourth level.
    H4,
    /// Fifth level.
    H5,
    /// Sixth level.
    H6,
}

/// Clear space around a heading block in print points.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Spacing {
    /// Gap above the heading.
    pub before: u8,
    /// Gap before the first lines kept with the heading.
    pub after: u8,
}

impl Heading {
    /// Returns the spacing within a page, independent of the screen density.
    #[must_use]
    pub const fn spacing(self) -> Spacing {
        let (before, after) = match self {
            Self::Title => (0, 14),
            Self::Contents | Self::H1 => (24, 14),
            Self::H2 => (20, 12),
            Self::H3 => (16, 10),
            Self::H4 | Self::H5 | Self::H6 => (14, 10),
        };
        Spacing { before, after }
    }
}

impl Spacing {
    /// Suppresses only the leading gap at the top of a fresh page.
    #[must_use]
    pub const fn at_page_start(self) -> Self {
        Self { before: 0, ..self }
    }
}
