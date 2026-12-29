use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::{FluentError, Message};

/// A rejected catalogue or message lookup.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The file could not be opened or read.
    Io(io::Error),
    /// The source contains invalid UTF-8.
    Encoding,
    /// The pack exceeded a resource limit.
    Limit(&'static str),
    /// A fallback exposes automatic functions disabled in this language.
    BuiltinFallback,
    /// A fallback injects shared labels into a separate product namespace.
    IntegratedFallback,
    /// A named entry was defined twice.
    Duplicate(String),
    /// A requested product value contained no visible text.
    Empty(String),
    /// An error at a named resource in the candidate pack.
    Source {
        /// Resource path supplied by the caller.
        path: PathBuf,
        /// One-based line number.
        line: usize,
        /// Underlying diagnostic.
        cause: Box<Self>,
    },
    /// An invalid language identifier.
    Locale(String),
    /// Malformed Fluent syntax or duplicate resource entries.
    Resource(Vec<FluentError>),
    /// A shared control would have no accessible name.
    Blank(Message),
    /// No matching value or attribute exists in any configured locale.
    Missing {
        /// Fluent message ID.
        id: String,
        /// Requested attribute, if applicable.
        attribute: Option<String>,
    },
    /// A matching pattern failed to resolve.
    Format {
        /// Fluent message ID.
        id: String,
        /// All errors raised by the selected pattern.
        errors: Vec<FluentError>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Encoding => f.write_str("Invalid UTF-8"),
            Self::Limit(kind) => write!(f, "Fluent limit exceeded for {kind}"),
            Self::BuiltinFallback => f.write_str("Fallback enables built-in Fluent functions"),
            Self::IntegratedFallback => f.write_str("Fallback integrates shared labels"),
            Self::Duplicate(id) => write!(f, "Duplicate entry {id}"),
            Self::Empty(id) => write!(f, "Empty value for {id}"),
            Self::Source { path, line, cause } => write!(f, "{}:{line}: {cause}", path.display()),
            Self::Locale(tag) => write!(f, "Invalid language identifier {tag}"),
            Self::Resource(errors) => write!(f, "Invalid Fluent resource {errors:?}"),
            Self::Blank(key) => write!(f, "Blank label for {}", key.id()),
            Self::Missing {
                id,
                attribute: Some(attr),
            } => write!(f, "Missing attribute {id}.{attr}"),
            Self::Missing {
                id,
                attribute: None,
            } => write!(f, "Missing value for {id}"),
            Self::Format { id, errors } => write!(f, "Invalid message {id} {errors:?}"),
        }
    }
}

impl Error {
    pub(crate) fn at(self, path: &Path, line: usize) -> Self {
        Self::Source {
            path: path.to_owned(),
            line,
            cause: Box::new(self),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Source { cause, .. } => Some(cause.as_ref()),
            Self::Encoding
            | Self::Limit(_)
            | Self::BuiltinFallback
            | Self::IntegratedFallback
            | Self::Duplicate(_)
            | Self::Empty(_)
            | Self::Locale(_)
            | Self::Resource(_)
            | Self::Blank(_)
            | Self::Missing { .. }
            | Self::Format { .. } => None,
        }
    }
}
