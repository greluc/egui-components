use std::fmt;

use crate::{FluentError, Message};

/// A rejected catalogue or message lookup.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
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

impl std::error::Error for Error {}
