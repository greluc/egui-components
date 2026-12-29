//! A second distinct press cancels an active single-key recording.
use egui::{Event, Id, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{CapturedKey, EscapeKey, KeyOverlap, ShortcutEvent, ShortcutField};

#[test]
fn overlapping_keys_cancel_the_recording() {
    let mut unexpected = Vec::new();
    for (first, last) in [(Key::P, Key::X), (Key::X, Key::P)] {
        let mut host = Harness::new_ui_state(
            |ui, events: &mut Vec<ShortcutEvent<CapturedKey, ()>>| {
                let field = ShortcutField::new(Id::unique("key"), "Binding", "Listening")
                    .overlap(KeyOverlap::Cancel);
                events.extend(field.show_on_release(ui, "V", EscapeKey::Capture, Ok));
            },
            Vec::new(),
        );
        host.get_by_label("Binding").click_accesskit();
        host.run();
        host.key_down(Key::P);
        host.run();
        host.key_down(Key::X);
        host.run();
        let cancelled = host.get_by_label("Binding").accesskit_node().data().value() == Some("V");
        host.key_up(first);
        host.run();
        host.key_up(last);
        host.run();
        if !cancelled || !host.state().is_empty() {
            unexpected.push((first, cancelled, host.state().clone()));
        }
        host.state_mut().clear();
        host.get_by_label("Binding").click_accesskit();
        host.run();
        host.key_press(Key::F8);
        host.run();
        assert!(
            matches!(host.state().as_slice(),
                [ShortcutEvent::Recorded(key)] if key.logical == Key::F8
            ),
            "one deliberate F8"
        );
    }
    assert!(unexpected.is_empty(), "{unexpected:?}");
}

#[derive(Default)]
struct Host {
    recorded: Vec<ShortcutEvent<CapturedKey, ()>>,
    calls: usize,
    replacement: bool,
    translated: bool,
    disabled: bool,
}

fn field(policy: Option<KeyOverlap>, escape: EscapeKey) -> Harness<'static, Host> {
    Harness::new_ui_state(
        move |ui, host: &mut Host| {
            let name = if host.translated { "Taste" } else { "Binding" };
            let field = ShortcutField::new(Id::unique(host.replacement), name, "Listening");
            let field = policy.map_or(field, |rule| field.overlap(rule));
            ui.add_enabled_ui(!host.disabled, |ui| {
                let outcome = field.show_on_release(ui, "V", escape, |key| {
                    host.calls += 1;
                    Ok(key)
                });
                host.recorded.extend(outcome);
            });
            let _next = ui.button("Next");
            assert!(
                !ui.input(|input| input.key_pressed(Key::Enter) || input.key_pressed(Key::Space)),
                "no default action"
            );
        },
        Host::default(),
    )
}

#[test]
fn default_keeps_the_first_press() {
    let mut host = field(None, EscapeKey::Capture);
    host.get_by_label("Binding").click();
    host.run();
    host.key_down(Key::P);
    host.key_press(Key::X);
    host.key_up(Key::P);
    host.run();
    assert!(
        matches!(host.state().recorded.as_slice(), [ShortcutEvent::Recorded(key)] if key.logical==Key::P),
        "first key"
    );
}

#[test]
fn one_pass_consumes_both_presses_and_releases() {
    for other in [Key::X, Key::Enter, Key::Space, Key::Escape] {
        for first_up in [true, false] {
            let mut host = field(Some(KeyOverlap::Cancel), EscapeKey::Capture);
            host.key_press(Key::Tab);
            host.run();
            host.key_press(Key::Enter);
            host.run();
            host.key_down(Key::P);
            host.key_down(other);
            let order = if first_up {
                [Key::P, other]
            } else {
                [other, Key::P]
            };
            for key in order {
                host.key_up(key);
            }
            host.step();
            assert_eq!(
                host.get_by_label("Binding").accesskit_node().data().value(),
                Some("V"),
                "cancel on second press"
            );
            host.run();
            assert_eq!(host.state().calls, 0, "no validation");
            assert!(host.state().recorded.is_empty(), "no event");
        }
    }
}

const fn key(logical: Key, physical: Option<Key>, pressed: bool) -> Event {
    Event::Key {
        key: logical,
        physical_key: physical,
        pressed,
        repeat: false,
        modifiers: Modifiers::SHIFT,
    }
}

#[test]
fn physical_identity_precedes_logical_repeats() {
    for (logical, physical, cancelled) in [
        (Key::P, Some(Key::X), true),
        (Key::X, Some(Key::P), false),
        (Key::P, None, false),
        (Key::X, None, true),
    ] {
        let mut host = field(Some(KeyOverlap::Cancel), EscapeKey::Capture);
        host.get_by_label("Binding").click();
        host.run();
        host.event(key(Key::P, Some(Key::P), true));
        host.run();
        host.state_mut().translated = true;
        host.event(key(Key::P, Some(Key::P), true));
        host.event(key(Key::ShiftLeft, None, true));
        host.event(key(Key::Y, Some(Key::Y), false));
        host.event(key(logical, physical, true));
        host.run();
        let value = host.get_by_label("Taste").accesskit_node().data().value();
        assert_eq!(
            value,
            Some(if cancelled { "V" } else { "Listening" }),
            "held key"
        );
        host.event(key(Key::P, None, false));
        host.run();
        assert_eq!(host.state().calls, usize::from(!cancelled), "validation");
        if !cancelled {
            assert!(
                matches!(host.state().recorded.as_slice(), [ShortcutEvent::Recorded(key)] if key.modifiers==Modifiers::SHIFT && key.logical==Key::P),
                "original press"
            );
        }
    }
}

#[test]
fn losing_the_recording_discards_late_releases() {
    for case in 0..5 {
        let mut host = field(Some(KeyOverlap::Cancel), EscapeKey::Cancel);
        host.get_by_label("Binding").click_accesskit();
        host.run();
        host.key_down(Key::P);
        host.run();
        match case {
            0 => host.key_press(Key::Tab),
            1 => host.key_press(Key::Escape),
            2 => host.state_mut().disabled = true,
            3 => host.state_mut().replacement = true,
            _ => host.get_by_label("Next").click(),
        }
        host.run();
        host.state_mut().disabled = false;
        host.run();
        host.get_by_label("Binding").click_accesskit();
        host.run();
        host.key_down(Key::F8);
        host.key_up(Key::P);
        host.run();
        assert_eq!(host.state().calls, 0, "discard {case}");
        host.key_up(Key::F8);
        host.run();
        assert!(
            matches!(host.state().recorded.as_slice(),[ShortcutEvent::Recorded(key)] if key.logical==Key::F8),
            "new capture {case}"
        );
    }
}

#[test]
fn holding_the_second_key_does_not_restart_capture() {
    for second in [Key::Enter, Key::Space] {
        let mut host = field(Some(KeyOverlap::Cancel), EscapeKey::Capture);
        host.get_by_label("Binding").click();
        host.run();
        host.key_down(Key::P);
        host.run();
        host.key_down(second);
        host.run();
        host.key_down(second);
        host.run();
        host.key_up(second);
        host.key_up(Key::P);
        host.run();
        assert_eq!(
            host.get_by_label("Binding").accesskit_node().data().value(),
            Some("V"),
            "repeat of {second:?}"
        );
        assert_eq!(host.state().calls, 0, "no proposal");
    }
}
