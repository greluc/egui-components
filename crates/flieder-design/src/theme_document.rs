//! Portable theme documents and their application-owned extensions.

mod document;
mod error;
mod format;
mod registry;
mod role;

pub use document::ThemeDocument;
pub use error::ThemeDocumentError;
use error::ThemeDocumentError as Error;
pub use registry::{ThemeExtension, ThemeRegistry};
pub use role::ThemeRole;
pub use toml::{Table, Value};
