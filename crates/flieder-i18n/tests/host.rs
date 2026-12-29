//! Exact application resources and explicit shared controls.

use flieder_i18n::{Builtins, Catalogue, Error, FluentValue, Message, Options, SharedLabels};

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
    let english = Catalogue::loader("en", Options::default())?
        .shared_labels(SharedLabels::Separate)
        .builtins(Builtins::None)
        .function("APPROVED", |_, _| FluentValue::from("Expected"))?
        .source(
            "actions.ftl",
            "explicit = { APPROVED() }\nimplicit = { NUMBER(1) }",
        )?
        .finish()?;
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
    assert!(
        matches!(german.format("implicit", None), Err(Error::Format { .. })),
        "the fallback retains its stricter function policy"
    );
    Ok(())
}

#[test]
fn fallback_cannot_reintroduce_implicit_labels_or_functions() -> Result<(), Error> {
    for (labels, builtins) in [
        (SharedLabels::Separate, Builtins::Standard),
        (SharedLabels::Integrated, Builtins::None),
    ] {
        let fallback = Catalogue::try_new("en", ["a = { egui-apply }\nb = { NUMBER(1) }"])?;
        let candidate = Catalogue::loader(
            "de",
            Options {
                fallback: Some(fallback),
                ..Options::default()
            },
        )?
        .shared_labels(labels)
        .builtins(builtins)
        .finish();
        assert!(
            matches!(
                (labels, candidate),
                (SharedLabels::Separate, Err(Error::IntegratedFallback))
                    | (SharedLabels::Integrated, Err(Error::BuiltinFallback))
            ),
            "implicit fallback for {labels:?} and {builtins:?}"
        );
    }
    Ok(())
}

#[test]
fn shared_errors_identify_the_invalid_entry() -> Result<(), Error> {
    let bad = Catalogue::loader("en", Options::default())?
        .source("actions.ftl", "ok = Yes\negui-apply = { unknown }")?
        .finish();
    assert!(
        matches!(bad, Err(Error::Source { line: 2, .. })),
        "shared source"
    );
    Ok(())
}

#[test]
fn loaders_with_and_without_files_observe_the_fallback_limit() -> Result<(), Error> {
    for named in [true, false] {
        let add_language = |fallback| {
            let loader = Catalogue::loader(
                "en",
                Options {
                    fallback: Some(fallback),
                    ..Options::default()
                },
            )?;
            if named {
                loader.source("empty", "")?.finish()
            } else {
                loader.finish()
            }
        };
        let mut fallback = Catalogue::try_new("en", ["a = Base"])?;
        for _ in 0..flieder_i18n::sources::FALLBACKS {
            fallback = add_language(fallback)?;
        }
        let extra = add_language(fallback);
        assert!(
            matches!(extra, Err(Error::Limit(_))),
            "fallback depth with named source {named}"
        );
    }
    Ok(())
}
