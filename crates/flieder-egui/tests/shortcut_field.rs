//! Recording uses an explicit host validator, independent of the current binding.

use egui::accesskit::{Invalid, Role};
use egui::os::OperatingSystem;
use egui::{Event, Id, Key, KeyboardShortcut, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{ShortcutEvent, ShortcutField};

type Recorded = Vec<ShortcutEvent<KeyboardShortcut, Key>>;
const NAME: &str = "Einstellungen";
const PROMPT: &str = "Neue Tastenkombination drücken";

fn recorder() -> Harness<'static, Recorded> {
    let mut host = Harness::builder()
        .with_os(OperatingSystem::Mac)
        .build_ui_state(
            |ui, events: &mut Recorded| {
                let field = ShortcutField::new(Id::unique("keys"), NAME, PROMPT)
                    .with_error(Some("Bereits vergeben"));
                events.extend(field.show(ui, "Strg+K", |keys| {
                    if matches!(keys.logical_key, Key::Pause | Key::S | Key::Escape) {
                        Err(keys.logical_key)
                    } else {
                        Ok(keys)
                    }
                }));
                let _next = ui.button("Weiter");
            },
            Vec::new(),
        );
    host.key_press(Key::Tab);
    host.run();
    host
}

fn assert_value(host: &Harness<'_, Recorded>, value: &str) {
    let button = host.get_by_role_and_label(Role::Button, NAME);
    let node = button.accesskit_node();
    assert_eq!(node.value().as_deref(), Some(value), "binding or prompt");
    assert_eq!(
        node.description().as_deref(),
        Some("Bereits vergeben"),
        "host error"
    );
    assert_eq!(
        node.data().invalid(),
        Some(Invalid::True),
        "invalid binding"
    );
}

fn start(host: &mut Harness<'_, Recorded>) {
    host.key_press(Key::Enter);
    host.run();
    assert_value(host, PROMPT);
}

#[test]
fn waits_for_activation_and_a_non_modifier_then_validates_once() {
    let mut host = recorder();
    host.key_press(Key::K);
    host.run();
    assert_eq!(*host.state(), []);
    assert_value(&host, "Strg+K");
    start(&mut host);
    for key in [
        Key::SuperRight,
        Key::AltLeft,
        Key::ShiftRight,
        Key::ControlLeft,
    ] {
        host.key_press(key);
        host.run();
        assert_value(&host, PROMPT);
    }
    let modifiers = Modifiers::COMMAND | Modifiers::SHIFT;
    host.key_press_modifiers(modifiers, Key::K);
    host.run();
    assert_eq!(
        *host.state(),
        [ShortcutEvent::Recorded(KeyboardShortcut::new(
            modifiers,
            Key::K
        ))]
    );
    assert_value(&host, "Strg+K");
    for key in [Key::S, Key::Pause, Key::Escape] {
        start(&mut host);
        host.key_press_modifiers(Modifiers::SHIFT, key);
        host.run();
        assert_eq!(host.state().last(), Some(&ShortcutEvent::Rejected(key)));
    }
}

#[test]
fn clipboard_events_record_only_the_command() {
    for (event, key) in [
        (Event::Copy, Key::C),
        (Event::Cut, Key::X),
        (Event::Paste("private".into()), Key::V),
    ] {
        let mut host = recorder();
        host.get_by_label(NAME).click();
        host.run();
        assert_value(&host, PROMPT);
        host.event(event);
        host.run();
        assert_eq!(
            *host.state(),
            [ShortcutEvent::Recorded(KeyboardShortcut::new(
                Modifiers::COMMAND,
                key
            ))]
        );
        assert_value(&host, "Strg+K");
    }
}

#[test]
fn cancel_or_leaving_preserves_the_binding() {
    for key in [Key::Tab, Key::Escape, Key::Period] {
        let mut host = recorder();
        start(&mut host);
        if key == Key::Period {
            host.key_press_modifiers(Modifiers::COMMAND | Modifiers::MAC_CMD, key);
        } else {
            host.key_press(key);
        }
        host.run();
        assert_eq!(*host.state(), []);
        assert_value(&host, "Strg+K");
        assert_eq!(host.get_by_label(NAME).is_focused(), key != Key::Tab);
    }
    let mut host = recorder();
    start(&mut host);
    host.get_by_label("Weiter").click();
    host.run();
    assert_value(&host, "Strg+K");
    assert_eq!(*host.state(), []);
}

#[test]
fn plain_erasing_keys_clear_even_when_idle() {
    let mut host = recorder();
    for key in [Key::Delete, Key::Backspace] {
        start(&mut host);
        host.key_press(key);
        host.run();
        host.key_press(key);
        host.run();
    }
    assert_eq!(*host.state(), [ShortcutEvent::Cleared; 4]);
}

#[test]
fn window_blur_and_key_repeat_cannot_record_a_shortcut() {
    let mut host = recorder();
    host.key_down(Key::K);
    host.run();
    start(&mut host);
    host.key_down(Key::K);
    host.run();
    host.key_up(Key::K);
    host.run();
    assert_value(&host, PROMPT);
    host.input_mut().focused = false;
    host.step();
    host.input_mut().focused = true;
    host.run();
    host.key_press(Key::K);
    host.run();
    assert_value(&host, "Strg+K");
    assert_eq!(*host.state(), []);
}
