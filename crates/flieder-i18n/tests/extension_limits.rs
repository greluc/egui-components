//! Bounds for retained sources, including inactive extensions.

use std::error::Error as StdError;

use flieder_i18n::{
    CatalogueExtension, CatalogueExtensions, Error, ExtensionId, Language, sources,
};

fn language(tag: &str) -> Result<Language, Error> {
    Language::try_new(tag)?.source("common.ftl", "open = Open")
}

#[test]
fn language_chains_are_bounded_and_unambiguous() -> Result<(), Error> {
    assert!(CatalogueExtension::try_new(1, []).is_err(), "empty chain");
    assert!(
        CatalogueExtension::try_new(0, [language("en")?]).is_err(),
        "version zero"
    );
    assert!(
        CatalogueExtension::try_new(1, [Language::try_new("de")?]).is_err(),
        "no sources"
    );
    assert!(
        CatalogueExtension::try_new(1, [language("en-gb")?, language("en-GB")?]).is_err(),
        "same canonical language tag"
    );
    let tags = ["ar", "de", "en", "es", "fr", "it", "ja", "nl", "sv"];
    let mut languages: Vec<Language> = tags.into_iter().map(language).collect::<Result<_, _>>()?;
    CatalogueExtension::try_new(1, languages.clone())?;
    languages.push(language("zh")?);
    assert!(
        matches!(
            CatalogueExtension::try_new(1, languages),
            Err(Error::Limit("fallback languages"))
        ),
        "fallback language count"
    );
    Ok(())
}

#[test]
fn names_and_resource_sizes_are_checked_before_retention() -> Result<(), Error> {
    for name in ["", " ", "name\nline", "common.ftl"] {
        assert!(
            language("de")?.correction(name, "").is_err(),
            "invalid name {name:?}"
        );
    }
    let name = "n".repeat(sources::NAME_BYTES);
    let source = vec![b'x'; sources::FILE_BYTES];
    language("de")?.source(&name, &source)?;
    assert!(
        language("de")?.source(&format!("{name}x"), "").is_err(),
        "name limit"
    );
    assert!(
        language("de")?
            .source("extra", vec![0; sources::FILE_BYTES + 1])
            .is_err(),
        "file limit"
    );
    let mut many = Language::try_new("de")?;
    for index in 0..sources::FILES {
        many = many.source(&format!("part-{index}"), "")?;
    }
    assert!(
        many.correction("one-more", "").is_err(),
        "file count includes corrections"
    );
    Ok(())
}

#[test]
fn namespace_count_includes_inactive_sources() -> Result<(), Box<dyn StdError>> {
    let mut extensions = CatalogueExtensions::default();
    for index in 0..sources::EXTENSIONS {
        let id = ExtensionId::parse(&format!("org.example.{index}"))?;
        extensions.insert(id, CatalogueExtension::try_new(1, [language("de")?])?)?;
    }
    let id = ExtensionId::parse("org.example.extra")?;
    assert!(
        matches!(
            extensions.insert(id, CatalogueExtension::try_new(1, [language("en")?])?),
            Err(Error::Limit("extensions"))
        ),
        "extension count"
    );
    assert_eq!(
        extensions.sources().len(),
        sources::EXTENSIONS,
        "stored count"
    );
    Ok(())
}

#[test]
fn the_byte_budget_includes_other_namespaces() -> Result<(), Box<dyn StdError>> {
    let mut extensions = CatalogueExtensions::default();
    let mut future = Language::try_new("de")?;
    let source = vec![b'x'; sources::FILE_BYTES];
    for index in 0..sources::EXTENSION_BYTES / sources::FILE_BYTES {
        future = future.source(&format!("part-{index}"), &source)?;
    }
    let id = ExtensionId::parse("org.example.future")?;
    extensions.insert(id, CatalogueExtension::try_new(u32::MAX, [future])?)?;
    let extra = ExtensionId::parse("org.example.extra")?;
    let result = extensions.insert(extra, CatalogueExtension::try_new(1, [language("en")?])?);
    assert!(
        matches!(result, Err(Error::Limit("extension bytes"))),
        "combined limit"
    );
    Ok(())
}
