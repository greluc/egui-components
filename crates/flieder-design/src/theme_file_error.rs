use std::{fmt, io};

use crate::{ContrastError, Mode, ThemeDocumentError};

/// Reason a theme candidate could not be activated.
#[derive(Debug)]
#[non_exhaustive]
pub enum ThemeFileError {
    /// Reading the requested path failed.
    Io(io::Error),
    /// The file exceeded its schema's byte budget.
    TooLarge,
    /// The file contained invalid UTF-8.
    Encoding,
    /// A TOML parse error including its source location.
    Syntax(toml::de::Error),
    /// A portable document failed structural or extension validation.
    Document(ThemeDocumentError),
    /// The version is missing or unsupported.
    Schema,
    /// A required, unknown or invalid key.
    Field(String),
    /// A pair falls below its required minimum.
    Contrast {
        /// Mode containing the failing pair.
        mode: Mode,
        /// Contrast result before rounding.
        error: ContrastError,
    },
}

impl From<io::Error> for ThemeFileError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for ThemeFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::TooLarge => f.write_str("Theme exceeds the size limit for its schema"),
            Self::Document(error) => error.fmt(f),
            Self::Encoding => f.write_str("Invalid UTF-8"),
            Self::Syntax(error) => error.fmt(f),
            Self::Schema => f.write_str("Expected theme schema 1 or 2"),
            Self::Field(key) => write!(f, "Invalid theme field {key}"),
            Self::Contrast { mode, error } => write!(f, "{} {error}", mode.token_name()),
        }
    }
}

impl std::error::Error for ThemeFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Document(error) => Some(error),
            Self::Syntax(error) => Some(error),
            Self::Contrast { error, .. } => Some(error),
            Self::TooLarge | Self::Encoding | Self::Schema | Self::Field(_) => None,
        }
    }
}
