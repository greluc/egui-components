use std::error::Error;
use std::fmt;

use crate::ThemeFileError;

/// A structural key path or byte position and the reason a theme operation failed.
#[derive(Debug)]
pub struct ThemeDocumentError {
    location: String,
    cause: Box<dyn Error + Send + Sync>,
}

impl ThemeDocumentError {
    pub(super) fn at(
        location: impl Into<String>,
        cause: impl Into<Box<dyn Error + Send + Sync>>,
    ) -> Self {
        Self {
            location: location.into(),
            cause: cause.into(),
        }
    }

    /// Returns a TOML key path, a byte offset or the document root `$`.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }
}

impl From<ThemeFileError> for ThemeDocumentError {
    fn from(error: ThemeFileError) -> Self {
        let location = match error {
            ThemeFileError::Contrast { mode, .. } => mode.token_name(),
            ThemeFileError::Field(ref key) => key,
            ThemeFileError::Schema => "schema",
            ThemeFileError::Document(cause) => return cause,
            ThemeFileError::Syntax(ref cause) => {
                let location = cause
                    .span()
                    .map_or_else(|| "$".to_owned(), |range| format!("byte {}", range.start));
                return Self::at(location, error);
            }
            ThemeFileError::Io(_) | ThemeFileError::TooLarge | ThemeFileError::Encoding => "$",
        };
        Self::at(location.to_owned(), error)
    }
}

impl fmt::Display for ThemeDocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.location, self.cause)
    }
}

impl Error for ThemeDocumentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}
