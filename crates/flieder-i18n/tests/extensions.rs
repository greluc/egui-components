//! Isolation and round trips for host-supplied Fluent extensions.

use std::error::Error as StdError;
use std::path::Path;

use flieder_i18n::{
    Builtins, Catalogue, CatalogueExtension, CatalogueExtensions, Error, ExtensionId, Language,
    Message, Options, SourceKind,
};

#[test]
fn each_extension_has_a_private_chain_and_corrections() -> Result<(), Box<dyn StdError>> {
    let main = Catalogue::try_new("de", ["title = Hauptfenster\nprivate = Vertraulich"])?;
    let first = ExtensionId::parse("org.example.one")?;
    let second = ExtensionId::parse("org.example.two")?;
    let mut extensions = CatalogueExtensions::default();
    let de = Language::try_new("de")?
        .source(
            "base.ftl",
            "title = Entwurf\nheader = { title }\nbody = { private }",
        )?
        .correction("fix.ftl", "title = Vorschau\negui-apply = Sichern")?;
    let en = Language::try_new("en")?.source("en.ftl", "title = Preview\n    .hint = Read")?;
    extensions.insert(first.clone(), CatalogueExtension::try_new(1, [de, en])?)?;
    let fr = Language::try_new("fr")?.source("base.ftl", "title = Aperçu")?;
    extensions.insert(second.clone(), CatalogueExtension::try_new(3, [fr])?)?;
    extensions.activate(&first, 1, Builtins::None)?;
    let other = extensions.activate(&second, 3, Builtins::None)?;
    assert_eq!(other.format("title", None)?, "Aperçu", "private title");
    assert!(other.format("header", None).is_err(), "no sibling lookup");
    let local = extensions.get(&first).ok_or("missing first extension")?;
    assert_eq!(
        local.format("header", None)?,
        "Vorschau",
        "local correction"
    );
    assert_eq!(
        local.attribute("title", "hint", None)?,
        "Read",
        "local fallback"
    );
    assert_eq!(
        local.location("title"),
        Some((Path::new("fix.ftl"), 1)),
        "correction"
    );
    assert!(
        matches!(local.format("body", None), Err(Error::Format { .. })),
        "no access to main"
    );
    assert_eq!(
        local.format("egui-apply", None)?,
        "Sichern",
        "private label"
    );
    assert_eq!(local.label(Message::Apply), "Übernehmen", "separate labels");
    assert_eq!(main.format("title", None)?, "Hauptfenster", "main message");
    assert_eq!(main.label(Message::Apply), "Übernehmen", "main label");
    Ok(())
}

#[test]
fn in_memory_corrections_keep_their_source_location() -> Result<(), Error> {
    let catalogue = Catalogue::loader("de", Options::default())?
        .source("original", "file = Datei")?
        .correction_source("local", "# Lokale Form\nfile = Dokument")?
        .finish()?;
    assert_eq!(catalogue.format("file", None)?, "Dokument", "replacement");
    assert_eq!(
        catalogue.location("file"),
        Some((Path::new("local"), 2)),
        "source line"
    );
    Ok(())
}

fn pack(version: u32, text: &str) -> Result<CatalogueExtension, Error> {
    let language = Language::try_new("de")?.source("base.ftl", text)?;
    CatalogueExtension::try_new(version, [language])
}

fn rebuild(extension: &CatalogueExtension) -> Result<CatalogueExtension, Error> {
    let mut languages = Vec::new();
    for language in extension.languages() {
        let mut copy = Language::try_new(language.tag())?;
        for resource in language.resources() {
            copy = match resource.kind() {
                SourceKind::Translation => copy.source(resource.name(), resource.bytes())?,
                SourceKind::Correction => copy.correction(resource.name(), resource.bytes())?,
                _ => return Err(Error::InvalidExtension("unrecognised source kind")),
            };
        }
        languages.push(copy);
    }
    CatalogueExtension::try_new(extension.version(), languages)
}

#[test]
fn editing_one_extension_preserves_opaque_sources() -> Result<(), Box<dyn StdError>> {
    let known = ExtensionId::parse("org.example.editor")?;
    let future = ExtensionId::parse("org.example.future")?;
    let mut extensions = CatalogueExtensions::default();
    let opaque = Language::try_new("de-AT")?
        .source("history.ftl", "\u{feff}# Draft\r\nnew syntax\r\n")?
        .correction("changes.ftl", [0xff, 0x00])?;
    let newer = CatalogueExtension::try_new(4, [opaque])?;
    extensions.insert(future.clone(), newer.clone())?;
    extensions.insert(known.clone(), pack(1, "title = Entwurf")?)?;
    assert!(
        matches!(
            extensions.activate(&future, 3, Builtins::None),
            Err(Error::ExtensionVersion {
                expected: 3,
                found: 4,
                ..
            })
        ),
        "unsupported version"
    );
    assert!(
        matches!(extensions.replace(&future, pack(4, "title = Neu")?, |_| Ok(())),
            Err(Error::InactiveExtension(id)) if id == future),
        "inactive"
    );
    assert!(
        matches!(extensions.insert(known.clone(), pack(2, "title = Neu")?),
            Err(Error::DuplicateExtension(id)) if id == known),
        "duplicate ID"
    );
    extensions.activate(&known, 1, Builtins::None)?;
    extensions.replace(&known, pack(1, "title = Fertig")?, |catalogue| {
        catalogue.format("title", None).map(drop)
    })?;
    let mut reopened = CatalogueExtensions::default();
    for (id, source) in extensions.sources() {
        reopened.insert(id.clone(), rebuild(source)?)?;
    }
    let active = reopened.activate(&known, 1, Builtins::None)?;
    assert_eq!(active.format("title", None)?, "Fertig", "persisted edit");
    assert!(
        reopened.get(&future).is_none(),
        "activation is a host decision"
    );
    assert!(
        reopened
            .sources()
            .any(|(id, source)| id == &future && source == &newer),
        "opaque data"
    );
    Ok(())
}

#[test]
fn rejected_changes_keep_the_sources_and_live_catalogue() -> Result<(), Box<dyn StdError>> {
    let id = ExtensionId::parse("org.example.editor")?;
    let mut extensions = CatalogueExtensions::default();
    let original = pack(1, "title = Vorschau")?;
    extensions.insert(id.clone(), original.clone())?;
    extensions.activate(&id, 1, Builtins::None)?;
    for candidate in [
        pack(2, "title = Neu")?,
        pack(1, "title = Neu\ntitle = Doppelt")?,
        pack(1, "title = {")?,
        pack(1, "missing = Fehlt")?,
        pack(1, "title = { NUMBER(2) }")?,
    ] {
        let result = extensions.replace(&id, candidate, |catalogue| {
            catalogue.format("title", None).map(drop)
        });
        assert!(result.is_err(), "a rejected edit must be atomic");
        assert_eq!(
            extensions.sources().next(),
            Some((&id, &original)),
            "old source"
        );
        let live = extensions.get(&id).ok_or("lost active catalogue")?;
        assert_eq!(live.format("title", None)?, "Vorschau", "old snapshot");
    }
    Ok(())
}

#[test]
fn one_builtin_policy_covers_the_entire_chain() -> Result<(), Box<dyn StdError>> {
    let id = ExtensionId::parse("org.example.numbers")?;
    let mut extensions = CatalogueExtensions::default();
    let de = Language::try_new("de")?.source("de", "title = { number }")?;
    let en = Language::try_new("en")?.source("en", "number = { NUMBER(2) }")?;
    extensions.insert(id.clone(), CatalogueExtension::try_new(1, [de, en])?)?;
    let restricted = extensions.activate(&id, 1, Builtins::None)?;
    assert!(
        restricted.format("number", None).is_err(),
        "fallback cannot enable NUMBER"
    );
    let standard = extensions.activate(&id, 1, Builtins::Standard)?;
    assert_eq!(standard.format("number", None)?, "2", "explicit opt-in");
    assert!(
        standard.format("title", None).is_err(),
        "references are locale-local"
    );
    Ok(())
}

#[test]
fn correction_errors_identify_language_resource_and_line() -> Result<(), Box<dyn StdError>> {
    let id = ExtensionId::parse("org.example.errors")?;
    for bytes in [
        b"# Fix\n\xff".as_slice(),
        b"# Fix\n-title = Term",
        b"title = One\ntitle = Two",
    ] {
        let en = Language::try_new("en")?
            .source("base.ftl", "title = File")?
            .correction("fix.ftl", bytes)?;
        let mut extensions = CatalogueExtensions::default();
        extensions.insert(id.clone(), CatalogueExtension::try_new(1, [en])?)?;
        let Err(Error::ExtensionLanguage {
            id: owner,
            tag,
            cause,
        }) = extensions.activate(&id, 1, Builtins::None)
        else {
            return Err("missing extension diagnostic".into());
        };
        assert_eq!(owner, id, "namespace");
        assert_eq!(tag, "en", "language");
        assert!(
            matches!(*cause, Error::Source { ref path, line: 2, .. } if path == Path::new("fix.ftl")),
            "{cause}"
        );
        assert!(extensions.get(&id).is_none(), "no partial catalogue");
    }
    Ok(())
}
