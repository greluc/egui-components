//! Disabled menu commands can explain an obstacle without dispatching it.

use egui::accesskit::{Action, Role};
use egui::{Id, Key, Modifiers, Rect, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item, MenuSpace};
use flieder_egui::{Density, Motion, appearance};

const REASON: &str = "Die Datei ist schreibgeschützt. Wählen Sie eine andere Datei.";
const SAVE: &str = "Speichern";

struct Host {
    mode: Mode,
    focus_disabled: bool,
    reason: Option<&'static str>,
    events: Vec<Event<u8>>,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), host.mode, Density::Touch, Motion::Reduced);
    let save = Item::command(2, SAVE).access_key(Key::S).shortcut("Strg+S");
    let commands = [
        Item::command(1, "Öffnen"),
        host.reason.map_or_else(
            || save.disabled(),
            |reason| save.disabled_with_reason(reason),
        ),
        Item::command(3, "Schließen"),
    ];
    let titles = [Item::submenu(0, "Datei", &commands)];
    let mut bar = Bar::new(Id::unique("commands"), "Menü", &titles);
    if host.focus_disabled {
        bar = bar.focus_disabled();
    }
    let space = MenuSpace {
        available: ui.available_size(),
        fixed_height: 0.0,
        content_height: 48.0,
    };
    if let Some(event) = bar.responsive_menu_bar(ui, space) {
        host.events.push(event);
    }
}

fn open(mode: Mode, focus_disabled: bool, reason: Option<&'static str>) -> Harness<'static, Host> {
    let state = Host {
        mode,
        focus_disabled,
        reason,
        events: Vec::new(),
    };
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(draw, state);
    host.key_press(Key::F10);
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    assert!(host.get_by_label("Öffnen").is_focused(), "first command");
    host
}

fn assert_blocked(host: &Harness<'_, Host>, source: &str) {
    assert!(host.state().events.is_empty(), "no dispatch from {source}");
    let menu = host.get_by_role_and_label(Role::Menu, "Datei");
    let save = menu.get_by_role_and_label(Role::MenuItem, SAVE);
    assert!(save.is_focused(), "focus stays on Save after {source}");
    let node = save.accesskit_node();
    let data = node.data();
    assert!(data.is_disabled(), "disabled state after {source}");
    assert!(
        data.supports_action(Action::Focus),
        "focusable after {source}"
    );
    assert!(
        !data.supports_action(Action::Click),
        "no click after {source}"
    );
    assert_eq!(
        node.description().as_deref(),
        host.state().reason,
        "reason after {source}"
    );
    assert_eq!(
        data.keyboard_shortcut(),
        Some("Strg+S"),
        "shortcut after {source}"
    );
}

#[test]
fn arrows_skip_disabled_commands_by_default() {
    let mut host = open(Mode::Light, false, Some(REASON));
    host.key_press(Key::ArrowDown);
    host.run();
    assert!(host.get_by_label("Schließen").is_focused(), "skip down");
    host.key_press(Key::ArrowUp);
    host.run();
    assert!(host.get_by_label("Öffnen").is_focused(), "skip up");
    assert!(host.state().events.is_empty(), "arrows only move focus");
}

#[test]
fn optional_focus_never_enables_a_disabled_command() {
    for reason in [None, Some(REASON)] {
        let mut host = open(Mode::Dark, true, reason);
        host.key_press(Key::ArrowDown);
        host.run();
        assert_blocked(&host, "down");
        for (modifiers, key) in [
            (Modifiers::NONE, Key::Enter),
            (Modifiers::NONE, Key::Space),
            (Modifiers::NONE, Key::S),
            (Modifiers::ALT, Key::S),
        ] {
            host.key_press_modifiers(modifiers, key);
            host.run();
            assert_blocked(&host, key.name());
        }
        host.get_by_label(SAVE).click_accesskit();
        host.run();
        assert_blocked(&host, "assistive click");
        host.get_by_label(SAVE).click();
        host.run();
        assert_blocked(&host, "pointer");
        host.key_press(Key::ArrowDown);
        host.run();
        assert!(host.get_by_label("Schließen").is_focused(), "move on");
        host.key_press(Key::ArrowUp);
        host.run();
        assert_blocked(&host, "up");
        host.key_press(Key::ArrowUp);
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().events,
            [Event::Activate(1)],
            "Open still works"
        );
    }
}

#[test]
fn opening_upwards_and_entering_submenus_include_disabled_commands() {
    let mut host = Harness::new_ui_state(
        |ui, events: &mut Vec<Event<u8>>| {
            let nested = [
                Item::check(4, "Automatic", false).disabled(),
                Item::radio(5, "Draft", true).disabled(),
            ];
            let commands = [
                Item::submenu(1, "Options", &nested),
                Item::command(2, "Save").disabled(),
            ];
            let titles = [Item::submenu(0, "File", &commands)];
            let space = MenuSpace {
                available: ui.available_size(),
                fixed_height: 0.0,
                content_height: 48.0,
            };
            events.extend(
                Bar::new(Id::unique("nested"), "Commands", &titles)
                    .focus_disabled()
                    .responsive_menu_bar(ui, space),
            );
        },
        Vec::new(),
    );
    for (key, label) in [
        (Key::F10, "File"),
        (Key::ArrowUp, "Save"),
        (Key::ArrowDown, "Options"),
        (Key::ArrowRight, "Automatic"),
        (Key::End, "Draft"),
        (Key::Enter, "Draft"),
        (Key::Home, "Automatic"),
        (Key::Space, "Automatic"),
        (Key::Escape, "Options"),
    ] {
        host.key_press(key);
        host.run();
        assert!(
            host.get_by_label(label).is_focused(),
            "{label} after {key:?}"
        );
        assert!(host.state().is_empty(), "no dispatch after {key:?}");
    }
}

#[test]
fn wrapped_reason_is_painted_inside_the_disabled_row() {
    for mode in Mode::ALL {
        let mut host = open(mode, true, Some(REASON));
        host.get_by_label(SAVE).focus();
        host.run();
        assert_blocked(&host, "assistive focus");
        let row = host.get_by_label(SAVE).rect();
        for label in [SAVE, "Strg+S", REASON] {
            assert!(
                host.output().shapes.iter().any(|clip| {
                    let Shape::Text(text) = &clip.shape else {
                        return false;
                    };
                    let bounds = Rect::from_min_size(text.pos, text.galley.size());
                    text.galley.text() == label
                        && !text.galley.elided
                        && row.contains_rect(bounds)
                        && clip.clip_rect.contains_rect(bounds)
                }),
                "visible {label} in {mode:?}"
            );
        }
    }
}
