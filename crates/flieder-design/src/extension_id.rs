use std::borrow::Borrow;
use std::fmt;

/// A qualified identity shared by theme and language extensions.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ExtensionId(Box<str>);

impl ExtensionId {
    /// Parses at least two dot-separated labels in at most 128 ASCII bytes.
    ///
    /// # Errors
    /// Each label needs lowercase letters or digits, with hyphens only inside.
    pub fn parse(name: &str) -> Result<Self, InvalidExtensionId> {
        const MAX_BYTES: usize = 128;

        if name.len() > MAX_BYTES || !name.contains('.') || !name.split('.').all(valid_label) {
            return Err(InvalidExtensionId);
        }
        Ok(Self(name.into()))
    }

    /// Returns the exact namespace used for storage and lookup.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

impl Borrow<str> for ExtensionId {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for ExtensionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An extension name does not follow the qualified ASCII naming rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidExtensionId;

impl fmt::Display for InvalidExtensionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Expected a qualified lowercase extension name of at most 128 bytes")
    }
}

impl std::error::Error for InvalidExtensionId {}
