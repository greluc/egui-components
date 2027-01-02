//! Source budgets for the final Fluent catalogue.

use std::error::Error as StdError;
use std::path::Path;

use flieder_i18n::{
    Builtins, Catalogue, CatalogueExtension, CatalogueExtensions, Error, ExtensionId, Language,
    Message, Options, SharedLabels, literal, sources,
};

const BLOCK: usize = 4_096;

fn block(header: &str) -> String {
    format!("{header}{}\n", "x".repeat(BLOCK - header.len() - 1))
}

fn check_limit<T>(
    result: Result<T, Error>,
    file: &str,
    line: usize,
    id: &str,
    bytes: usize,
) -> Result<(), Box<dyn StdError>> {
    let Err(Error::Source {
        path,
        line: actual,
        cause,
    }) = result
    else {
        return Err(format!("expected a source error for {file}:{line} {id}").into());
    };
    assert_eq!(path, Path::new(file), "definition of {id}");
    assert_eq!(actual, line, "line of {id}");
    let Error::ExpansionLimit {
        id: name,
        bytes: size,
    } = *cause
    else {
        return Err(format!("expected an expansion error for {id}, got {cause}").into());
    };
    assert_eq!(name, id, "qualified pattern name");
    assert_eq!(size, bytes, "expanded UTF-8 bytes for {id}");
    Ok(())
}

#[test]
fn repeated_terms_count_each_time_at_the_utf8_boundary() -> Result<(), Box<dyn StdError>> {
    let term = block("-unit = ");
    let value = "title = { -unit }{ -unit }{ -unit }";
    let padding = "a".repeat(BLOCK - value.len() - "é".len());
    let load = |last: &str| {
        Catalogue::loader("en", Options::default())?
            .source("labels.ftl", &format!("{term}{value}{padding}{last}"))?
            .finish()
    };
    load("é")?;
    load("a\n# Notes\n\n")?;
    assert_eq!(sources::EXPANDED_BYTES, 16_384, "documented byte limit");
    check_limit(load("é!"), "labels.ftl", 2, "title", 16_385)
}

#[test]
fn calls_selectors_and_all_variants_count() -> Result<(), Box<dyn StdError>> {
    let names = block("-part = ") + &block("item = ");
    for pattern in [
        "title = { COUNT(-part, -part, -part, -part) }",
        "title = { COUNT(a: item, b: item, c: item, d: item) }",
        "title = { COUNT(-part) ->\n   *[any] { item }{ item }{ item }\n}",
        "title = { $n ->\n    [one] { item }{ -part }\n   *[other] { item }{ -part }\n}",
        "title = { { COUNT(item, -part, item, -part) } }",
        "title = { -part(-part, COUNT(item), form: item) }",
        "title = { -missing(-part, -part, form: item, other: item) }",
    ] {
        let result = Catalogue::loader("en", Options::default())?
            .source("words.ftl", &names)?
            .source("display.ftl", pattern)?
            .finish();
        check_limit(result, "display.ftl", 1, "title", 4 * BLOCK + pattern.len())?;
    }
    Ok(())
}

#[test]
fn attributes_have_their_own_budget_and_location() -> Result<(), Box<dyn StdError>> {
    let source = String::from("item = Short\n") + &block("    .tip = ");
    let value = "title = { item.tip }{ item.tip }{ item.tip }{ item.tip }";
    let candidate = Catalogue::loader("en", Options::default())?.source("item.ftl", &source)?;
    check_limit(
        candidate.source("ref.ftl", value)?.finish(),
        "ref.ftl",
        1,
        "title",
        4 * BLOCK + value.len(),
    )?;

    for owner in ["item", "-item"] {
        let attr = "    .tip = { -unit }{ -unit }{ -unit }{ -unit }";
        let input = format!("{}{owner} = Short\n{attr}", block("-unit = "));
        let result = Catalogue::loader("en", Options::default())?
            .source("attrs.ftl", &input)?
            .finish();
        check_limit(
            result,
            "attrs.ftl",
            3,
            &format!("{owner}.tip"),
            4 * BLOCK + attr.len(),
        )?;
    }
    Ok(())
}

#[test]
fn a_term_attribute_used_as_a_selector_has_its_own_size() -> Result<(), Box<dyn StdError>> {
    let source = String::from("-noun = Short\n") + &block("    .case = ") + &block("-unit = ");
    let pattern = "-label = { -noun.case ->\n   *[any] { -unit }{ -unit }{ -unit }\n}";
    let result = Catalogue::loader("en", Options::default())?
        .source("words.ftl", &source)?
        .source("terms.ftl", pattern)?
        .finish();
    check_limit(result, "terms.ftl", 1, "-label", 4 * BLOCK + pattern.len())
}

#[test]
fn the_same_dependency_is_charged_on_every_path() -> Result<(), Box<dyn StdError>> {
    let source = format!(
        "title = {{ -pair }}{{ -pair }}\n-pair = {{ -unit }}{{ -unit }}\n{}",
        block("-unit = ")
    );
    let result = Catalogue::loader("en", Options::default())?
        .source("tree.ftl", &source)?
        .finish();
    check_limit(
        result,
        "tree.ftl",
        1,
        "title",
        4 * BLOCK + "title = { -pair }{ -pair }\n".len() + 2 * "-pair = { -unit }{ -unit }\n".len(),
    )
}

#[test]
fn missing_targets_and_cycles_fail_at_different_stages() -> Result<(), Box<dyn StdError>> {
    let load = |text| {
        Catalogue::loader("en", Options::default())?
            .source("tree.ftl", text)?
            .finish()
    };
    let pack = load("title = { missing }")?;
    assert!(
        matches!(pack.format("title", None), Err(Error::Format { .. })),
        "missing reference belongs to the formatter"
    );
    let cycle = load("-one = { -two }\n-two = { CALL(-one) }");
    let Err(Error::Source { path, line, cause }) = cycle else {
        return Err("expected a cycle with a source".into());
    };
    assert_eq!(path, Path::new("tree.ftl"), "cycle source");
    assert!(
        matches!(*cause, Error::ReferenceCycle { id }
            if matches!((id.as_str(), line), ("-one", 1) | ("-two", 2))),
        "identify a pattern on the cycle"
    );
    Ok(())
}

#[test]
fn shared_labels_are_checked_before_formatting() -> Result<(), Box<dyn StdError>> {
    let title = "egui-apply = { TRANSLATE(-unit, -unit, -unit, -unit) }";
    let result = Catalogue::loader("en", Options::default())?
        .source("terms.ftl", &block("-unit = "))?
        .source("shared.ftl", title)?
        .finish();
    check_limit(
        result,
        "shared.ftl",
        1,
        "egui-apply",
        4 * BLOCK + title.len(),
    )
}

#[test]
fn a_self_reference_in_an_attribute_only_message_reports_its_line() -> Result<(), Box<dyn StdError>>
{
    let result = Catalogue::loader("en", Options::default())?
        .source(
            "item.ftl",
            "\u{feff}# Label\r\nitem =\r\n    .tip = { item.tip }",
        )?
        .finish();
    let Err(Error::Source { path, line, cause }) = result else {
        return Err("expected the cyclic attribute".into());
    };
    assert_eq!(path, Path::new("item.ftl"), "attribute source");
    assert_eq!(line, 3, "attribute line");
    assert!(
        matches!(*cause, Error::ReferenceCycle { id } if id == "item.tip"),
        "qualified attribute name"
    );
    Ok(())
}

#[test]
fn integrated_labels_count_only_inside_their_bundle() -> Result<(), Box<dyn StdError>> {
    let source = format!("egui-apply = {}", "x".repeat(4_096));
    let title = "title = { egui-apply }{ egui-apply }{ egui-apply }{ egui-apply }";
    let parent = Catalogue::try_new("fr", [source.as_str()])?;
    let size = literal(Message::Apply, parent.label(Message::Apply)).len();
    let options = Options {
        fallback: Some(parent),
        ..Options::default()
    };
    let result = Catalogue::loader("fr-CA", options)?
        .source("a.ftl", title)?
        .finish();
    check_limit(result, "a.ftl", 1, "title", title.len() + 4 * size)?;

    let separate = Catalogue::loader("fr", Options::default())?
        .shared_labels(SharedLabels::Separate)
        .source("a.ftl", title)?
        .finish()?;
    assert!(
        matches!(separate.format("title", None), Err(Error::Format { .. })),
        "private labels are absent"
    );
    Ok(())
}

#[test]
fn files_and_corrections_share_the_final_budget() -> Result<(), Box<dyn StdError>> {
    let title = "title = { -unit }{ -unit }{ -unit }{ heading }";
    let padding = "a".repeat(BLOCK - title.len() - "heading = Titre\n".len());
    let source = format!("{}{title}{padding}", block("-unit = "));
    let load = || {
        Catalogue::loader("fr", Options::default())?
            .file("tests/resources/fr.ftl")?
            .source("titles.ftl", &source)
    };
    load()?.finish()?;
    check_limit(
        load()?.correction("tests/resources/fix.ftl")?.finish(),
        "titles.ftl",
        2,
        "title",
        sources::EXPANDED_BYTES + " corrigé".len(),
    )?;
    let fixed = load()?
        .correction("tests/resources/fix.ftl")?
        .correction_source("final.ftl", "heading = Bon")?
        .finish()?;
    assert_eq!(fixed.format("header", None)?, "Bon", "latest message wins");
    Ok(())
}

#[test]
fn a_replaced_definition_drops_its_attributes_and_edges() -> Result<(), Box<dyn StdError>> {
    let title = "title = { -term }{ -term }{ -term }{ -term }\n";
    let base = format!("{title}-term = Small");
    let load = || Catalogue::loader("en", Options::default())?.source("base.ftl", &base);
    load()?.finish()?;
    let correction = block("-term = ");
    let result = load()?
        .correction_source("terms.ftl", &correction)?
        .finish();
    check_limit(result, "base.ftl", 1, "title", 4 * BLOCK + title.len())?;
    let pack = load()?
        .correction_source("cyclic.ftl", "title = X\n    .tip = { title.tip }")?
        .correction_source("final.ftl", "title = Final")?
        .finish()?;
    assert!(
        matches!(
            pack.attribute("title", "tip", None),
            Err(Error::Missing { .. })
        ),
        "removed attribute"
    );
    Ok(())
}

#[test]
fn invalid_extension_edits_preserve_the_active_language() -> Result<(), Box<dyn StdError>> {
    let mut extensions = CatalogueExtensions::default();
    let id = ExtensionId::parse("org.example.editor")?;
    let language = Language::try_new("en")?
        .source("input.ftl", format!("title = Short\n{}", block("-unit = ")))?;
    extensions.insert(
        id.clone(),
        CatalogueExtension::try_new(1, [language.clone()])?,
    )?;
    extensions.activate(&id, 1, Builtins::None)?;
    let title = "title = { -unit }{ -unit }{ -unit }{ -unit }";
    let edit = language.correction("edit.ftl", title)?;
    let result = extensions.replace(&id, CatalogueExtension::try_new(1, [edit])?, |_| Ok(()));
    let Err(Error::ExtensionLanguage {
        id: owner,
        tag,
        cause,
    }) = result
    else {
        return Err("expected the failing extension and language".into());
    };
    assert_eq!(owner, id, "extension");
    assert_eq!(tag, "en", "locale");
    check_limit::<()>(Err(*cause), "edit.ftl", 1, "title", 4 * BLOCK + title.len())?;
    let current = extensions.get(&id).ok_or("lost active catalogue")?;
    assert_eq!(
        current.format("title", None)?,
        "Short",
        "previous snapshot retained"
    );
    Ok(())
}

#[test]
fn a_full_chain_is_rejected_without_recursive_descent() -> Result<(), Box<dyn StdError>> {
    use std::fmt::Write as _;

    let mut input = String::from("m0 = End\n");
    for i in 1..sources::ENTRIES {
        writeln!(input, "m{i} = {{ m{} }}", i - 1)?;
    }
    let result = Catalogue::loader("en", Options::default())?
        .source("chain.ftl", &input)?
        .finish();
    let Err(Error::Source { cause, .. }) = result else {
        return Err("expected an expanded chain limit".into());
    };
    assert!(
        matches!(*cause, Error::ExpansionLimit {bytes, ..} if bytes > sources::EXPANDED_BYTES),
        "expanded budget"
    );
    Ok(())
}

#[test]
fn trusted_application_text_retains_its_own_policy() -> Result<(), Box<dyn StdError>> {
    let text = format!(
        "{}title = {{ -unit }}{{ -unit }}{{ -unit }}{{ -unit }}",
        block("-unit = ")
    );
    Catalogue::try_new("en", [text.as_str()])?;
    Catalogue::try_new_with_options("en", [text.as_str()], Options::default())?;
    Ok(())
}

#[test]
fn every_bundled_translation_passes_named_loading() -> Result<(), Box<dyn StdError>> {
    for tag in ["de-DE", "en-GB"] {
        let source = Message::fluent_resource(tag);
        let pack = Catalogue::loader(tag, Options::default())?
            .source("shared.ftl", source)?
            .finish()?;
        for &key in Message::ALL {
            assert_eq!(pack.label(key), key.resolve(tag, None), "{tag}: {key:?}");
        }
    }
    Ok(())
}
