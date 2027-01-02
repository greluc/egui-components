use std::fs::File;
use std::path::Path;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use unic_langid::LanguageIdentifier;

use crate::sources::{self, Expansion, Sources};
use crate::{Catalogue, Error, FluentArgs, FluentError, FluentValue, Options};

/// Registration policy for Fluent's built-in functions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Builtins {
    /// Register the bundled NUMBER implementation.
    #[default]
    Standard,
    /// Register only functions supplied by the host.
    None,
}

/// Visibility of Flieder labels inside a product catalogue.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SharedLabels {
    /// Add missing labels, accepting explicit product translations.
    #[default]
    Integrated,
    /// Keep typed labels independent of product message IDs.
    Separate,
}

/// A candidate catalogue that becomes readable only after successful validation.
#[must_use]
pub struct Loader {
    bundle: FluentBundle<FluentResource>,
    locale: LanguageIdentifier,
    fallback: Option<Catalogue>,
    builtins: Builtins,
    shared: SharedLabels,
    sources: Sources,
    expansion: Expansion,
}

impl Loader {
    pub(crate) fn new(tag: &str, options: Options) -> Result<Self, Error> {
        let locale = tag
            .parse::<LanguageIdentifier>()
            .map_err(|_| Error::Locale(tag.to_owned()))?;
        Ok(Self::for_locale(locale, options))
    }

    pub(crate) fn for_locale(locale: LanguageIdentifier, options: Options) -> Self {
        let mut bundle = FluentBundle::new_concurrent(vec![locale.clone()]);
        bundle.set_use_isolating(options.isolate);
        bundle.set_formatter(options.formatter);
        Self {
            bundle,
            locale,
            fallback: options.fallback,
            builtins: Builtins::default(),
            shared: SharedLabels::default(),
            sources: Sources::default(),
            expansion: Expansion::default(),
        }
    }

    /// Chooses the functions Fluent may register automatically.
    pub const fn builtins(mut self, policy: Builtins) -> Self {
        self.builtins = policy;
        self
    }

    /// Chooses whether product patterns can refer to bundled labels.
    pub const fn shared_labels(mut self, policy: SharedLabels) -> Self {
        self.shared = policy;
        self
    }

    /// Registers one explicitly supported Fluent function.
    ///
    /// # Errors
    /// Rejects names already assigned to functions, terms or messages.
    pub fn function<F>(mut self, name: &str, function: F) -> Result<Self, Error>
    where
        F: for<'a> Fn(&[FluentValue<'a>], &FluentArgs<'_>) -> FluentValue<'a>
            + Send
            + Sync
            + 'static,
    {
        self.bundle
            .add_function(name, function)
            .map_err(|error| self.sources.resource_error(vec![error]))?;
        self.sources.function(name);
        Ok(self)
    }

    /// Adds an in-memory application resource under its diagnostic file name.
    ///
    /// # Errors
    /// Rejects oversized, malformed or duplicate entries.
    pub fn source(self, name: impl AsRef<Path>, text: &str) -> Result<Self, Error> {
        self.add_text(name.as_ref(), text, false)
    }

    /// Applies a named in-memory correction without opening a file.
    ///
    /// # Errors
    /// Rejects syntax errors, limits, duplicates, kind changes and function collisions.
    pub fn correction_source(self, name: impl AsRef<Path>, text: &str) -> Result<Self, Error> {
        self.add_text(name.as_ref(), text, true)
    }

    fn add_text(self, path: &Path, text: &str, correction: bool) -> Result<Self, Error> {
        self.sources.check(path, text.len())?;
        self.named(path, text.to_owned(), correction)
    }

    /// Reads one UTF-8 Fluent file into the candidate catalogue.
    ///
    /// # Errors
    /// Reports file, syntax, limit and duplicate errors with their source.
    pub fn file(self, path: impl AsRef<Path>) -> Result<Self, Error> {
        self.read(path.as_ref(), false)
    }

    /// Replaces entire messages or terms from an explicit UTF-8 correction file.
    ///
    /// # Errors
    /// Rejects invalid files, limit violations, duplicates, type changes and function collisions.
    pub fn correction(self, path: impl AsRef<Path>) -> Result<Self, Error> {
        self.read(path.as_ref(), true)
    }

    fn read(self, path: &Path, correction: bool) -> Result<Self, Error> {
        use std::io::Read;

        self.sources.check(path, 0)?;
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|file| {
                file.take(sources::FILE_BYTES as u64 + 1)
                    .read_to_end(&mut bytes)
            })
            .map_err(|error| Error::Io(error).at(path, 1))?;
        self.sources.check(path, bytes.len())?;
        let text = String::from_utf8(bytes)
            .map_err(|error| Error::encoding(path, error.as_bytes(), error.utf8_error()))?;
        self.named(path, text, correction)
    }

    fn named(mut self, path: &Path, mut text: String, correction: bool) -> Result<Self, Error> {
        if text.starts_with('\u{feff}') {
            text.remove(0);
        }
        let spans = self.sources.track(path, &text, correction)?;
        let resource = FluentResource::try_new(text).map_err(|(resource, errors)| {
            let line = errors.first().map_or(1, |error| {
                resource
                    .source()
                    .bytes()
                    .take(error.pos.start)
                    .filter(|&b| b == b'\n')
                    .count()
                    + 1
            });
            Error::Resource(errors.into_iter().map(FluentError::from).collect()).at(path, line)
        })?;
        self.expansion.record(&resource, spans)?;
        if correction {
            self.bundle.add_resource_overriding(resource);
        } else {
            self.bundle
                .add_resource(resource)
                .map_err(|errors| Error::Resource(errors).at(path, 1))?;
        }
        Ok(self)
    }

    pub(crate) fn add(&mut self, source: String) -> Result<(), Error> {
        Self::insert(&mut self.bundle, source, &self.sources)
    }

    pub(crate) fn insert(
        bundle: &mut FluentBundle<FluentResource>,
        source: String,
        sources: &Sources,
    ) -> Result<(), Error> {
        let resource = FluentResource::try_new(source).map_err(|(_, errors)| {
            Error::Resource(errors.into_iter().map(FluentError::from).collect())
        })?;
        bundle
            .add_resource(resource)
            .map_err(|errors| sources.resource_error(errors))
    }

    /// Validates shared labels and returns the immutable language pack.
    ///
    /// # Errors
    /// Rejects cycles, excessive expansions, conflicting functions, invalid labels
    /// and excessive or less restrictive fallbacks.
    pub fn finish(self) -> Result<Catalogue, Error> {
        if let Some(fallback) = &self.fallback {
            fallback.check_fallback(self.shared, self.builtins)?;
        }
        self.build()
    }

    pub(crate) fn build(mut self) -> Result<Catalogue, Error> {
        if self.builtins == Builtins::Standard {
            self.bundle
                .add_builtins()
                .map_err(|error| self.sources.resource_error(vec![error]))?;
        }
        Catalogue::assemble(
            self.bundle,
            &self.locale,
            self.fallback,
            self.shared,
            self.builtins,
            self.sources,
            self.expansion,
        )
    }
}
