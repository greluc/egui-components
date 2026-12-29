//! Preservation of portable theme data across independent applications.

#![cfg(feature = "theme-file")]

use std::error::Error;
use std::io;

use flieder_design::theme_document::{Table, Value};
use flieder_design::{
    Mode, Rgb, ThemeDocument, ThemeExtension, ThemeFile, ThemeRegistry, ThemeRole,
};

const EXAMPLE: &[u8] = include_bytes!("../examples/extended.theme.toml");
const MINIMAL: &[u8] = include_bytes!("../examples/minimal.theme.toml");

#[test]
fn the_palette_reader_understands_optional_extensions() -> Result<(), Box<dyn Error>> {
    let source = str::from_utf8(EXAMPLE)?;
    let document = ThemeDocument::parse(EXAMPLE)?;
    let display = ThemeFile::load("examples/extended.theme.toml")?;
    for mode in Mode::ALL {
        assert_eq!(
            display.palette(mode),
            document.theme().palette(mode),
            "reader parity"
        );
    }
    let required = source.replace("required = false", "required = true");
    assert!(
        ThemeFile::parse(&required).is_err(),
        "required payload needs a validator"
    );
    Ok(())
}

#[derive(Debug, Eq, PartialEq)]
struct Columns<const MAP: bool>(u8);

impl<const MAP: bool> ThemeExtension for Columns<MAP> {
    const NAMESPACE: &'static str = if MAP {
        "org.example.map"
    } else {
        "org.example.reader"
    };
    const VERSION: u32 = if MAP { 3 } else { 1 };
    type Error = io::Error;

    fn validate(theme: &ThemeFile, data: &Table) -> Result<Self, Self::Error> {
        if theme.id() == "light" {
            return Err(io::Error::other("reserved profile"));
        }
        let count = data
            .get("columns")
            .and_then(Value::as_integer)
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| (1..=8).contains(n));
        count
            .map(Self)
            .ok_or_else(|| io::Error::other("expected 1 to 8 columns"))
    }
}

type Reader = Columns<false>;
type Map = Columns<true>;

fn edit_columns<T: ThemeExtension>(
    document: &mut ThemeDocument,
    count: u8,
) -> Result<(), Box<dyn Error>> {
    let mut table = document.data(T::NAMESPACE).ok_or("missing data")?.clone();
    table.insert("columns".into(), Value::Integer(i64::from(count)));
    document.set_extension::<T>(table)?;
    Ok(())
}

#[test]
fn applications_take_turns_editing_one_profile() -> Result<(), Box<dyn Error>> {
    let mut reader = ThemeRegistry::default();
    reader.register::<Reader>()?;
    let mut map = ThemeRegistry::default();
    map.register::<Map>()?;
    let original = ThemeDocument::parse(EXAMPLE)?;
    let mut first = reader.parse(EXAMPLE)?;
    assert_eq!(
        first.extension::<Reader>(),
        Some(&Columns(2)),
        "typed projection"
    );
    assert!(
        first.extension::<Map>().is_none(),
        "foreign data stays opaque"
    );
    assert_eq!(first.version(Map::NAMESPACE), Some(3), "foreign version");
    assert!(
        edit_columns::<Map>(&mut first, 3).is_err(),
        "foreign edit refused"
    );
    edit_columns::<Reader>(&mut first, 4)?;
    first.set_accent(Rgb::SKY)?;
    let mut second = map.parse(first.to_toml()?.as_bytes())?;
    assert_eq!(
        second.data(Map::NAMESPACE),
        original.data(Map::NAMESPACE),
        "original nested tables and arrays"
    );
    assert_eq!(
        second.extension::<Map>(),
        Some(&Columns(5)),
        "second projection"
    );
    edit_columns::<Map>(&mut second, 6)?;
    second.set_name("Küste")?;
    let reopened = reader.parse(second.to_toml()?.as_bytes())?;
    assert_eq!(
        reopened.extension::<Reader>(),
        Some(&Columns(4)),
        "first edit"
    );
    assert_eq!(
        reopened.data(Reader::NAMESPACE),
        first.data(Reader::NAMESPACE),
        "captions preserved"
    );
    assert_eq!(
        reopened.data(Map::NAMESPACE),
        second.data(Map::NAMESPACE),
        "second edit"
    );
    assert_eq!(reopened.theme().id(), "coast", "stable identity");
    assert_eq!(reopened.theme().name(), "Küste", "name independent of ID");
    assert_eq!(reopened.theme().accent(), Rgb::SKY, "edited seed");
    for mode in Mode::ALL {
        let theme = reopened.theme();
        assert_eq!(
            theme.palette(mode).canvas,
            original.theme().palette(mode).canvas,
            "shared surfaces"
        );
        theme.controls(mode).validate(theme.palette(mode))?;
    }
    Ok(())
}

#[test]
fn a_rejected_candidate_keeps_the_previous_snapshot() -> Result<(), Box<dyn Error>> {
    let mut registry = ThemeRegistry::default();
    registry.register::<Reader>()?;
    assert!(
        registry.register::<Reader>().is_err(),
        "duplicate namespace"
    );
    let mut doc = registry.parse(EXAMPLE)?;
    let before = doc.to_toml()?;
    assert!(
        edit_columns::<Reader>(&mut doc, 0).is_err(),
        "invalid host payload"
    );
    assert!(doc.set_name(" ").is_err(), "invalid name");
    assert!(
        doc.set_colour(Mode::Light, ThemeRole::Text, Some(Rgb::WHITE))
            .is_err(),
        "invalid contrast"
    );
    assert_eq!(doc.to_toml()?, before, "no partial commit");
    assert_eq!(
        doc.extension::<Reader>(),
        Some(&Columns(2)),
        "original typed state"
    );
    let collision = before.replace("id = \"coast\"", "id = \"light\"");
    assert!(
        ThemeDocument::parse(collision.as_bytes()).is_ok(),
        "ID policy belongs to host"
    );
    assert!(
        registry.parse(collision.as_bytes()).is_err(),
        "host reserves light"
    );
    Ok(())
}

#[test]
fn unsupported_versions_and_requirements_never_replace_data() -> Result<(), Box<dyn Error>> {
    let text = str::from_utf8(EXAMPLE)?;
    let required = text.replace("required = false", "required = true");
    assert!(
        ThemeDocument::parse(required.as_bytes()).is_err(),
        "missing required validator"
    );
    let mut registry = ThemeRegistry::default();
    registry.register::<Map>()?;
    let mut doc = registry.parse(required.as_bytes())?;
    edit_columns::<Map>(&mut doc, 1)?;
    assert!(
        ThemeDocument::parse(doc.to_toml()?.as_bytes()).is_err(),
        "required flag survives"
    );
    let newer = text.replace("version = 3", "version = 4");
    assert!(
        registry.parse(newer.as_bytes()).is_err(),
        "no downgrade of known data"
    );
    let mut other = ThemeDocument::parse(newer.as_bytes())?;
    other.set_name("Future")?;
    let saved = other.to_toml()?;
    assert_eq!(
        ThemeDocument::parse(saved.as_bytes())?.version(Map::NAMESPACE),
        Some(4),
        "opaque version"
    );
    Ok(())
}

#[test]
fn legacy_migration_is_idempotent_and_respects_mode_overrides() -> Result<(), Box<dyn Error>> {
    let original = include_str!("../examples/harbour.theme.toml");
    let old = ThemeFile::parse(original)?;
    let mut document = ThemeDocument::parse(original.as_bytes())?;
    let saved = document.to_toml()?;
    assert_eq!(
        saved.parse::<Table>()?.get("schema"),
        Some(&Value::Integer(2)),
        "explicit schema"
    );
    let reopened = ThemeDocument::parse(saved.as_bytes())?;
    assert_eq!(saved, reopened.to_toml()?, "repeat migration");
    for mode in Mode::ALL {
        assert_eq!(
            old.palette(mode),
            reopened.theme().palette(mode),
            "resolved colours"
        );
        assert_eq!(
            old.controls(mode),
            reopened.theme().controls(mode),
            "control colours"
        );
    }
    document.set_colour(Mode::Dark, ThemeRole::Canvas, Some(Rgb::BLACK))?;
    assert_eq!(
        document.theme().palette(Mode::Dark).canvas,
        Rgb::BLACK,
        "override"
    );
    document.set_colour(Mode::Dark, ThemeRole::Canvas, None)?;
    assert_eq!(
        document.theme().palette(Mode::Dark).canvas,
        ThemeDocument::parse(MINIMAL)?
            .theme()
            .palette(Mode::Dark)
            .canvas,
        "inherited surface"
    );
    Ok(())
}

#[test]
fn an_owner_can_add_an_extension_without_replacing_the_core() -> Result<(), Box<dyn Error>> {
    let mut registry = ThemeRegistry::default();
    registry.register::<Reader>()?;
    let mut doc = registry.parse(MINIMAL)?;
    doc.set_extension::<Reader>("columns = 3".parse()?)?;
    assert_eq!(
        doc.extension::<Reader>(),
        Some(&Columns(3)),
        "registered data"
    );
    let common = ThemeDocument::parse(doc.to_toml()?.as_bytes())?;
    assert_eq!(common.theme().id(), "coast", "portable identity");
    assert_eq!(common.version(Reader::NAMESPACE), Some(1), "owner version");
    Ok(())
}
