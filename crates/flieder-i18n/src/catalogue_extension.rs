use crate::{Builtins, Catalogue, Error, ExtensionId, Language, sources};

/// Versioned Fluent sources in primary-to-fallback language order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogueExtension {
    version: u32,
    languages: Vec<Language>,
}

impl CatalogueExtension {
    /// Retains a bounded chain of languages without interpreting their FTL bytes.
    ///
    /// # Errors
    /// Rejects version zero, empty inputs, duplicate locales and limit violations.
    pub fn try_new(
        version: u32,
        languages: impl IntoIterator<Item = Language>,
    ) -> Result<Self, Error> {
        if version == 0 {
            return Err(Error::InvalidExtension("version must be positive"));
        }
        let mut chain = Vec::new();
        let mut bytes = 0;
        for language in languages {
            if chain.len() > sources::FALLBACKS {
                return Err(Error::Limit("fallback languages"));
            }
            if language.resources().is_empty() {
                return Err(Error::InvalidExtension("language has no sources"));
            }
            if chain.iter().any(|other| language.same_locale(other)) {
                return Err(Error::InvalidExtension("duplicate language"));
            }
            bytes += language.byte_count();
            if bytes > sources::EXTENSION_BYTES {
                return Err(Error::Limit("extension bytes"));
            }
            chain.push(language);
        }
        if chain.is_empty() {
            return Err(Error::InvalidExtension("missing primary language"));
        }
        Ok(Self {
            version,
            languages: chain,
        })
    }

    /// Returns the schema version declared for this extension.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Returns the original languages in lookup order.
    #[must_use]
    pub fn languages(&self) -> &[Language] {
        &self.languages
    }

    pub(crate) fn byte_count(&self) -> usize {
        self.languages.iter().map(Language::byte_count).sum()
    }

    pub(crate) fn build(
        &self,
        id: &ExtensionId,
        expected: u32,
        builtins: Builtins,
    ) -> Result<Catalogue, Error> {
        if self.version != expected {
            return Err(Error::ExtensionVersion {
                id: id.clone(),
                expected,
                found: self.version,
            });
        }
        let mut fallback = None;
        for language in self.languages.iter().rev() {
            let catalogue =
                language
                    .build(fallback, builtins)
                    .map_err(|cause| Error::ExtensionLanguage {
                        id: id.clone(),
                        tag: language.tag().to_owned(),
                        cause: Box::new(cause),
                    })?;
            fallback = Some(catalogue);
        }
        fallback.ok_or(Error::InvalidExtension("missing primary language"))
    }
}
