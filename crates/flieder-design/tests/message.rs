//! Public contracts for the shared settings and action messages.

use std::collections::BTreeSet;

use flieder_design::{Message, Mode, Preference};

#[test]
fn shared_ids_stay_independent_of_the_display_language() {
    assert_eq!(Message::Theme.id(), "egui-theme");
    assert_eq!(Message::DarkContrast.id(), "egui-high-contrast-dark");
    assert_eq!(Message::LightContrast.id(), "egui-high-contrast-light");
    assert_eq!(Message::Apply.id(), "egui-apply");
    assert_eq!(Message::Cancel.id(), "egui-cancel");
}

#[test]
fn preference_labels_cover_system_and_each_resolved_mode() {
    assert_eq!(Message::for_preference(Preference::System), Message::System);
    let modes = Mode::ALL.map(|mode| Message::for_preference(Preference::Fixed(mode)));
    assert_eq!(
        modes,
        [
            Message::Dark,
            Message::Light,
            Message::DarkContrast,
            Message::LightContrast,
        ]
    );
}

#[test]
fn each_message_can_use_a_borrowed_host_translation() {
    let custom = String::from("Übernehmen und schliessen");
    assert_eq!(Message::Apply.resolve("de-CH", Some(&custom)), custom);
    assert_eq!(Message::Cancel.resolve("de-CH", None), "Abbrechen");
    assert_eq!(Message::Apply.resolve("de-AT", Some("  ")), "Übernehmen");
    assert_eq!(Message::Cancel.resolve("fr", Some("Annuler")), "Annuler");
}

#[test]
fn fallback_uses_the_primary_language_subtag_then_british_english() {
    for tag in ["de", "de-DE", "DE-at", "de_AT", "de-CH-1901"] {
        assert_eq!(Message::Language.resolve(tag, None), "Sprache", "{tag}");
    }
    for tag in ["en-GB", "en", "fr-CA", "den", ""] {
        assert_eq!(Message::Language.resolve(tag, None), "Language", "{tag}");
    }
}

#[test]
fn each_fluent_resource_matches_all_typed_messages_exactly_once() {
    for tag in ["en-GB", "de-DE"] {
        let resource = Message::fluent_resource(tag);
        let mut ids = BTreeSet::new();
        for message in Message::ALL {
            let id = message.id();
            assert!(ids.insert(id), "duplicate message ID {id}");
            assert!(id.starts_with("egui-"), "missing namespace for {id}");
            assert!(
                id.bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'-'),
                "invalid identifier {id}"
            );
            let text = message.resolve(tag, None);
            assert!(!text.trim().is_empty(), "{id} in {tag}");
            let entry = format!("{id} = {text}");
            assert!(
                resource.lines().any(|line| line == entry),
                "{entry} in {tag}"
            );
        }
        let entries = resource.lines().filter(|line| line.contains(" = ")).count();
        assert_eq!(entries, ids.len(), "catalogue size in {tag}");
        let comments = resource
            .lines()
            .filter(|line| line.starts_with("# "))
            .count();
        assert_eq!(comments, ids.len(), "translation context in {tag}");
    }
}
