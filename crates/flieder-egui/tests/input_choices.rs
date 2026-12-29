//! Keyboard, pointer, role and bridge checks for non-text choices.

use egui::accesskit::{Role, Toggled};
use egui::{Event, Id, Key, Modifiers, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{self, Bridge, Choice, Choices};
use flieder_egui::{Action, Motion, appearance};

const ITEMS: [Choice<'static, u8>; 4] = [
    Choice::new(1, "Red"),
    Choice::new(2, "Indigo"),
    Choice::new(3, "Violet").disabled(),
    Choice::new(4, "Orange"),
];

fn options(ui: &mut Ui, current: &mut (Toggled, u8)) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::DarkContrast,
        Density::Touch,
        Motion::Reduced,
    );
    if let Some(next) = inputs::check(ui, Id::unique("all"), "Show all", current.0) {
        current.0 = Toggled::from(next);
    }
    if let Some(next) = Choices::new(Id::unique("colour"), "Colour", &ITEMS).radio(ui, current.1) {
        current.1 = next;
    }
    ui.add(Action::new(Id::unique("apply"), "Apply"));
}

#[test]
fn mixed_state_and_radio_group_use_one_stop_each() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(260.0, 720.0))
        .build_ui_state(options, (Toggled::Mixed, 2));
    host.key_press(Key::Tab);
    host.run();
    let check = host.get_by_role_and_label(Role::CheckBox, "Show all");
    assert_eq!(
        check.accesskit_node().toggled(),
        Some(Toggled::Mixed),
        "expose mixed"
    );
    assert!(
        check.is_focused() && check.rect().height() >= 48.0,
        "sized target"
    );
    host.key_press(Key::Space);
    host.run();
    assert_eq!(host.state().0, Toggled::True, "mixed becomes checked");
    host.key_press(Key::Tab);
    host.run();
    let group = host.get_by_role_and_label(Role::RadioGroup, "Colour");
    assert!(
        host.get_by_label("Indigo").is_focused(),
        "selected on entry"
    );
    assert_eq!(
        group.query_all_by_role(Role::RadioButton).count(),
        4,
        "all choices"
    );
    assert!(
        host.get_by_label("Violet").accesskit_node().is_disabled(),
        "disabled"
    );
    host.key_press(Key::ArrowDown);
    host.run();
    assert_eq!(
        host.state().1,
        4,
        "arrow selects and skips unavailable choice"
    );
    let last = host.get_by_label("Orange");
    assert!(
        last.is_focused() && last.accesskit_node().data().is_selected() == Some(true),
        "focus follows selection"
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label("Apply").is_focused(), "one stop");
    host.get_by_label("Red").click();
    host.run();
    assert_eq!(host.state().1, 1, "pointer selection");
}

fn dropdown(bridge: Bridge) -> Harness<'static, u8> {
    Harness::builder().build_ui_state(
        move |ui, selected: &mut u8| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Light, Density::Touch, Motion::Reduced);
            let choices = Choices::new(Id::unique("colour"), "Colour", &ITEMS).bridge(bridge);
            if let Some(next) = choices.combo(ui, *selected) {
                *selected = next;
            }
        },
        2,
    )
}

#[test]
fn opening_keys_preview_on_focus_and_escape_restores_the_original_choice() {
    for (modifiers, key) in [
        (Modifiers::NONE, Key::Space),
        (Modifiers::NONE, Key::Enter),
        (Modifiers::ALT, Key::ArrowDown),
    ] {
        let mut host = dropdown(Bridge::AtSpi);
        host.key_press(Key::Tab);
        host.run();
        let field = host.get_by_role_and_label(Role::ComboBox, "Colour");
        assert!(field.is_focused(), "combo focused");
        assert_eq!(
            field.accesskit_node().data().is_expanded(),
            Some(false),
            "closed"
        );
        assert_eq!(
            field.query_all_by_role(Role::MenuListOption).count(),
            1,
            "one Linux value"
        );
        host.key_press_modifiers(modifiers, key);
        host.run();
        assert_eq!(
            host.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true),
            "open via {key:?}"
        );
        assert_eq!(
            host.query_all_by_role(Role::MenuListOption).count(),
            0,
            "remove closed Linux value"
        );
        let list = host.get_by_role_and_label(Role::ListBox, "Colour");
        let current = list.get_by_role_and_label(Role::ListBoxOption, "Indigo");
        assert!(
            current.is_focused() && current.accesskit_node().data().is_selected() == Some(true),
            "active on open"
        );
        host.key_press(Key::ArrowDown);
        host.run();
        let next = host.get_by_role_and_label(Role::ListBoxOption, "Orange");
        assert!(
            next.is_focused() && next.accesskit_node().data().is_selected() == Some(true),
            "move preview"
        );
        assert_eq!(*host.state(), 2, "value unchanged");
        host.key_press(Key::Escape);
        host.run();
        assert_eq!(*host.state(), 2, "cancel");
        assert!(
            host.get_by_role(Role::ComboBox).is_focused(),
            "focus returns"
        );
    }
}

#[test]
fn disabled_options_are_visible_and_reflow_at_large_text_sizes() {
    let caption = "Erweiterte Anzeige der gemeinsam gespeicherten Tabellen und Berichte";
    let choices = [
        Choice::new(1, caption).disabled(),
        Choice::new(2, "Unavailable").disabled(),
    ];
    let host = Harness::builder()
        .with_size(egui::vec2(260.0, 1280.0))
        .with_pixels_per_point(1.5)
        .build_ui(|ui| {
            let _palette = appearance::brand(
                ui.style_mut(),
                Mode::LightContrast,
                Density::Touch,
                Motion::Reduced,
            );
            ui.style_mut().override_font_id = Some(egui::FontId::proportional(28.0));
            let event = Choices::new(Id::unique("options"), "Options", &choices).radio(ui, 1);
            assert_eq!(event, None, "disabled radios");
            let event = Choices::new(Id::unique("select"), "Select", &choices).combo(ui, 1);
            assert_eq!(event, None, "disabled field");
        });
    for role in [Role::RadioButton, Role::ComboBox] {
        let item = host.query_all_by_role(role).next();
        assert!(
            item.is_some_and(|node| node.accesskit_node().is_disabled()
                && node.rect().right() <= 260.0
                && node.rect().height() > 48.0),
            "fit {role:?}"
        );
    }
}

#[test]
fn tab_cancels_and_pointer_confirms_in_a_named_list() {
    let mut host = dropdown(Bridge::default());
    assert_eq!(
        host.query_by_role(Role::MenuListOption).is_some(),
        cfg!(target_os = "linux"),
        "bridge follows target"
    );
    host.get_by_role(Role::ComboBox).click();
    host.run();
    host.key_press(Key::ArrowDown);
    host.key_press(Key::Tab);
    host.run();
    assert_eq!(*host.state(), 2, "tab cancels");
    assert!(
        host.get_by_role(Role::ComboBox).is_focused(),
        "return after tab"
    );
    host.get_by_role(Role::ComboBox).click();
    host.run();
    host.get_by_role_and_label(Role::ListBoxOption, "Orange")
        .click();
    host.run();
    assert_eq!(*host.state(), 4, "pointer confirms");
    assert!(
        host.get_by_role(Role::ComboBox).is_focused(),
        "return after click"
    );
}

#[test]
fn type_ahead_enter_and_linux_child_identity() {
    for bridge in [Bridge::Native, Bridge::AtSpi] {
        let mut host = dropdown(bridge);
        let original = host
            .query_by_role(Role::MenuListOption)
            .map(|child| child.accesskit_node().id());
        assert_eq!(
            original.is_some(),
            bridge == Bridge::AtSpi,
            "only the Linux bridge"
        );
        host.get_by_role(Role::ComboBox).click();
        host.run();
        host.event(Event::Text("r".into()));
        host.run();
        assert!(
            host.get_by_role_and_label(Role::ListBoxOption, "Red")
                .is_focused(),
            "jump to match"
        );
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(*host.state(), 1, "commit choice");
        assert!(host.get_by_role(Role::ComboBox).is_focused(), "return");
        assert_eq!(
            host.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .value(),
            Some("Red"),
            "value"
        );
        if let Some(previous) = original {
            let child = host.get_by_role_and_label(Role::MenuListOption, "Red");
            assert_ne!(
                child.accesskit_node().id(),
                previous,
                "new choice gets a distinct id"
            );
            assert_eq!(
                child.accesskit_node().data().is_selected(),
                Some(true),
                "Linux selected child"
            );
        }
    }
}
