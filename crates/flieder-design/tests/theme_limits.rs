//! File budgets, malformed envelopes and lossless serialisation.

#![cfg(feature = "theme-file")]

use std::error::Error;

use flieder_design::{ThemeDocument, ThemeFile};

const CORE: &str = include_str!("../examples/minimal.theme.toml");

fn with_data(values: &str) -> String {
    format!(
        "{CORE}\n[extensions.\"org.example.map\"]\nversion = 1\n[extensions.\"org.example.map\".data]\n{values}"
    )
}

fn rejected(bytes: &[u8], location: &str) {
    let failure = ThemeDocument::parse(bytes).err();
    assert!(
        failure
            .as_ref()
            .is_some_and(|e| e.location().contains(location) && e.source().is_some()),
        "expected an error at {location}, found {failure:?}"
    );
}

#[test]
fn schema_and_encoding_errors_identify_the_bad_input() {
    rejected(b"ok\xff", "byte 2");
    rejected(b"!", "byte 1");
    rejected(b"\xef\xbb\xbf!", "byte 4");
    rejected(b"schema = 3", "schema");
    rejected(b"schema = '2'", "schema");
    rejected(format!("{CORE}\nid='again'").as_bytes(), "byte ");
    rejected(format!("{CORE}\nextra=1").as_bytes(), "extra");
    rejected(format!("{CORE}\n[dark]\ntext=1").as_bytes(), "dark.text");
    rejected(format!("{CORE}\n[dark]\ntext='#14121B'").as_bytes(), "dark");
    rejected(with_data("a=1\na=2").as_bytes(), "byte ");
    rejected(with_data("scale=nan").as_bytes(), "scale");
    rejected(with_data("other=[1,inf]").as_bytes(), "other[1]");
    rejected(
        with_data("").replace("schema = 2", "schema = 1").as_bytes(),
        "extensions",
    );
}

#[test]
fn foreign_tables_cannot_be_reinterpreted_as_timestamps() -> Result<(), Box<dyn Error>> {
    let marker = r#"meta = { "$__toml_private_datetime" = "2026-12-29" }"#;
    rejected(with_data(marker).as_bytes(), "meta");
    rejected(
        with_data("stamp = 2026-12-29T12:34:56.1234567897Z").as_bytes(),
        "stamp",
    );
    let text = with_data("stamp = '2026-12-29T12:34:56.1234567897Z'");
    let mut document = ThemeDocument::parse(format!("\u{feff}{text}").as_bytes())?;
    document.set_name("Port")?;
    let saved = document.to_toml()?;
    assert!(
        saved.contains("2026-12-29T12:34:56.1234567897Z"),
        "exact text"
    );
    Ok(())
}

#[test]
fn undeclared_envelope_fields_and_bad_versions_are_rejected() {
    for (field, invalid) in [
        ("version", "version=0\ndata={}"),
        ("version", "version=4294967296\ndata={}"),
        ("version", "version=1.5\ndata={}"),
        ("version", "version='1'\ndata={}"),
        ("version", "data={}"),
        ("required", "version=1\nrequired=1\ndata={}"),
        ("data", "version=1\ndata=[]"),
        ("data", "version=1"),
        ("future", "version=1\ndata={}\nfuture=true"),
    ] {
        rejected(
            format!("{CORE}\n[extensions.\"org.example.map\"]\n{invalid}").as_bytes(),
            field,
        );
    }
    rejected(format!("{CORE}\nextensions=[]").as_bytes(), "extensions");
    rejected(
        format!("{CORE}\n[extensions.map]\nversion=1\ndata={{}}").as_bytes(),
        "map",
    );
}

#[test]
fn exact_file_budgets_are_measured_before_parsing() -> Result<(), Box<dyn Error>> {
    for (schema, maximum) in [(1, 64 * 1024), (2, 512 * 1024)] {
        let mut bytes = CORE
            .replace("schema = 2", &format!("schema = {schema}"))
            .into_bytes();
        bytes.resize(maximum, b' ');
        ThemeDocument::parse(&bytes)?;
        bytes.push(b' ');
        rejected(&bytes, "$");
    }
    Ok(())
}

#[test]
fn key_length_is_in_bytes_and_counts_are_inclusive() -> Result<(), Box<dyn Error>> {
    let longest = "ü".repeat(64);
    ThemeDocument::parse(with_data(&format!("'{longest}'=1")).as_bytes())?;
    rejected(with_data(&format!("'{longest}a'=1")).as_bytes(), "data");
    let mut profile = CORE.to_owned();
    for index in 0..32 {
        use std::fmt::Write;
        writeln!(
            profile,
            "\n[extensions.\"app.p{index}\"]\nversion=1\ndata={{}}"
        )?;
    }
    ThemeDocument::parse(profile.as_bytes())?;
    profile.push_str("[extensions.\"app.extra\"]\nversion=1\ndata={}");
    rejected(profile.as_bytes(), "extensions");
    Ok(())
}

#[test]
fn depth_and_node_limits_include_tables_and_array_elements() -> Result<(), Box<dyn Error>> {
    let nested = |n| with_data(&format!("deep={}1{}", "[".repeat(n), "]".repeat(n)));
    ThemeDocument::parse(nested(11).as_bytes())?;
    rejected(nested(12).as_bytes(), "deep");
    // Root, four common values, extensions, envelope, version, data and the array use ten nodes.
    let array = |size| with_data(&format!("items=[{}]", "0,".repeat(size)));
    ThemeDocument::parse(array(16_384 - 10).as_bytes())?;
    rejected(array(16_384 - 9).as_bytes(), "items");
    ThemeFile::parse(&array(16_384 - 10))?;
    assert!(
        ThemeFile::parse(&array(16_384 - 9)).is_err(),
        "display and editor count the schema key"
    );
    Ok(())
}

#[test]
fn expansion_cannot_overwrite_a_readable_source() -> Result<(), Box<dyn Error>> {
    let source = with_data(&format!(
        "label='{}'\nitems=[{}]",
        "x".repeat(480_000),
        "0,".repeat(16_000)
    ));
    let mut document = ThemeDocument::parse(source.as_bytes())?;
    assert!(
        document.to_toml().is_err(),
        "expanded output exceeds the budget"
    );
    assert!(
        document.set_name("Umbenannt").is_err(),
        "edit cannot discard source"
    );
    assert_eq!(
        document.theme().name(),
        "Coast",
        "previous snapshot retained"
    );
    Ok(())
}
