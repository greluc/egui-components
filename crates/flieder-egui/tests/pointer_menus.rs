//! Pointer opening, deliberate command choices and keyboard entry.

use egui::accesskit::{Action, ActionRequest, Role};
use egui::{Id, Key, Modifiers, PointerButton, TouchDeviceId, TouchId, TouchPhase, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::navigation::{Bar, Event, Item, MenuSpace};

#[derive(Default)]
struct Host {
    events: Vec<Event<u8>>,
    opener_clicks: usize,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let first = [Item::command(1, "Save"), Item::command(2, "Close")];
    let second = [Item::command(3, "Copy")];
    let titles = [
        Item::submenu(4, "File", &first),
        Item::submenu(5, "Edit", &second).access_key(Key::E),
    ];
    let space = MenuSpace {
        available: ui.available_size(),
        fixed_height: 0.0,
        content_height: 48.0,
    };
    let bar = Bar::new(Id::unique("commands"), "Commands", &titles).without_pointer_preselection();
    if let Some(event) = bar.responsive_menu_bar(ui, space) {
        host.events.push(event);
    }
    let opener = ui.button("Workspace");
    if opener.clicked() {
        host.opener_clicks += 1;
    }
    let context = Bar::new(Id::unique("context"), "Actions", &first).without_pointer_preselection();
    if let Some(event) = context.context_menu(ui, &opener) {
        host.events.push(event);
    }
}

fn window() -> Harness<'static, Host> {
    let mut host = Harness::new_ui_state(draw, Host::default());
    host.get_by_label("Workspace").focus();
    host.run();
    host
}

fn touch(host: &mut Harness<'_, Host>, label: &str, hold: bool) {
    let pos = host.get_by_label(label).rect().center();
    host.input_mut().events.push(egui::Event::PointerMoved(pos));
    for (phase, pressed) in [(TouchPhase::Start, true), (TouchPhase::End, false)] {
        host.input_mut().events.push(egui::Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        });
        host.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        if !pressed {
            host.input_mut().events.push(egui::Event::PointerGone);
        }
        host.step();
        if pressed && hold {
            let duration = host
                .ctx
                .options(|options| options.input_options.max_click_duration);
            let start = host.ctx.input(|input| input.time);
            host.input_mut().time = Some(duration.mul_add(2.0, start));
            host.step();
        }
    }
}

#[test]
fn enter_on_a_clicked_or_tapped_title_closes_without_dispatch() {
    for finger in [false, true] {
        let mut host = window();
        if finger {
            touch(&mut host, "File", false);
        } else {
            host.get_by_label("File").click();
        }
        host.run();
        assert!(
            host.get_by_role_and_label(Role::MenuItem, "File")
                .is_focused(),
            "touch = {finger}"
        );
        assert!(!host.get_by_label("Save").is_focused(), "no preselection");
        host.key_press(Key::Enter);
        host.run();
        assert!(host.query_by_role(Role::Menu).is_none(), "Enter dismisses");
        assert!(host.get_by_label("File").is_focused(), "title keeps focus");
        assert_eq!(host.state().events, [], "no activation");
    }
}

#[test]
fn a_pointed_context_waits_for_a_command_without_activating_its_opener() {
    let mut host = window();
    host.get_by_label("Workspace").click_secondary();
    host.run();
    assert!(
        host.get_by_role(Role::Menu).is_focused(),
        "menu receives focus"
    );
    assert!(
        !host.get_by_label("Save").is_focused(),
        "first command is idle"
    );
    host.key_press(Key::Enter);
    host.run();
    assert!(
        host.get_by_role(Role::Menu).is_focused(),
        "Enter leaves it open"
    );
    assert_eq!(host.state().opener_clicks, 0, "opener stays idle");
    assert_eq!(host.state().events, [], "no activation");
    host.key_press(Key::Escape);
    host.run();
    assert!(host.query_by_role(Role::Menu).is_none(), "Escape dismisses");
    assert!(
        host.get_by_label("Workspace").is_focused(),
        "return to opener"
    );
}

#[test]
fn arrows_and_direct_clicks_choose_once_after_pointer_opening() {
    for context in [false, true] {
        for (key, label, command) in [
            (Some(Key::ArrowDown), "Save", 1),
            (Some(Key::ArrowUp), "Close", 2),
            (None, "Close", 2),
        ] {
            let mut host = window();
            if context {
                host.get_by_label("Workspace").click_secondary();
            } else {
                host.get_by_label("File").click();
            }
            host.run();
            if let Some(key) = key {
                host.key_press(key);
                host.run();
                assert!(
                    host.get_by_label(label).is_focused(),
                    "first deliberate choice"
                );
                assert_eq!(host.state().events, [], "arrow only moves focus");
                host.key_press(Key::Enter);
            } else {
                host.get_by_label(label).click();
            }
            host.run();
            assert_eq!(
                host.state().events,
                [Event::Activate(command)],
                "exactly one event"
            );
            assert_eq!(host.state().opener_clicks, 0, "no click beneath menu");
            assert!(
                host.query_by_role(Role::Menu).is_none(),
                "dismiss after choice"
            );
        }
    }
}

#[test]
fn hovering_another_title_keeps_focus_out_of_the_commands() {
    let mut host = window();
    host.get_by_label("File").click();
    host.run();
    host.get_by_label("Edit").hover();
    host.run();
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "Edit")
            .is_focused(),
        "hover switches titles"
    );
    assert!(
        !host.get_by_label("Copy").is_focused(),
        "hover leaves commands unselected"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_label("Edit").is_focused(),
        "Escape returns to the new title"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_label("Workspace").is_focused(),
        "back to previous control"
    );
    assert_eq!(host.state().events, [], "no dispatch");
}

#[test]
fn keyboard_opening_still_selects_a_command() {
    for (modifiers, key) in [
        (Modifiers::NONE, Key::F10),
        (Modifiers::NONE, Key::AltLeft),
        (Modifiers::ALT, Key::E),
        (Modifiers::NONE, Key::Menu),
        (Modifiers::SHIFT, Key::F10),
    ] {
        let mut host = window();
        host.key_press_modifiers(modifiers, key);
        if modifiers.is_none() && matches!(key, Key::F10 | Key::AltLeft) {
            host.run();
            assert!(host.get_by_label("File").is_focused(), "keyboard entry");
            host.key_press(Key::Enter);
        }
        host.run();
        let label = if key == Key::E { "Copy" } else { "Save" };
        assert!(host.get_by_label(label).is_focused(), "{key:?}");
    }
}

#[test]
fn long_touch_opens_the_context_without_selecting_or_clicking() {
    let mut host = window();
    touch(&mut host, "Workspace", true);
    host.run();
    assert!(
        host.get_by_role(Role::Menu).is_focused(),
        "long press opens on the menu"
    );
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().events, [], "Enter waits for navigation");
    assert_eq!(host.state().opener_clicks, 0, "no tap on the opener");
    touch(&mut host, "Close", false);
    host.run();
    assert_eq!(
        host.state().events,
        [Event::Activate(2)],
        "tap chooses once"
    );
}

#[test]
fn assistive_opening_focuses_the_first_command() {
    let mut host = window();
    let (target_node, target_tree) = host.get_by_label("Workspace").accesskit_node().locate();
    host.event(egui::Event::AccessKitActionRequest(ActionRequest {
        target_node,
        target_tree,
        action: Action::ShowContextMenu,
        data: None,
    }));
    host.run();
    assert!(host.get_by_label("Save").is_focused(), "assistive entry");
    assert_eq!(host.state().events, [], "no dispatch on opening");
}
