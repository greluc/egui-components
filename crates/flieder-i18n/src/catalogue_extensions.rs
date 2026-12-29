use std::collections::BTreeMap;

use crate::{Builtins, Catalogue, CatalogueExtension, Error, ExtensionId, sources};

/// Independent Fluent namespaces with preserved sources and optional live catalogues.
///
/// ```
/// use flieder_i18n::{Builtins, CatalogueExtension, CatalogueExtensions, ExtensionId, Language};
///
/// let id = ExtensionId::parse("org.example.preview")?;
/// let de = Language::try_new("de")?
///     .source("de.ftl", "title = Entwurf")?
///     .correction("local.ftl", "title = Vorschau")?;
/// let en = Language::try_new("en")?.source("en.ftl", "title = Draft\n    .hint = Read")?;
/// let mut extensions = CatalogueExtensions::default();
/// extensions.insert(id.clone(), CatalogueExtension::try_new(1, [de, en])?)?;
/// let preview = extensions.activate(&id, 1, Builtins::None)?;
/// assert_eq!(preview.format("title", None)?, "Vorschau");
/// assert_eq!(preview.attribute("title", "hint", None)?, "Read");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Default)]
pub struct CatalogueExtensions {
    entries: BTreeMap<ExtensionId, Entry>,
}

struct Entry {
    source: CatalogueExtension,
    active: Option<Catalogue>,
}

impl CatalogueExtensions {
    /// Retains an extension without parsing or enabling it.
    ///
    /// # Errors
    /// Rejects duplicate IDs, excessive counts and oversized combined sources.
    pub fn insert(&mut self, id: ExtensionId, source: CatalogueExtension) -> Result<(), Error> {
        if self.entries.contains_key(&id) {
            return Err(Error::DuplicateExtension(id));
        }
        if self.entries.len() >= sources::EXTENSIONS {
            return Err(Error::Limit("extensions"));
        }
        self.check_size(&id, &source)?;
        self.entries.insert(
            id,
            Entry {
                source,
                active: None,
            },
        );
        Ok(())
    }

    /// Returns every source in ID order, including inactive and unrecognised versions.
    pub fn sources(&self) -> impl ExactSizeIterator<Item = (&ExtensionId, &CatalogueExtension)> {
        self.entries.iter().map(|(id, entry)| (id, &entry.source))
    }

    /// Borrows an active catalogue without consulting another namespace.
    #[must_use]
    pub fn get(&self, id: &ExtensionId) -> Option<&Catalogue> {
        self.entries.get(id)?.active.as_ref()
    }

    /// Activates an exact host-supported version with one function policy for all languages.
    ///
    /// # Errors
    /// Missing IDs, version mismatches or failed language loads leave the live catalogue intact.
    pub fn activate(
        &mut self,
        id: &ExtensionId,
        supported: u32,
        builtins: Builtins,
    ) -> Result<&Catalogue, Error> {
        let entry = self.entry(id)?;
        let catalogue = entry.source.build(id, supported, builtins)?;
        Ok(entry.active.insert(catalogue))
    }

    /// Validates a complete edit under the active version and function policy before replacing it.
    ///
    /// # Errors
    /// Missing or inactive IDs, version changes, resource errors and failed host checks preserve
    /// both the previous catalogue and its original sources.
    pub fn replace(
        &mut self,
        id: &ExtensionId,
        source: CatalogueExtension,
        validate: impl FnOnce(&Catalogue) -> Result<(), Error>,
    ) -> Result<&Catalogue, Error> {
        self.check_size(id, &source)?;
        let entry = self.entry(id)?;
        let active = entry
            .active
            .as_ref()
            .ok_or_else(|| Error::InactiveExtension(id.clone()))?;
        let catalogue = source.build(id, entry.source.version(), active.builtins())?;
        validate(&catalogue)?;
        entry.source = source;
        Ok(entry.active.insert(catalogue))
    }

    fn entry(&mut self, id: &ExtensionId) -> Result<&mut Entry, Error> {
        self.entries
            .get_mut(id)
            .ok_or_else(|| Error::MissingExtension(id.clone()))
    }

    fn check_size(&self, id: &ExtensionId, source: &CatalogueExtension) -> Result<(), Error> {
        let mut bytes = source.byte_count();
        for (other, stored) in self.sources() {
            if other != id {
                bytes += stored.byte_count();
            }
        }
        if bytes > sources::EXTENSION_BYTES {
            return Err(Error::Limit("extension bytes"));
        }
        Ok(())
    }
}
