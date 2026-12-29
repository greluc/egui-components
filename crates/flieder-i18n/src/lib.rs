//! Shared, immutable Fluent catalogues for application messages and appearance labels.
//!
//! ```
//! use flieder_i18n::{Catalogue, FluentArgs, Message};
//!
//! let labels = Catalogue::try_new("de-DE", ["welcome = Willkommen, { $name }!"])?;
//! let mut args = FluentArgs::new();
//! args.set("name", "Ada");
//! assert!(labels.format("welcome", Some(&args))?.contains("Ada"));
//! assert_eq!(labels.label(Message::Apply), "Übernehmen");
//! # Ok::<(), flieder_i18n::Error>(())
//! ```

mod catalogue;
mod catalogue_extension;
mod catalogue_extensions;
mod error;
mod language;
mod literal;
mod loader;
mod options;
pub mod sources;

pub use catalogue::Catalogue;
pub use catalogue_extension::CatalogueExtension;
pub use catalogue_extensions::CatalogueExtensions;
pub use error::Error;
pub use flieder_design::{ExtensionId, InvalidExtensionId, Message};
pub use fluent_bundle::{FluentArgs, FluentError, FluentValue};
pub use intl_memoizer::concurrent::IntlLangMemoizer;
pub use language::{Language, SourceKind, TranslationSource};
pub use literal::literal;
pub use loader::{Builtins, Loader, SharedLabels};
pub use options::{Formatter, Options};
