//! Source locations for collisions discovered when completing a catalogue.

use std::error::Error as StdError;
use std::path::Path;

use flieder_i18n::{
    Builtins, Catalogue, CatalogueExtension, CatalogueExtensions, Error, ExtensionId, FluentValue,
    Language, Options,
};

fn at_line<T>(result: Result<T, Error>, file: &str, expected: usize) {
    assert!(
        matches!(result, Err(Error::Source { ref path, line, .. }) if path == Path::new(file) && line == expected),
        "expected the collision in {file} at line {expected}, got {:?}",
        result.err()
    );
}

#[test]
fn late_functions_and_labels_report_the_named_definition() -> Result<(), Error> {
    for key in ["NUMBER", "-NUMBER"] {
        let text = format!("# Source\n{key} = App");
        let load = || Catalogue::loader("de", Options::default())?.source("de.ftl", &text);
        at_line(load()?.finish(), "de.ftl", 2);
        let corrected = load()?.correction_source("fix.ftl", &format!("# Local\n\n{key} = Fix"))?;
        at_line(corrected.finish(), "fix.ftl", 3);
        load()?.builtins(Builtins::None).finish()?;
    }
    let labels = Catalogue::loader("en", Options::default())?
        .source("terms.ftl", "# Terms\n-egui-apply = Reserved")?;
    at_line(labels.finish(), "terms.ftl", 2);
    let host = Catalogue::loader("en", Options::default())?
        .source("custom.ftl", "# Product\n-UNIT = m")?;
    at_line(
        host.function("UNIT", |_, _| FluentValue::from("m")),
        "custom.ftl",
        2,
    );
    assert!(
        matches!(
            Catalogue::try_new("de", ["NUMBER = App"]),
            Err(Error::Resource(_))
        ),
        "anonymous resources have no file location"
    );
    Ok(())
}

#[test]
fn duplicate_attributes_are_rejected_on_the_second_definition() -> Result<(), Error> {
    for key in ["title", "-title"] {
        let text = format!("{key} = File\n    .hint = Read\n    .hint = Edit");
        let load = || Catalogue::loader("en", Options::default());
        at_line(load()?.source("base.ftl", &text), "base.ftl", 3);
        let original = load()?.source("base.ftl", &format!("{key} = File\n    .hint = Read"))?;
        at_line(original.correction_source("fix.ftl", &text), "fix.ftl", 3);
    }
    let catalogue = Catalogue::loader("en", Options::default())?
        .source(
            "base.ftl",
            "title = File\n    .hint = Read\nopen = Open\n    .hint = Show",
        )?
        .correction_source("fix.ftl", "title = File\n    .hint = Edit")?
        .finish()?;
    assert_eq!(
        catalogue.attribute("title", "hint", None)?,
        "Edit",
        "correction"
    );
    assert_eq!(
        catalogue.attribute("open", "hint", None)?,
        "Show",
        "distinct message"
    );
    Ok(())
}

#[test]
fn activation_keeps_namespace_locale_file_and_line() -> Result<(), Box<dyn StdError>> {
    let id = ExtensionId::parse("org.example.editor")?;
    for (text, expected) in [
        ("# Local\n-NUMBER = Fix", 2),
        ("title = File\n    .hint = Read\n    .hint = Edit", 3),
    ] {
        let en = Language::try_new("en")?
            .source("base.ftl", "title = File\n    .hint = Edit")?
            .correction("fix.ftl", text)?;
        let mut extensions = CatalogueExtensions::default();
        extensions.insert(id.clone(), CatalogueExtension::try_new(1, [en])?)?;
        let Err(Error::ExtensionLanguage {
            id: owner,
            tag,
            cause,
        }) = extensions.activate(&id, 1, Builtins::Standard)
        else {
            return Err("invalid or missing extension error".into());
        };
        assert_eq!(owner, id, "namespace");
        assert_eq!(tag, "en", "locale");
        at_line::<()>(Err(*cause), "fix.ftl", expected);
        assert!(extensions.get(&id).is_none(), "partial catalogue");
    }
    Ok(())
}
