use crate::{Catalogue, FluentValue, IntlLangMemoizer};

/// A host formatter returns None to defer to Fluent.
pub type Formatter = fn(&FluentValue<'_>, &IntlLangMemoizer) -> Option<String>;

/// Application policies applied when loading a catalogue.
pub struct Options {
    /// Isolate interpolated values for bidirectional text by default.
    pub isolate: bool,
    /// Optional domain-specific number or value formatting.
    pub formatter: Option<Formatter>,
    /// Further language to consult for absent application messages.
    pub fallback: Option<Catalogue>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            isolate: true,
            formatter: None,
            fallback: None,
        }
    }
}
