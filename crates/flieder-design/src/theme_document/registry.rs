use std::any::{Any, TypeId};
use std::collections::BTreeMap;

use super::{Error, Table, ThemeDocument, Value, format};
use crate::{ExtensionId, ThemeFile};

type Projection = Box<dyn Any + Send + Sync>;
pub(super) type Decoded = BTreeMap<ExtensionId, Projection>;

/// A host's typed view of one version of an extension.
pub trait ThemeExtension: Sized + Send + Sync + 'static {
    /// Qualified application namespace.
    const NAMESPACE: &'static str;
    /// Positive version of the payload understood by this validator.
    const VERSION: u32;
    /// Specific reason a host rejected its data.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Checks the complete candidate and projects only this namespace's data.
    ///
    /// # Errors
    /// Report invalid host keys, unsupported fields and product policy violations.
    fn validate(theme: &ThemeFile, data: &Table) -> Result<Self, Self::Error>;
}

#[derive(Clone)]
struct Validator {
    owner: TypeId,
    version: u32,
    decode: fn(&ThemeFile, &Table) -> Result<Projection, Error>,
}

/// The application validators available when opening and editing a theme.
#[derive(Clone, Default)]
pub struct ThemeRegistry {
    validators: BTreeMap<ExtensionId, Validator>,
}

impl ThemeRegistry {
    /// Registers one type as the exclusive owner of a namespace.
    ///
    /// # Errors
    /// Rejects invalid names, zero versions and duplicate registrations.
    pub fn register<T: ThemeExtension>(&mut self) -> Result<(), Error> {
        use std::collections::btree_map::Entry;

        let name = ExtensionId::parse(T::NAMESPACE).map_err(|e| Error::at(T::NAMESPACE, e))?;
        if T::VERSION == 0 {
            return Err(Error::at(
                T::NAMESPACE,
                "expected a positive extension version",
            ));
        }
        let Entry::Vacant(slot) = self.validators.entry(name) else {
            return Err(Error::at(T::NAMESPACE, "duplicate theme validator"));
        };
        slot.insert(Validator {
            owner: TypeId::of::<T>(),
            version: T::VERSION,
            decode: |theme, data| {
                let value = T::validate(theme, data)
                    .map_err(|e| Error::at(format!("extensions.\"{}\".data", T::NAMESPACE), e))?;
                Ok(Box::new(value))
            },
        });
        Ok(())
    }

    /// Reads schema 1 or 2 into an independently editable schema 2 document.
    ///
    /// # Errors
    /// Rejects unsupported requirements, malformed data and failing host validators.
    pub fn parse(&self, bytes: &[u8]) -> Result<ThemeDocument, Error> {
        let root = format::read(bytes)?;
        let (theme, decoded) = self.validate(&root)?;
        Ok(ThemeDocument {
            root,
            theme,
            decoded,
            registry: self.clone(),
        })
    }

    pub(super) fn check_owner<T: ThemeExtension>(&self) -> Result<(), Error> {
        if self
            .validators
            .get(T::NAMESPACE)
            .is_some_and(|v| v.owner == TypeId::of::<T>())
        {
            Ok(())
        } else {
            Err(Error::at(T::NAMESPACE, "unregistered extension type"))
        }
    }

    pub(super) fn validate(&self, root: &Table) -> Result<(ThemeFile, Decoded), Error> {
        format::check_limits(root)?;
        let mut common = Table::new();
        for (key, value) in root {
            if key != "extensions" && key != "schema" {
                common.insert(key.clone(), value.clone());
            }
        }
        let theme = ThemeFile::resolve(common)?;
        let mut decoded = Decoded::new();
        if let Some(value) = root.get("extensions") {
            let entries = value
                .as_table()
                .ok_or_else(|| Error::at("extensions", "expected a table"))?;
            for (name, entry) in entries {
                self.check_entry(&theme, name, entry, &mut decoded)?;
            }
        }
        Ok((theme, decoded))
    }

    fn check_entry(
        &self,
        theme: &ThemeFile,
        name: &str,
        value: &Value,
        decoded: &mut Decoded,
    ) -> Result<(), Error> {
        let path = format!("extensions.\"{name}\"");
        let id = ExtensionId::parse(name).map_err(|e| Error::at(&path, e))?;
        let entry = value
            .as_table()
            .ok_or_else(|| Error::at(&path, "expected an extension table"))?;
        if let Some(key) = entry
            .keys()
            .find(|k| !matches!(k.as_str(), "version" | "required" | "data"))
        {
            return Err(Error::at(format!("{path}.{key}"), "unknown envelope key"));
        }
        let version = entry
            .get("version")
            .and_then(Value::as_integer)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n != 0)
            .ok_or_else(|| {
                Error::at(
                    format!("{path}.version"),
                    "expected a positive 32-bit integer",
                )
            })?;
        let required = match entry.get("required") {
            None => false,
            Some(Value::Boolean(flag)) => *flag,
            Some(_) => return Err(Error::at(format!("{path}.required"), "expected a boolean")),
        };
        let data = entry
            .get("data")
            .and_then(Value::as_table)
            .ok_or_else(|| Error::at(format!("{path}.data"), "expected a payload table"))?;
        match self.validators.get(&id) {
            Some(handler) if handler.version == version => {
                decoded.insert(id, (handler.decode)(theme, data)?);
                Ok(())
            }
            Some(_) => Err(Error::at(
                format!("{path}.version"),
                format!("unsupported version {version}"),
            )),
            None if required => Err(Error::at(path, "missing required extension validator")),
            None => Ok(()),
        }
    }
}
