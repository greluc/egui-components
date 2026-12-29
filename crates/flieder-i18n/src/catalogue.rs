use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use unic_langid::LanguageIdentifier;

use crate::sources::{self, Sources};
use crate::{Error, FluentArgs, Loader, Message, Options, SharedLabels};

type Bundle = FluentBundle<FluentResource>;

/// A thread-safe snapshot with preformatted control labels.
pub struct Catalogue {
    bundle: Bundle,
    labels: HashMap<Message, String>,
    fallback: Option<Box<Self>>,
    sources: Sources,
    shared: SharedLabels,
    injected: HashSet<&'static str>,
}

impl Catalogue {
    /// Loads one locale and fills absent shared labels from the bundled defaults.
    ///
    /// # Errors
    /// Rejects invalid language IDs, conflicting resources and invalid shared labels.
    pub fn try_new<'source>(
        tag: &str,
        sources: impl IntoIterator<Item = &'source str>,
    ) -> Result<Self, Error> {
        Self::try_new_with_options(tag, sources, Options::default())
    }

    /// Loads application resources and validates the complete set of shared labels.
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
        loader.finish()
    }

    /// Starts a candidate language pack with configurable functions and shared labels.
    ///
    /// # Errors
    /// Rejects an invalid language identifier.
    pub fn loader(tag: &str, options: Options) -> Result<Loader, Error> {
        Loader::new(tag, options)
    }

    pub(crate) fn assemble(
        mut bundle: Bundle,
        locale: &LanguageIdentifier,
        fallback: Option<Self>,
        shared: SharedLabels,
        sources: Sources,
    ) -> Result<Self, Error> {
        if !sources.is_empty()
            && std::iter::successors(fallback.as_ref(), |item| item.fallback.as_deref())
                .nth(sources::FALLBACKS)
                .is_some()
        {
            return Err(Error::Limit("fallback languages"));
        }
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
        let mut injected = HashSet::new();
        for &key in Message::ALL {
            if shared == SharedLabels::Separate {
                let text =
                    inherited.map_or_else(|| key.resolve(&tag, None), |base| base.label(key));
                labels.insert(key, text.to_owned());
            } else if !bundle.has_message(key.id()) {
                injected.insert(key.id());
                if let Some(base) = inherited {
                    missing.push_str(&crate::literal(key, base.label(key)));
                } else {
                    missing.push_str(key.fluent_entry(&tag));
                }
            }
        }
        if !missing.is_empty() {
            Loader::insert(&mut bundle, missing)?;
        }
        let mut catalogue = Self {
            bundle,
            labels,
            fallback: None,
            sources,
            shared,
            injected,
        };
        if shared == SharedLabels::Integrated {
            for &key in Message::ALL {
                let text = catalogue.format(key.id(), None).map_err(|error| {
                    if let Some((path, line)) = catalogue.location(key.id()) {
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

    /// Returns the defining file and one-based line for a named product entry.
    #[must_use]
    pub fn location(&self, id: &str) -> Option<(&Path, usize)> {
        self.sources
            .location(id)
            .or_else(|| self.fallback.as_ref()?.location(id))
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
        self.render(id, None, args, self.shared)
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
        self.render(id, Some(name), args, self.shared)
    }

    fn render(
        &self,
        id: &str,
        attribute: Option<&str>,
        args: Option<&FluentArgs<'_>>,
        shared: SharedLabels,
    ) -> Result<Cow<'_, str>, Error> {
        let pattern = self.bundle.get_message(id).and_then(|message| {
            attribute.map_or_else(
                || message.value(),
                |name| message.get_attribute(name).map(|a| a.value()),
            )
        });
        let visible = shared == SharedLabels::Integrated && self.shared == SharedLabels::Integrated;
        let Some(pattern) = pattern.filter(|_| visible || !self.injected.contains(id)) else {
            if let Some(other) = &self.fallback {
                let next = if visible {
                    shared
                } else {
                    SharedLabels::Separate
                };
                return other.render(id, attribute, args, next);
            }
            return Err(Error::Missing {
                id: id.to_owned(),
                attribute: attribute.map(str::to_owned),
            });
        };
        let mut errors = Vec::new();
        let value = self.bundle.format_pattern(pattern, args, &mut errors);
        if !self.sources.is_empty() && value.len() > sources::TEXT_BYTES {
            return Err(Error::Limit("rendered text"));
        }
        if !self.sources.is_empty() && errors.is_empty() && value.trim().is_empty() {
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
