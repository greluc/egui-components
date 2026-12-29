//! Grouped choices and commands with independent keyboard targets.
use egui::{Id, Key, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::{
    Action,
    inputs::{Choice, Choices},
    navigation::{Bar, Item},
    responsive,
    symbol::Glyph,
};
#[test]
fn separate_picker_action_never_replaces_the_selection() {
    let mut host = Harness::builder().build_ui_state(
        |ui, open: &mut bool| {
            let items = [
                Choice::new(1, "One").heading("Found"),
                Choice::new(2, "Two").heading("Recent"),
            ];
            let result = Choices::new(Id::unique("files"), "Files", &items).combo_with_action(
                ui,
                Some(1),
                "Empty",
                "Browse",
            );
            *open |= result.action;
            assert_eq!(result.list.confirmed, None, "not a value");
        },
        false,
    );
    host.get_by_label("Browse").click_accesskit();
    host.run();
    assert!(*host.state(), "action");
    host.get_by_role(Role::ComboBox).click();
    host.run();
    assert!(host.query_by_label("Recent").is_some(), "group heading");
}
#[test]
fn tabs_leave_room_for_an_adjacent_command() {
    let mut host = Harness::builder()
        .with_size(vec2(300.0, 170.0))
        .build_ui_state(
            |ui, state: &mut bool| {
                let items = [
                    Item::tab(1, "Long first tab"),
                    Item::tab(2, "Long second tab"),
                ];
                let button = Action::toolbar(Id::unique("erase"), "Remove");
                let result = Bar::new(Id::unique("views"), "Views", &items).panel_tabs_with(
                    ui,
                    2,
                    button.width(ui),
                    |ui| ui.add(button).clicked(),
                );
                *state |= result.1;
                assert!(
                    responsive::scroll_space(ui).x <= ui.available_width(),
                    "reserve scroll bars"
                );
            },
            false,
        );
    host.get_by_label("Remove").click();
    host.run();
    assert!(*host.state(), "independent");
}
#[test]
fn named_links_and_symbols_have_distinct_hits() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut bool| {
            let response = Action::link(Id::unique("help"), "Help").accessible_name("Full help");
            *state |= ui.add(response).clicked();
            assert!(
                Glyph::Search.show(ui, Id::unique("search"), "Find").is_ok(),
                "translated"
            );
        },
        false,
    );
    host.get_by_role_and_label(Role::Link, "Full help").focus();
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert!(*host.state(), "link");
    assert!(host.get_by_label("Find").rect().is_positive(), "glyph");
}
