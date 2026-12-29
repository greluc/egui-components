use crate::Rgb;
use crate::metrics::BORDER_MINIMUM;

/// A host-approved symbol colour and its optional local backing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SymbolInk {
    ink: Rgb,
    backing: Option<Rgb>,
}

impl SymbolInk {
    /// Chooses the first approved non-text colour with at least 3:1 contrast.
    /// Tries both on the actual surface before using the backing, returning None if neither works.
    #[must_use]
    pub fn resolve(surface: Rgb, inks: [Rgb; 2], backing: Rgb) -> Option<Self> {
        for ground in [None, Some(backing)] {
            let background = ground.unwrap_or(surface);
            if let Some(ink) = inks
                .into_iter()
                .find(|ink| ink.contrast(background) >= BORDER_MINIMUM)
            {
                return Some(Self {
                    ink,
                    backing: ground,
                });
            }
        }
        None
    }

    /// The selected original ink.
    #[must_use]
    pub const fn ink(self) -> Rgb {
        self.ink
    }

    /// An opaque patch behind only the symbol, when necessary.
    #[must_use]
    pub const fn backing(self) -> Option<Rgb> {
        self.backing
    }
}
