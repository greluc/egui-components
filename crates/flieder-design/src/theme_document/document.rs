use super::registry::Decoded;
use super::{Error, Table, ThemeExtension, ThemeRegistry, ThemeRole, Value, format};
use crate::{Mode, Rgb, ThemeFile};

/// A complete, validated document, including the data of unknown applications.
pub struct ThemeDocument {
    pub(super) root: Table,
    pub(super) theme: ThemeFile,
    pub(super) registry: ThemeRegistry,
    pub(super) decoded: Decoded,
}

impl ThemeDocument {
    /// Current portable theme schema.
    pub const SCHEMA: i64 = 2;
    /// Maximum UTF-8 bytes for a portable theme, including all extensions.
    pub const MAX_BYTES: usize = 512 * 1024;

    pub(crate) fn common(root: &Table) -> Result<ThemeFile, Error> {
        ThemeRegistry::default()
            .validate(root)
            .map(|(theme, _)| theme)
    }

    /// Reads a portable document without registering application-specific validators.
    ///
    /// # Errors
    /// Rejects invalid files and extensions requiring an unavailable validator.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        ThemeRegistry::default().parse(bytes)
    }

    /// Returns the common, resolved profile for all views.
    #[must_use]
    pub const fn theme(&self) -> &ThemeFile {
        &self.theme
    }

    /// Returns the validated application projection of an installed extension.
    #[must_use]
    pub fn extension<T: ThemeExtension>(&self) -> Option<&T> {
        self.decoded.get(T::NAMESPACE)?.downcast_ref()
    }

    /// Inspects an extension's original data without taking ownership of its namespace.
    #[must_use]
    pub fn data(&self, namespace: &str) -> Option<&Table> {
        self.root
            .get("extensions")?
            .get(namespace)?
            .get("data")?
            .as_table()
    }

    /// Returns the declared version of an installed extension.
    #[must_use]
    pub fn version(&self, namespace: &str) -> Option<u32> {
        let version = self
            .root
            .get("extensions")?
            .get(namespace)?
            .get("version")?;
        u32::try_from(version.as_integer()?).ok()
    }

    /// Changes the display name while keeping the profile ID.
    ///
    /// # Errors
    /// Rejects an invalid name or a change that invalidates the document.
    pub fn set_name(&mut self, name: &str) -> Result<(), Error> {
        self.edit(|root| {
            root.insert("name".into(), name.into());
        })
    }

    /// Recomputes inherited colours from a new seed without replacing mode overrides.
    ///
    /// # Errors
    /// Rejects a contrast failure or an invalid application projection.
    pub fn set_accent(&mut self, accent: Rgb) -> Result<(), Error> {
        self.edit(|root| {
            root.insert("accent".into(), colour(accent));
        })
    }

    /// Sets one mode override or restores inheritance with `None`.
    ///
    /// # Errors
    /// Rejects an invalid candidate and leaves the previous profile intact.
    pub fn set_colour(
        &mut self,
        mode: Mode,
        role: ThemeRole,
        value: Option<Rgb>,
    ) -> Result<(), Error> {
        self.edit(|root| {
            let name = mode.token_name();
            if let Some(rgb) = value {
                let mut table = root.remove(name).and_then(into_table).unwrap_or_default();
                table.insert(role.key().into(), colour(rgb));
                root.insert(name.into(), Value::Table(table));
            } else if let Some(table) = root.get_mut(name).and_then(Value::as_table_mut) {
                table.remove(role.key());
            }
        })
    }

    /// Replaces a registered payload, preserving its required flag and all other namespaces.
    /// New payloads are optional.
    ///
    /// # Errors
    /// Rejects unregistered types, invalid data and changes that would exceed format limits.
    pub fn set_extension<T: ThemeExtension>(&mut self, data: Table) -> Result<(), Error> {
        self.registry.check_owner::<T>()?;
        self.edit(|root| {
            let mut extensions = root
                .remove("extensions")
                .and_then(into_table)
                .unwrap_or_default();
            let mut entry = extensions
                .remove(T::NAMESPACE)
                .and_then(into_table)
                .unwrap_or_default();
            entry.insert("version".into(), i64::from(T::VERSION).into());
            entry.insert("data".into(), Value::Table(data));
            extensions.insert(T::NAMESPACE.into(), Value::Table(entry));
            root.insert("extensions".into(), Value::Table(extensions));
        })
    }

    /// Serialises the whole profile as schema 2 TOML without performing I/O.
    ///
    /// # Errors
    /// Declines a lossy or oversized representation.
    pub fn to_toml(&self) -> Result<String, Error> {
        format::encode(&self.root)
    }

    fn edit(&mut self, change: impl FnOnce(&mut Table)) -> Result<(), Error> {
        let mut candidate = self.root.clone();
        change(&mut candidate);
        let (theme, decoded) = self.registry.validate(&candidate)?;
        format::encode(&candidate)?;
        self.root = candidate;
        self.theme = theme;
        self.decoded = decoded;
        Ok(())
    }
}

fn into_table(value: Value) -> Option<Table> {
    if let Value::Table(data) = value {
        Some(data)
    } else {
        None
    }
}

fn colour(Rgb { red, green, blue }: Rgb) -> Value {
    Value::String(format!("#{red:02X}{green:02X}{blue:02X}"))
}
