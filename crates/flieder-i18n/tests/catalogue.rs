//! Fluent catalogue contracts for shared and host messages.

use flieder_design::{Message, Theme};
use flieder_i18n::{Catalogue, Error, FluentArgs, FluentValue, IntlLangMemoizer, Options};

#[test]
fn detail_switches_use_localised_overridable_roles() -> Result<(), Error> {
    for (tag, details, back) in [
        ("de-DE", "Details anzeigen", "Zurück zur Liste"),
        ("en-GB", "Show details", "Back to list"),
    ] {
        let labels = Catalogue::try_new(tag, [])?;
        assert_eq!(labels.label(Message::ShowDetails), details);
        assert_eq!(labels.label(Message::BackToList), back);
    }
    let labels = Catalogue::try_new("de", ["egui-back-to-list = Zur Übersicht"])?;
    assert_eq!(labels.label(Message::BackToList), "Zur Übersicht");
    Ok(())
}

#[test]
fn shared_theme_labels_and_host_terms_resolve_together() -> Result<(), Error> {
    let labels = Catalogue::try_new(
        "de_AT",
        ["-brand = Nacht\negui-violet = { -brand }\nwindow = { egui-settings }"],
    )?;
    assert_eq!(labels.label(Theme::Violet.label()), "Nacht");
    assert_eq!(labels.format("window", None)?, "Einstellungen");
    assert_eq!(labels.label(Message::Apply), "Übernehmen");
    for tag in ["de-DE", "en-GB", "pt_BR"] {
        let catalogue = Catalogue::try_new(tag, [])?;
        for &key in Message::ALL {
            assert_eq!(catalogue.label(key), key.resolve(tag, None));
            assert_eq!(catalogue.format(key.id(), None)?, catalogue.label(key));
        }
    }
    Ok(())
}

#[test]
fn invalid_resources_and_incomplete_labels_never_replace_a_catalogue() {
    assert!(
        matches!(Catalogue::try_new("!", []), Err(Error::Locale(_))),
        "invalid locale"
    );
    for sources in [
        ["broken", ""],
        ["a = One", "a = Two"],
        ["egui-theme = { $missing }", ""],
        ["egui-apply = { \" \" }", ""],
        ["egui-apply =\n    .hint = Hint", ""],
    ] {
        assert!(
            Catalogue::try_new("en-GB", sources).is_err(),
            "accepted invalid sources {sources:?}"
        );
    }
}

#[test]
fn fallback_handles_only_missing_translations() -> Result<(), Error> {
    let english = Catalogue::try_new(
        "en-GB",
        ["open = Open\nclose = Close\n    .tip = Close the window"],
    )?;
    let options = Options {
        fallback: Some(english),
        ..Options::default()
    };
    let french = Catalogue::try_new_with_options(
        "fr",
        ["open = { $name }\nclose = Fermer\negui-mode = Apparence"],
        options,
    )?;
    assert_eq!(french.label(Message::Mode), "Apparence");
    assert_eq!(french.format("close", None)?, "Fermer");
    assert_eq!(french.attribute("close", "tip", None)?, "Close the window");
    assert!(
        matches!(french.format("open", None), Err(Error::Format { .. })),
        "missing argument must surface"
    );
    assert!(
        matches!(french.format("absent", None), Err(Error::Missing { .. })),
        "unknown message in every locale"
    );
    Ok(())
}

const ITEMS: &str = "items = { $count ->
    [one] One file
   *[other] { $count } files
}";

#[test]
fn plural_rules_and_directional_isolation_are_explicit() -> Result<(), Error> {
    let labels = Catalogue::try_new("en-GB", [ITEMS, "title = Hello { $name }!"])?;
    let mut args = FluentArgs::new();
    args.set("count", 1);
    args.set("name", "Ada");
    assert_eq!(labels.format("items", Some(&args))?, "One file");
    assert_eq!(
        labels.format("title", Some(&args))?,
        "Hello \u{2068}Ada\u{2069}!"
    );
    args.set("count", 2);
    let options = Options {
        isolate: false,
        ..Options::default()
    };
    let plain = Catalogue::try_new_with_options("en-GB", [ITEMS], options)?;
    assert_eq!(plain.format("items", Some(&args))?, "2 files");
    Ok(())
}

#[test]
fn a_concurrent_catalogue_can_use_the_hosts_number_formatter() -> Result<(), Error> {
    fn number(value: &FluentValue<'_>, _: &IntlLangMemoizer) -> Option<String> {
        matches!(value, FluentValue::Number(_)).then(|| "two".to_owned())
    }
    fn concurrent<T: Send + Sync>() {}
    concurrent::<Catalogue>();
    let options = Options {
        formatter: Some(number),
        isolate: false,
        ..Options::default()
    };
    let labels = Catalogue::try_new_with_options("en", [ITEMS], options)?;
    let mut args = FluentArgs::new();
    args.set("count", 2);
    assert_eq!(labels.format("items", Some(&args))?, "two files");
    Ok(())
}

#[test]
fn plain_translations_cannot_inject_fluent_syntax() -> Result<(), Error> {
    let source = "A { $value } \" \\ \nnew-id = text\r\nالعربية";
    let entry = flieder_i18n::literal(Message::Settings, source);
    let labels = Catalogue::try_new("ar", [entry.as_str()])?;
    assert_eq!(labels.label(Message::Settings), source);
    assert!(
        matches!(labels.format("new-id", None), Err(Error::Missing { .. })),
        "plain text injected a message"
    );
    Ok(())
}

#[test]
fn regional_labels_use_the_configured_language_before_english() -> Result<(), Error> {
    let base = Catalogue::try_new("fr", ["egui-apply = Appliquer\negui-close = Fermer"])?;
    let options = Options {
        fallback: Some(base),
        ..Options::default()
    };
    let french = Catalogue::try_new_with_options(
        "fr-CA",
        ["egui-close = Quitter\nshortcut = { egui-apply }"],
        options,
    )?;
    assert_eq!(
        french.label(Message::Apply),
        "Appliquer",
        "regional fallback"
    );
    assert_eq!(
        french.format("shortcut", None)?,
        "Appliquer",
        "Fluent reference"
    );
    assert_eq!(french.label(Message::Close), "Quitter", "local override");

    let options = Options {
        fallback: Some(Catalogue::try_new("en-GB", [])?),
        ..Options::default()
    };
    let german = Catalogue::try_new_with_options("de-AT", [], options)?;
    assert_eq!(
        german.label(Message::Apply),
        "Übernehmen",
        "bundled local language"
    );
    Ok(())
}
