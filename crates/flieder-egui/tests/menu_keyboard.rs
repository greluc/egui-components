//! Keyboard entry, traversal and focus restoration through the public menu bar.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::navigation::{Bar, Item, MenuSpace};

fn host() -> Harness<'static, String> {
    let mut host = Harness::builder()
        .with_size(egui::vec2(260.0, 200.0))
        .build_ui_state(draw, String::new());
    host.get_by_role(Role::TextInput).focus();
    host.run();
    assert!(host.get_by_role(Role::TextInput).is_focused(), "editor");
    host
}

fn draw(ui: &mut Ui, text: &mut String) {
    let label = ui.label("Name");
    ui.text_edit_singleline(text).labelled_by(label.id);
    let actions = [Item::command(1, "Save")];
    let menus = [
        Item::submenu(2, "File", &actions),
        Item::submenu(3, "Edit", &actions),
        Item::submenu(4, "Tools", &actions),
        Item::submenu(5, "Window", &actions),
        Item::submenu(6, "Help", &actions).access_key(Key::H),
    ];
    let space = MenuSpace {
        available: ui.available_size(),
        fixed_height: 68.0,
        content_height: 48.0,
    };
    let event = Bar::new(Id::unique("menu"), "Commands", &menus).responsive_menu_bar(ui, space);
    assert!(event.is_none(), "no command expected");
    let _next = ui.button("Workspace");
}

#[test]
fn one_tab_stop_in_each_direction_even_after_moving_to_another_title() {
    let mut host = host();
    for (modifiers, next) in [
        (Modifiers::NONE, Role::Button),
        (Modifiers::SHIFT, Role::TextInput),
    ] {
        host.key_press_modifiers(modifiers, Key::Tab);
        host.run();
        assert!(host.get_by_label("File").is_focused(), "enter bar");
        host.key_press(Key::ArrowRight);
        host.run();
        assert!(host.get_by_label("Edit").is_focused(), "roving focus");
        host.key_press_modifiers(modifiers, Key::Tab);
        host.run();
        assert!(host.get_by_role(next).is_focused(), "exit towards {next:?}");
    }
}

#[test]
fn leaving_the_bar_returns_to_the_editor_after_scrolling_and_resizing() {
    for entry in [Some(Key::F10), Some(Key::AltLeft), Some(Key::H), None] {
        let mut host = host();
        match entry {
            Some(Key::H) => host.key_press_modifiers(Modifiers::ALT, Key::H),
            None => host.get_by_label("File").click(),
            Some(key) => {
                host.key_press(key);
                host.run();
                host.key_press(Key::ArrowLeft);
                host.run();
                host.key_press(Key::ArrowDown);
            }
        }
        host.run();
        assert!(host.get_by_label("Save").is_focused(), "{entry:?} opened");
        if entry.is_none() {
            host.key_press(Key::ArrowLeft);
            host.run();
        }
        host.set_size(egui::vec2(192.0, 200.0));
        host.run();
        assert!(
            host.get_by_role_and_label(Role::MenuItem, "Help")
                .rect()
                .right()
                <= 192.0,
            "title in view"
        );
        host.key_press(Key::Escape);
        host.run();
        assert!(host.get_by_label("Help").is_focused(), "back to title");
        host.key_press(Key::Escape);
        host.run();
        assert!(
            host.get_by_role(Role::TextInput).is_focused(),
            "return after {entry:?}"
        );
    }
}

const fn key_with_alt(key: Key, repeat: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers: Modifiers::ALT,
    }
}

#[test]
fn only_an_uninterrupted_left_alt_press_and_release_toggles_the_bar() {
    let mut host = host();
    host.key_press(Key::AltRight);
    host.run();
    assert!(host.get_by_role(Role::TextInput).is_focused(), "right Alt");
    host.key_press_modifiers(Modifiers::CTRL | Modifiers::ALT, Key::AltRight);
    host.run();
    assert!(host.get_by_role(Role::TextInput).is_focused(), "AltGr");
    host.event(Event::ModifiersChanged(Modifiers::ALT));
    host.step();
    host.event(Event::ModifiersChanged(Modifiers::NONE));
    host.run();
    assert!(
        host.get_by_role(Role::TextInput).is_focused(),
        "modifier alone"
    );
    for extra in [
        Modifiers::SHIFT,
        Modifiers::CTRL,
        Modifiers::COMMAND,
        Modifiers::MAC_CMD,
    ] {
        host.key_down_modifiers(Modifiers::ALT | extra, Key::AltLeft);
        host.run();
        host.key_up(Key::AltLeft);
        host.run();
        assert!(host.get_by_role(Role::TextInput).is_focused(), "{extra:?}");
    }
    host.key_down_modifiers(Modifiers::ALT, Key::AltLeft);
    host.run();
    assert!(host.get_by_role(Role::TextInput).is_focused(), "still held");
    host.key_up(Key::AltLeft);
    host.run();
    assert!(host.get_by_label("File").is_focused(), "left Alt");
    host.key_press(Key::AltLeft);
    host.run();
    assert!(host.get_by_role(Role::TextInput).is_focused(), "toggle off");
}

#[test]
fn interrupted_alt_stays_cancelled_across_frames() {
    for interruption in [
        key_with_alt(Key::AltLeft, true),
        Event::ModifiersChanged(Modifiers::ALT | Modifiers::SHIFT),
        Event::ModifiersChanged(Modifiers::ALT | Modifiers::CTRL),
        Event::Text("x".into()),
        Event::Paste("y".into()),
        Event::MouseWheel {
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 12.0),
            modifiers: Modifiers::ALT,
        },
        Event::PointerButton {
            pos: egui::pos2(1.0, 1.0),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::ALT,
        },
        Event::WindowFocused(false),
        key_with_alt(Key::A, false),
    ] {
        let mut host = host();
        host.key_down_modifiers(Modifiers::ALT, Key::AltLeft);
        host.run();
        let reason = format!("{interruption:?}");
        host.event_modifiers(interruption, Modifiers::ALT);
        host.run();
        host.step();
        host.key_up(Key::AltLeft);
        host.run();
        assert!(
            !host.get_by_label("File").is_focused(),
            "interrupted by {reason}"
        );
    }
}

#[test]
fn additional_modifiers_on_release_or_access_key_keep_the_editor_active() {
    let mut host = host();
    for extra in [Modifiers::SHIFT, Modifiers::CTRL, Modifiers::MAC_CMD] {
        host.key_down_modifiers(Modifiers::ALT, Key::AltLeft);
        host.run();
        host.key_up_modifiers(extra, Key::AltLeft);
        host.run();
        assert!(
            host.get_by_role(Role::TextInput).is_focused(),
            "release with {extra:?}"
        );
        host.key_press_modifiers(Modifiers::ALT | extra, Key::H);
        host.run();
        assert!(
            host.query_by_role(Role::Menu).is_none(),
            "access with {extra:?}"
        );
    }
}

#[test]
fn access_key_opens_once_and_survives_alt_release() {
    let mut host = host();
    host.key_down_modifiers(Modifiers::ALT, Key::AltLeft);
    host.run();
    host.key_press_modifiers(Modifiers::ALT, Key::H);
    host.run();
    assert!(host.get_by_label("Save").is_focused(), "access key");
    host.key_up(Key::AltLeft);
    host.run();
    assert!(host.get_by_label("Save").is_focused(), "no second toggle");
}
