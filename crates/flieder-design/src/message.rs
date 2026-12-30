use crate::{Mode, Preference};

fn uses_german(language_tag: &str) -> bool {
    let primary = language_tag
        .split_once(['-', '_'])
        .map_or(language_tag, |(tag, _)| tag);
    primary.eq_ignore_ascii_case("de")
}

// One declaration supplies typed keys, fallback labels and both Fluent resources.
macro_rules! messages {
    ($($name:ident, $id:literal, $en:literal, $de:literal, $context:literal;)+) => {
        /// Shared labels whose identifiers remain stable across language changes.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        #[non_exhaustive]
        pub enum Message {
            $(#[doc = $context] $name,)+
        }

        impl Message {
            /// Every shared message in catalogue order.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            /// Returns the key used in the host's Fluent catalogue.
            #[must_use]
            pub const fn id(self) -> &'static str {
                match self {
                    $(Self::$name => $id,)+
                }
            }

            /// Returns the German resource for a German language tag and British English otherwise.
            #[must_use]
            pub fn fluent_resource(language_tag: &str) -> &'static str {
                if uses_german(language_tag) {
                    concat!($("# ", $context, "\n", $id, " = ", $de, "\n",)+)
                } else {
                    concat!($("# ", $context, "\n", $id, " = ", $en, "\n",)+)
                }
            }

            /// Returns one Fluent definition for a missing shared label.
            #[must_use]
            pub fn fluent_entry(self, language_tag: &str) -> &'static str {
                if uses_german(language_tag) {
                    match self { $(Self::$name => concat!($id, " = ", $de, "\n"),)+ }
                } else {
                    match self { $(Self::$name => concat!($id, " = ", $en, "\n"),)+ }
                }
            }

            fn fallback(self, language_tag: &str) -> &'static str {
                if uses_german(language_tag) {
                    match self { $(Self::$name => $de,)+ }
                } else {
                    match self { $(Self::$name => $en,)+ }
                }
            }
        }
    };
}

messages! {
    Settings, "egui-settings", "Settings", "Einstellungen", "Title of the settings view.";
    Theme, "egui-theme", "Theme", "Design", "Label for the theme chooser.";
    Mode, "egui-mode", "Appearance", "Darstellung", "Label for lightness and contrast settings.";
    System, "egui-system", "Follow system", "Systemvorgabe", "Follow the desktop appearance.";
    Dark, "egui-dark", "Dark", "Dunkel", "Choose dark surfaces.";
    Light, "egui-light", "Light", "Hell", "Choose light surfaces.";
    DarkContrast, "egui-high-contrast-dark", "High contrast dark", "Dunkel mit hohem Kontrast",
        "Choose dark surfaces with increased contrast.";
    LightContrast, "egui-high-contrast-light", "High contrast light", "Hell mit hohem Kontrast",
        "Choose light surfaces with increased contrast.";
    Accent, "egui-accent", "Accent colour", "Akzentfarbe", "Label for the interaction colour.";
    Violet, "egui-violet", "Deep violet", "Dunkelviolett", "Name of the violet accent.";
    Sky, "egui-sky", "Sky blue", "Himmelblau", "Name of the blue accent.";
    Teal, "egui-teal", "Teal", "Petrol", "Name of the blue-green accent.";
    Orange, "egui-orange", "Orange", "Orange", "Name of the orange accent.";
    Custom, "egui-custom", "Custom", "Benutzerdefiniert", "Choose an individual accent colour.";
    Language, "egui-language", "Language", "Sprache", "Label for the interface language.";
    ReduceMotion, "egui-reduce-motion", "Reduce motion", "Bewegung reduzieren",
        "Limit interface animation.";
    TextScale, "egui-text-scale", "Text size", "Textgröße", "Scale text independently of controls.";
    Density, "egui-density", "Density", "Anzeigedichte", "Label for control spacing.";
    Compact, "egui-compact", "Compact", "Kompakt", "Use closely spaced controls.";
    Comfortable, "egui-comfortable", "Comfortable", "Komfortabel", "Give controls more space.";
    Touch, "egui-touch", "Touch", "Touchbedienung", "Use larger targets for touch input.";
    Apply, "egui-apply", "Apply", "Übernehmen", "Apply pending changes.";
    Cancel, "egui-cancel", "Cancel", "Abbrechen", "Cancel the current operation.";
    Reset, "egui-reset", "Reset", "Zurücksetzen", "Restore the default values.";
    Save, "egui-save", "Save", "Speichern", "Save the current changes.";
    Busy, "egui-busy", "Working", "In Arbeit", "Static status for a task of unknown duration.";
    ShowDetails, "egui-show-details", "Show details", "Details anzeigen", "Open the inspector for the selected item.";
    BackToList, "egui-back-to-list", "Back to list", "Zurück zur Liste", "Return to the list from the inspector.";
    Close, "egui-close", "Close", "Schließen", "Close the current view.";
}

impl Message {
    /// Returns the label for a stored appearance preference.
    #[must_use]
    pub const fn for_preference(preference: Preference) -> Self {
        match preference {
            Preference::System => Self::System,
            Preference::Fixed(Mode::Dark) => Self::Dark,
            Preference::Fixed(Mode::Light) => Self::Light,
            Preference::Fixed(Mode::DarkContrast) => Self::DarkContrast,
            Preference::Fixed(Mode::LightContrast) => Self::LightContrast,
        }
    }

    /// Uses the host's translation unless it is missing or blank.
    /// German tags such as `de-AT` and `de_AT` select German, others select British English.
    ///
    /// ```
    /// use flieder_design::Message;
    ///
    /// assert_eq!(Message::Apply.resolve("de-AT", None), "Übernehmen");
    /// assert_eq!(Message::Cancel.resolve("fr", Some("Annuler")), "Annuler");
    /// ```
    #[must_use]
    pub fn resolve<'host>(
        self,
        language_tag: &str,
        host_translation: Option<&'host str>,
    ) -> &'host str {
        host_translation
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| self.fallback(language_tag))
    }
}
