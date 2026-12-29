//! A binding belongs to a single focused press and release.

use egui::{Event, Id, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::inputs::{CapturedKey, EscapeKey, ShortcutEvent, ShortcutField};

#[derive(Default)]
struct Host {
    keys: Vec<ShortcutEvent<CapturedKey, Key>>,
    disabled: bool,
    replacement: bool,
    cancel: bool,
}

fn field() -> Harness<'static, Host> {
    Harness::new_ui_state(
        |ui, host: &mut Host| {
            let escape = if host.cancel {
                EscapeKey::Cancel
            } else {
                EscapeKey::Capture
            };
            ui.add_enabled_ui(!host.disabled, |ui| {
                let field =
                    ShortcutField::new(Id::unique(host.replacement), "Binding", "Listening");
                host.keys
                    .extend(field.show_on_release(ui, "None", escape, |key| {
                        if key.logical == Key::F9 {
                            Err(key.logical)
                        } else {
                            Ok(key)
                        }
                    }));
            });
            let _next = ui.button("Next");
            assert!(
                !ui.input(|i| i.key_pressed(Key::Enter)),
                "no default action"
            );
        },
        Host::default(),
    )
}

const fn key(logical: Key, pressed: bool, repeat: bool) -> Event {
    Event::Key {
        key: logical,
        physical_key: Some(Key::Z),
        pressed,
        repeat,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn matching_release_only() {
    for logical in [
        Key::F8,
        Key::Enter,
        Key::Space,
        Key::ArrowRight,
        Key::Escape,
        Key::Y,
        Key::F9,
    ] {
        let mut host = field();
        host.key_press(Key::Tab);
        host.run();
        host.key_press(Key::Enter);
        host.run();
        host.event(key(logical, true, false));
        host.event(key(logical, true, true));
        host.event(Event::Key {
            key: Key::X,
            physical_key: Some(Key::X),
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        host.run();
        assert!(host.state().keys.is_empty(), "no key down");
        assert!(host.get_by_label("Binding").is_focused(), "retains focus");
        host.event(key(logical, false, false));
        host.event(key(logical, false, false));
        host.run();
        let event = if logical == Key::F9 {
            ShortcutEvent::Rejected(logical)
        } else {
            ShortcutEvent::Recorded(CapturedKey {
                logical,
                physical: Some(Key::Z),
                modifiers: Modifiers::NONE,
            })
        };
        assert_eq!(host.state().keys, [event], "one assignment for {logical:?}");
    }
}

#[test]
fn cancellation_discards_pending_presses() {
    for case in 0..6 {
        let mut host = field();
        host.state_mut().cancel = true;
        host.get_by_label("Binding").click();
        host.run();
        host.event(key(Key::F8, true, false));
        host.run();
        match case {
            0 => host.key_press(Key::Tab),
            1 => host.key_press(Key::Escape),
            2 => host.get_by_label("Binding").click(),
            3 => host.state_mut().disabled = true,
            4 => host.state_mut().replacement = true,
            _ => host.get_by_label("Next").click(),
        }
        host.run();
        host.state_mut().disabled = false;
        host.event(key(Key::F8, false, false));
        host.run();
        assert!(host.state().keys.is_empty(), "discard case {case}");
    }
}

#[test]
fn assistive_activation_and_a_logical_only_key() {
    let mut host = field();
    host.get_by_label("Binding").click_accesskit();
    host.run();
    host.key_down(Key::F8);
    host.run();
    assert!(host.state().keys.is_empty(), "hold");
    host.key_up(Key::F8);
    host.run();
    assert!(
        matches!(
            host.state().keys.as_slice(),
            [ShortcutEvent::Recorded(CapturedKey {
                logical: Key::F8,
                ..
            })]
        ),
        "one release"
    );
}
