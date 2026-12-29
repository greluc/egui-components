//! Loading and replacing local Fluent translations.

use std::path::Path;

use flieder_i18n::{
    Builtins, Catalogue, Error, FluentArgs, FluentValue, Message, Options, SharedLabels,
};

const FRENCH: &str = "tests/resources/fr.ftl";
const FIX: &str = "tests/resources/fix.ftl";
const CORRECTION: &str = "tests/resources/correction.ftl";

#[test]
fn corrections_cannot_change_an_entry_kind_or_override_a_function() -> Result<(), Error> {
    for (loader, file, line) in [
        (
            Catalogue::loader("fr", Options::default())?.source("base", "brand = App")?,
            CORRECTION,
            1,
        ),
        (
            Catalogue::loader("fr", Options::default())?.source("base", "-heading = Titre")?,
            FIX,
            2,
        ),
        (
            Catalogue::loader("fr", Options::default())?
                .function("UNIT", |_, _| FluentValue::from("m"))?,
            CORRECTION,
            2,
        ),
    ] {
        let candidate = loader.correction(file);
        assert!(
            matches!(candidate, Err(Error::Source {path, line: n, ..}) if n == line && path == Path::new(file)),
            "collision in {file} at {line}"
        );
    }
    let candidate = Catalogue::loader("fr", Options::default())?
        .source("base", "-brand = Appli\ntitle = { -brand }")?
        .correction(CORRECTION)?
        .finish()?;
    assert_eq!(candidate.format("title", None)?, "App", "term correction");
    assert_eq!(
        candidate.location("-brand"),
        Some((Path::new(CORRECTION), 1)),
        "corrected term"
    );
    assert_eq!(
        candidate.location("brand"),
        None,
        "no message with that name"
    );
    Ok(())
}

#[test]
fn errors_belong_to_the_file_providing_each_pattern() -> Result<(), Error> {
    let fallback = Catalogue::loader("en", Options::default())?
        .source(
            "base.ftl",
            "# Base\nopen = { missing }\nclose = Close\n    .tip = { missing }",
        )?
        .finish()?;
    let labels = Catalogue::loader(
        "fr",
        Options {
            fallback: Some(fallback),
            ..Options::default()
        },
    )?
    .source("local.ftl", "open =\n    .tip = Ouvrir\nclose = Fermer")?
    .finish()?;
    assert!(
        matches!(labels.format("open", None), Err(Error::Format { .. })),
        "invalid fallback"
    );
    assert_eq!(
        labels.location("open"),
        Some((Path::new("base.ftl"), 2)),
        "fallback value"
    );
    assert!(
        matches!(
            labels.attribute("close", "tip", None),
            Err(Error::Format { .. })
        ),
        "invalid tooltip"
    );
    assert_eq!(
        labels.attribute_location("close", "tip"),
        Some((Path::new("base.ftl"), 3)),
        "fallback attribute"
    );
    assert_eq!(
        labels.attribute_location("open", "tip"),
        Some((Path::new("local.ftl"), 1)),
        "local attribute"
    );
    assert_eq!(
        labels.attribute_location("open", "label"),
        None,
        "absent attribute"
    );
    Ok(())
}

#[test]
fn files_overlay_whole_messages_and_resolve_in_the_same_bundle() -> Result<(), Error> {
    let candidate = Catalogue::loader("fr", Options::default())?
        .file(FRENCH)?
        .correction(FIX)?
        .finish()?;
    assert_eq!(
        candidate.format("header", None)?,
        "Titre corrigé",
        "reference sees fix"
    );
    assert_eq!(
        candidate.attribute("heading", "hint", None)?,
        "Lire",
        "attribute"
    );
    assert_eq!(
        candidate.label(Message::Apply),
        "Appliquer",
        "shared translation"
    );
    assert_eq!(
        candidate.location("heading"),
        Some((Path::new(FIX), 2)),
        "definition"
    );
    let wrong = Catalogue::loader("fr", Options::default())?
        .file(FRENCH)?
        .file(FIX);
    assert!(
        matches!(wrong, Err(Error::Source { line: 2, .. })),
        "duplicate in normal resource"
    );
    Ok(())
}

#[test]
fn host_policy_switches_are_independent_and_functions_are_explicit() -> Result<(), Error> {
    let number = "a = { NUMBER(1) }\nb = { egui-apply }";
    let host = Catalogue::loader("de", Options::default())?
        .builtins(Builtins::None)
        .source("actions", number)?
        .finish()?;
    assert_eq!(host.format("b", None)?, "Übernehmen", "integrated");
    assert!(host.format("a", None).is_err(), "no NUMBER");
    let host = Catalogue::loader("en", Options::default())?
        .shared_labels(SharedLabels::Separate)
        .source("actions", number)?
        .finish()?;
    assert_eq!(host.format("a", None)?, "1", "built-in");
    assert!(host.format("b", None).is_err(), "no implicit name");
    let explicit = Catalogue::loader(
        "de",
        Options {
            isolate: false,
            ..Options::default()
        },
    )?
    .builtins(Builtins::None)
    .shared_labels(SharedLabels::Separate)
    .function("NUMBER", |_, _| FluentValue::from("eins"))?
    .source(
        "actions",
        "a = { NUMBER(1) } { $unit }\negui-apply = Eigen\nb = { egui-apply }",
    )?
    .finish()?;
    let mut args = FluentArgs::new();
    args.set("unit", "Stück");
    assert_eq!(
        explicit.format("a", Some(&args))?,
        "eins Stück",
        "approved function"
    );
    assert_eq!(explicit.format("b", None)?, "Eigen", "authored text");
    assert_eq!(
        explicit.label(Message::Apply),
        "Übernehmen",
        "separate label"
    );
    Ok(())
}

#[test]
fn files_fail_with_a_path_and_line_before_replacing_a_working_pack() -> Result<(), Error> {
    let labels = Catalogue::loader("fr", Options::default())?
        .file(FRENCH)?
        .finish()?;
    for (text, line) in [
        ("ok = Safe\nbroken", 2),
        ("a = Text\na = Conflict", 2),
        (
            "# Comment\na = { { { { { { { { { { { { { { { { { 1 } } } } } } } } } } } } } } } } }",
            2,
        ),
    ] {
        let bad = Catalogue::loader("fr", Options::default())?.source(FIX, text);
        assert!(
            matches!(bad, Err(Error::Source {path, line: n, ..}) if n == line && path == Path::new(FIX)),
            "bad file {text}"
        );
    }
    let missing = Catalogue::loader("fr", Options::default())?.file("tests/resources/no.ftl");
    assert!(matches!(missing, Err(Error::Source { .. })), "missing file");
    assert_eq!(
        labels.format("header", None)?,
        "Titre",
        "previous snapshot retained"
    );
    Ok(())
}

#[test]
fn named_files_bound_counts_sizes_and_formatted_output() -> Result<(), Error> {
    let loader = || Catalogue::loader("en", Options::default());
    let huge = "x".repeat(512 * 1024 + 1);
    assert!(loader()?.source("large", &huge).is_err(), "file limit");
    assert!(
        loader()?
            .source("entry", &format!("a = {}", "x".repeat(8192)))
            .is_err(),
        "entry limit"
    );
    let mut batch = loader()?;
    for _ in 0..64 {
        batch = batch.source("empty", "")?;
    }
    assert!(batch.source("extra", "one = One").is_err(), "file count");
    let mut batch = loader()?;
    for group in 0..4 {
        let messages = (0..5_000)
            .map(|id| format!("i{group}-{id} = A"))
            .collect::<Vec<_>>()
            .join("\n");
        batch = batch.source("batch", &messages)?;
    }
    assert!(batch.source("extra", "another = A").is_err(), "entry count");
    let candidate = loader()?
        .source("app", "a = { $value }\nb = { \"\" }")?
        .finish()?;
    let mut args = FluentArgs::new();
    args.set("value", huge.as_str());
    assert!(candidate.format("a", Some(&args)).is_err(), "output limit");
    assert!(
        candidate.format("b", None).is_err(),
        "empty application value"
    );
    Ok(())
}
