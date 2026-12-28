use std::borrow::Cow;
use std::collections::HashMap;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use unic_langid::LanguageIdentifier;

use crate::{Error, FluentArgs, FluentError, Message, Options};

type Bundle = FluentBundle<FluentResource>;

fn add(bundle: &mut Bundle, source: String) -> Result<(), Error> {
    let resource = FluentResource::try_new(source).map_err(|(_, errors)| {
        Error::Resource(errors.into_iter().map(FluentError::from).collect())
    })?;
    bundle.add_resource(resource).map_err(Error::Resource)
}

/// A thread-safe snapshot with preformatted control labels.
pub struct Catalogue {
    bundle: Bundle,
    labels: HashMap<Message, String>,
    fallback: Option<Box<Self>>,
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
        let locale = tag
            .parse::<LanguageIdentifier>()
            .map_err(|_| Error::Locale(tag.to_owned()))?;
        let inherited = options.fallback.as_ref().filter(|base| {
            let same_language = base
                .bundle
                .locales
                .first()
                .is_some_and(|id| id.language == locale.language);
            same_language || !matches!(locale.language.as_str(), "de" | "en")
        });
        let mut bundle = Bundle::new_concurrent(vec![locale]);
        bundle.set_use_isolating(options.isolate);
        bundle.set_formatter(options.formatter);
        bundle
            .add_builtins()
            .map_err(|error| Error::Resource(vec![error]))?;
        for source in sources {
            add(&mut bundle, source.to_owned())?;
        }
        let mut missing = String::new();
        for &key in Message::ALL {
            if !bundle.has_message(key.id()) {
                if let Some(base) = inherited {
                    missing.push_str(&crate::literal(key, base.label(key)));
                } else {
                    missing.push_str(key.fluent_entry(tag));
                }
            }
        }
        if !missing.is_empty() {
            add(&mut bundle, missing)?;
        }
        let mut catalogue = Self {
            bundle,
            labels: HashMap::with_capacity(Message::ALL.len()),
            fallback: None,
        };
        for &key in Message::ALL {
            let text = catalogue.format(key.id(), None)?;
            if text.trim().is_empty() {
                return Err(Error::Blank(key));
            }
            catalogue.labels.insert(key, text.into_owned());
        }
        catalogue.fallback = options.fallback.map(Box::new);
        Ok(catalogue)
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
        let pattern = self.bundle.get_message(id).and_then(|message| {
            attribute.map_or_else(
                || message.value(),
                |name| message.get_attribute(name).map(|a| a.value()),
            )
        });
        let Some(pattern) = pattern else {
            if let Some(other) = &self.fallback {
                return other.render(id, attribute, args);
            }
            return Err(Error::Missing {
                id: id.to_owned(),
                attribute: attribute.map(str::to_owned),
            });
        };
        let mut errors = Vec::new();
        let value = self.bundle.format_pattern(pattern, args, &mut errors);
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
