use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use unic_langid::LanguageIdentifier;

use crate::sources::{self, Expansion, Sources};
use crate::{Builtins, Error, FluentArgs, Loader, Message, Options, SharedLabels};

type Bundle = FluentBundle<FluentResource>;

/// A thread-safe snapshot with preformatted control labels.
pub struct Catalogue {
    bundle: Bundle,
    labels: HashMap<Message, String>,
    fallback: Option<Box<Self>>,
    sources: Sources,
    shared: SharedLabels,
    builtins: Builtins,
}

impl Catalogue {
    /// Loads trusted application text and fills absent shared labels from the bundled defaults.
    ///
    /// Anonymous inputs bypass file and expansion limits. Use [`Self::loader`] for imports.
    ///
    /// # Errors
    /// Rejects invalid language IDs, conflicting resources and invalid shared labels.
    pub fn try_new<'source>(
        tag: &str,
        sources: impl IntoIterator<Item = &'source str>,
    ) -> Result<Self, Error> {
        Self::try_new_with_options(tag, sources, Options::default())
    }

    /// Loads trusted application text with a fallback and formatter policy.
    ///
    /// Anonymous inputs bypass file and expansion limits. Use [`Self::loader`] for imports.
    ///
    /// # Errors
    /// Rejects invalid language IDs, conflicting resources and invalid shared labels.
    pub fn try_new_with_options<'source>(
        tag: &str,
        sources: impl IntoIterator<Item = &'source str>,
        options: Options,
    ) -> Result<Self, Error> {
        let mut loader = Self::loader(tag, options)?;
        for source in sources {
            loader.add(source.to_owned())?;
        }
        loader.build()
    }

    /// Starts a candidate language pack with configurable functions and shared labels.
    ///
    /// # Errors
    /// Rejects an invalid language identifier.
    pub fn loader(tag: &str, options: Options) -> Result<Loader, Error> {
        Loader::new(tag, options)
    }

    fn chain(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |item| item.fallback.as_deref())
    }

    pub(crate) const fn builtins(&self) -> Builtins {
        self.builtins
    }

    pub(crate) fn check_fallback(
        &self,
        shared: SharedLabels,
        builtins: Builtins,
    ) -> Result<(), Error> {
        if self.chain().nth(sources::FALLBACKS).is_some() {
            return Err(Error::Limit("fallback languages"));
        }
        if shared == SharedLabels::Separate && self.shared == SharedLabels::Integrated {
            return Err(Error::IntegratedFallback);
        }
        if builtins == Builtins::None && self.builtins == Builtins::Standard {
            return Err(Error::BuiltinFallback);
        }
        Ok(())
    }

    pub(crate) fn assemble(
        mut bundle: Bundle,
        locale: &LanguageIdentifier,
        fallback: Option<Self>,
        shared: SharedLabels,
        builtins: Builtins,
        sources: Sources,
        mut expansion: Expansion,
    ) -> Result<Self, Error> {
        let tag = locale.to_string();
        let inherited = fallback.as_ref().filter(|base| {
            let same_language = base
                .bundle
                .locales
                .first()
                .is_some_and(|id| id.language == locale.language);
            same_language || !matches!(locale.language.as_str(), "de" | "en")
        });
        let mut labels = HashMap::with_capacity(Message::ALL.len());
        let mut missing = String::new();
        for &key in Message::ALL {
            if shared == SharedLabels::Separate {
                let text =
                    inherited.map_or_else(|| key.resolve(&tag, None), |base| base.label(key));
                labels.insert(key, text.to_owned());
            } else if !bundle.has_message(key.id()) {
                let start = missing.len();
                if let Some(base) = inherited {
                    missing.push_str(&crate::literal(key, base.label(key)));
                } else {
                    missing.push_str(key.fluent_entry(&tag));
                }
                if !sources.is_empty() {
                    expansion.label(key.id(), missing.len() - start);
                }
            }
        }
        expansion.check(&sources)?;
        if !missing.is_empty() {
            Loader::insert(&mut bundle, missing, &sources)?;
        }
        let mut catalogue = Self {
            bundle,
            labels,
            fallback: None,
            sources,
            shared,
            builtins,
        };
        if shared == SharedLabels::Integrated {
            for &key in Message::ALL {
                let text = catalogue.format(key.id(), None).map_err(|error| {
                    if let Some((path, line)) = catalogue.sources.location(key.id()) {
                        error.at(path, line)
                    } else {
                        error
                    }
                })?;
                if text.trim().is_empty() {
                    return Err(Error::Blank(key));
                }
                catalogue.labels.insert(key, text.into_owned());
            }
        }
        catalogue.fallback = fallback.map(Box::new);
        Ok(catalogue)
    }

    /// Returns the file and one-based entry line for a message value or term.
    #[must_use]
    pub fn location(&self, id: &str) -> Option<(&Path, usize)> {
        if id.starts_with('-') {
            return self.chain().find_map(|pack| pack.sources.location(id));
        }
        let owner = self.chain().find(|pack| {
            pack.bundle
                .get_message(id)
                .is_some_and(|message| message.value().is_some())
        })?;
        owner.sources.location(id)
    }

    /// Returns the file and one-based entry line of the message supplying this attribute.
    #[must_use]
    pub fn attribute_location(&self, id: &str, name: &str) -> Option<(&Path, usize)> {
        let owner = self.chain().find(|pack| {
            pack.bundle
                .get_message(id)
                .is_some_and(|message| message.get_attribute(name).is_some())
        })?;
        owner.sources.location(id)
    }

    /// Returns a cached shared label without parsing or allocating during a frame.
    #[must_use]
    pub fn label(&self, key: Message) -> &str {
        self.labels
            .get(&key)
            .map_or_else(|| key.resolve("en-GB", None), String::as_str)
    }

    /// Formats a message using the locale that owns its pattern.
    ///
    /// # Errors
    /// Reports absent values and formatting errors without returning partial text.
    pub fn format(&self, id: &str, args: Option<&FluentArgs<'_>>) -> Result<Cow<'_, str>, Error> {
        self.render(id, None, args)
    }

    /// Formats an attribute such as a tooltip or an accessible name.
    ///
    /// # Errors
    /// Reports absent attributes and formatting errors without returning partial text.
    pub fn attribute(
        &self,
        id: &str,
        name: &str,
        args: Option<&FluentArgs<'_>>,
    ) -> Result<Cow<'_, str>, Error> {
        self.render(id, Some(name), args)
    }

    fn render(
        &self,
        id: &str,
        attribute: Option<&str>,
        args: Option<&FluentArgs<'_>>,
    ) -> Result<Cow<'_, str>, Error> {
        let selected = self.chain().find_map(|pack| {
            let message = pack.bundle.get_message(id)?;
            let pattern = attribute.map_or_else(
                || message.value(),
                |name| message.get_attribute(name).map(|a| a.value()),
            )?;
            Some((pack, pattern))
        });
        let Some((owner, pattern)) = selected else {
            return Err(Error::Missing {
                id: id.to_owned(),
                attribute: attribute.map(str::to_owned),
            });
        };
        let mut errors = Vec::new();
        let value = owner.bundle.format_pattern(pattern, args, &mut errors);
        if !owner.sources.is_empty() && value.len() > sources::TEXT_BYTES {
            return Err(Error::Limit("rendered text"));
        }
        if !owner.sources.is_empty() && errors.is_empty() && value.trim().is_empty() {
            return Err(Error::Empty(id.to_owned()));
        }
        if errors.is_empty() {
            Ok(value)
        } else {
            Err(Error::Format {
                id: id.to_owned(),
                errors,
            })
        }
    }
}
