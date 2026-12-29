use std::path::Path;

use unic_langid::LanguageIdentifier;

use crate::{Builtins, Catalogue, Error, Loader, Options, SharedLabels, sources};

/// Ordered, named FTL inputs for one language of an extension.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Language {
    tag: Box<str>,
    locale: LanguageIdentifier,
    resources: Vec<TranslationSource>,
}

/// How a named FTL source contributes to a language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum SourceKind {
    /// Defines entries without overriding any existing definitions.
    Translation,
    /// Can replace whole entries of the same kind.
    Correction,
}

/// A diagnostic name and the exact bytes supplied by the host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TranslationSource {
    kind: SourceKind,
    name: Box<str>,
    bytes: Box<[u8]>,
}

impl TranslationSource {
    /// Returns the loading policy for this source.
    #[must_use]
    pub const fn kind(&self) -> SourceKind {
        self.kind
    }

    /// Returns the original diagnostic name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Includes any byte order mark, comments and original line endings.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl Language {
    /// Starts a language with its original tag spelling.
    ///
    /// # Errors
    /// Rejects oversized or invalid language tags.
    pub fn try_new(tag: &str) -> Result<Self, Error> {
        if tag.len() > sources::NAME_BYTES {
            return Err(Error::Limit("language tag"));
        }
        let locale = tag.parse().map_err(|_| Error::Locale(tag.to_owned()))?;
        Ok(Self {
            tag: tag.into(),
            locale,
            resources: Vec::new(),
        })
    }

    /// Returns the original language tag.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// Returns translation and correction sources in load order.
    #[must_use]
    pub fn resources(&self) -> &[TranslationSource] {
        &self.resources
    }

    /// Appends a named translation, deferring UTF-8 and FTL checks until activation.
    ///
    /// # Errors
    /// Rejects invalid or repeated names and resource limits.
    pub fn source(self, name: &str, bytes: impl AsRef<[u8]>) -> Result<Self, Error> {
        self.append(name, bytes.as_ref(), SourceKind::Translation)
    }

    /// Appends a correction for this language only.
    ///
    /// # Errors
    /// Rejects invalid or repeated names and resource limits.
    pub fn correction(self, name: &str, bytes: impl AsRef<[u8]>) -> Result<Self, Error> {
        self.append(name, bytes.as_ref(), SourceKind::Correction)
    }

    fn append(mut self, name: &str, bytes: &[u8], kind: SourceKind) -> Result<Self, Error> {
        if name.len() > sources::NAME_BYTES {
            return Err(Error::Limit("resource name"));
        }
        if name.trim().is_empty() || name.contains(char::is_control) {
            return Err(Error::InvalidExtension("invalid resource name"));
        }
        let path = Path::new(name);
        sources::check_resource(path, bytes.len(), self.resources.len())?;
        if self.byte_count() + bytes.len() > sources::EXTENSION_BYTES {
            return Err(Error::Limit("extension bytes").at(path, 1));
        }
        if self.resources.iter().any(|source| source.name() == name) {
            return Err(Error::InvalidExtension("duplicate resource name").at(path, 1));
        }
        self.resources.push(TranslationSource {
            kind,
            name: name.into(),
            bytes: bytes.into(),
        });
        Ok(self)
    }

    pub(crate) fn byte_count(&self) -> usize {
        self.resources.iter().map(|source| source.bytes.len()).sum()
    }

    pub(crate) fn same_locale(&self, other: &Self) -> bool {
        self.locale == other.locale
    }

    pub(crate) fn build(
        &self,
        fallback: Option<Catalogue>,
        builtins: Builtins,
    ) -> Result<Catalogue, Error> {
        let options = Options {
            fallback,
            ..Options::default()
        };
        let mut loader = Loader::for_locale(self.locale.clone(), options)
            .shared_labels(SharedLabels::Separate)
            .builtins(builtins);
        for resource in &self.resources {
            let path = Path::new(resource.name());
            let bytes = resource.bytes();
            let text = str::from_utf8(bytes).map_err(|err| Error::encoding(path, bytes, err))?;
            loader = match resource.kind {
                SourceKind::Translation => loader.source(path, text)?,
                SourceKind::Correction => loader.correction_source(path, text)?,
            };
        }
        loader.finish()
    }
}
