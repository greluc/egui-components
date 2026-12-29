//! Exact application resources and explicit shared controls.

use flieder_i18n::{Builtins, Catalogue, Error, Message, Options, SharedLabels};

#[test]
fn product_messages_cannot_receive_an_implicit_translation_or_function() -> Result<(), Error> {
    let source = "a = { NUMBER(1) }\nb = { egui-apply }\nc = Stop";
    let host = Catalogue::loader("de-DE", Options::default())?
        .builtins(Builtins::None)
        .shared_labels(SharedLabels::Separate)
        .source("actions.ftl", source)?
        .finish()?;
    for id in ["a", "b"] {
        assert!(
            matches!(host.format(id, None), Err(Error::Format { .. })),
            "{id}"
        );
    }
    assert!(
        matches!(host.format("egui-apply", None), Err(Error::Missing { .. })),
        "product namespace"
    );
    assert_eq!(
        host.label(Message::Apply),
        "Übernehmen",
        "explicit shared label"
    );
    assert_eq!(host.format("c", None)?, "Stop", "checked fallback");
    Ok(())
}

#[test]
fn regional_product_fallback_does_not_expose_injected_english_labels() -> Result<(), Error> {
    let english = Catalogue::try_new("en", ["explicit = Expected"])?;
    let german = Catalogue::loader(
        "de",
        Options {
            fallback: Some(english),
            ..Options::default()
        },
    )?
    .shared_labels(SharedLabels::Separate)
    .finish()?;
    assert_eq!(
        german.format("explicit", None)?,
        "Expected",
        "product fallback"
    );
    assert!(
        german.format("egui-apply", None).is_err(),
        "implicit fallback"
    );
    Ok(())
}

#[test]
fn shared_errors_and_long_chains_retain_the_application_boundary() -> Result<(), Error> {
    let bad = Catalogue::loader("en", Options::default())?
        .source("actions.ftl", "ok = Yes\negui-apply = { unknown }")?
        .finish();
    assert!(
        matches!(bad, Err(Error::Source { line: 2, .. })),
        "shared source"
    );
    let mut fallback = Catalogue::loader("en", Options::default())?
        .source("base", "a = Base")?
        .finish()?;
    for _ in 0..8 {
        fallback = Catalogue::loader(
            "en",
            Options {
                fallback: Some(fallback),
                ..Options::default()
            },
        )?
        .source("empty", "")?
        .finish()?;
    }
    let too_many = Catalogue::loader(
        "en",
        Options {
            fallback: Some(fallback),
            ..Options::default()
        },
    )?
    .source("empty", "")?
    .finish();
    assert!(matches!(too_many, Err(Error::Limit(_))), "fallback depth");
    Ok(())
}
