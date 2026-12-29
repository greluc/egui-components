//! Keyboard, pointer, touch geometry and accessibility of shared navigation.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{self, Bar, Event, Item};
use flieder_egui::{Density, Motion, appearance};

struct Host {
    width: f32,
    selected: u8,
    events: Vec<Event<u8>>,
}

impl Host {
    const fn new(width: f32) -> Self {
        Self {
            width,
            selected: 1,
            events: Vec::new(),
        }
    }

    fn record(&mut self, event: Option<Event<u8>>) {
        if let Some(event) = event {
            if let Event::Select(next) = event {
                self.selected = next;
            }
            self.events.push(event);
        }
    }
}

fn tabs(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    ui.set_width(host.width);
    let panel = [Item::command(6, "Move")];
    let entries = [
        Item::tab(1, "First"),
        Item::tab(2, "Second").disabled(),
        Item::tab(3, "Third"),
        Item::tab(4, "Fourth"),
        Item::submenu(5, "Panel", &panel),
    ];
    let event = Bar::new(Id::unique("tabs"), "Views", &entries).tabs(ui, host.selected);
    host.record(event);
    navigation::tab_panel(ui, Id::unique("panel"), "Task", |ui| {
        ui.button("Next").on_hover_text("Continue");
    });
}

#[test]
fn arrows_select_and_tab_enters_the_panel() {
    let mut host = Harness::new_ui_state(tabs, Host::new(700.0));
    let group = host.get_by_role_and_label(Role::TabList, "Views");
    group.get_by_role_and_label(Role::Tab, "First").focus();
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    let selected = host.get_by_role_and_label(Role::Tab, "Third");
    assert!(
        selected.is_focused(),
        "the next available tab receives focus"
    );
    assert_eq!(
        selected.accesskit_node().is_selected(),
        Some(true),
        "selection follows focus"
    );
    assert_eq!(
        host.state().events,
        [Event::Select(3)],
        "one selection per key"
    );
    host.key_press(Key::Tab);
    host.run();
    let panel = host.get_by_role_and_label(Role::TabPanel, "Task");
    assert!(
        panel.get_by_label("Next").is_focused(),
        "one tab stop for the strip"
    );
}

#[test]
fn narrow_strip_exposes_every_entry_and_restores_logical_focus() {
    for scale in [1.0, 1.5, 2.0] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(800.0, 440.0))
            .with_pixels_per_point(scale)
            .build_ui_state(tabs, Host::new(700.0));
        host.get_by_label("Third").click();
        host.run();
        let id = host.get_by_label("Third").accesskit_node().id();
        host.state_mut().width = 95.75;
        host.run();
        let trigger = host.get_by_role_and_label(Role::Button, "Views");
        assert!(trigger.is_focused(), "focus follows the current task");
        assert!(
            trigger.rect().width() <= 96.0 && trigger.rect().height() >= 48.0,
            "one full target"
        );
        assert_eq!(
            trigger.value().as_deref(),
            Some("Third"),
            "current tab is named"
        );
        host.key_press(Key::Enter);
        host.run();
        let list = host.get_by_role_and_label(Role::Menu, "Views");
        let mut bottom = None;
        for label in ["First", "Second", "Third", "Fourth", "Panel"] {
            let item = list.get_by_label(label);
            let rect = item.rect();
            assert!(
                rect.height() >= 48.0 && rect.width() >= 48.0,
                "target for {label}"
            );
            if let Some(y) = bottom {
                assert!(rect.top() - y >= 12.0, "gap at {label}");
            }
            bottom = Some(rect.bottom());
        }
        let current = list.get_by_role_and_label(Role::MenuItemRadio, "Third");
        assert!(current.is_focused(), "overflow starts at selected tab");
        host.key_press(Key::Escape);
        host.run();
        host.state_mut().width = 700.0;
        host.run();
        let restored = host.get_by_role_and_label(Role::Tab, "Third");
        assert!(restored.is_focused(), "focused tab is restored");
        assert_eq!(restored.accesskit_node().id(), id, "same identity");
        assert_eq!(
            host.state().events,
            [Event::Select(3)],
            "no command on reflow"
        );
    }
}

fn menu_bar(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Light, Density::Touch, Motion::Reduced);
    let recent = [Item::command(7, "Recent document")];
    let entries = [
        Item::command(2, "Unavailable").disabled(),
        Item::submenu(3, "Recent", &recent),
        Item::check(4, "Autosave", true)
            .shortcut("Ctrl+S")
            .access_key(Key::A),
        Item::radio(5, "Draft", false).group_start(),
    ];
    let menus = [Item::submenu(1, "File", &entries).access_key(Key::F)];
    let event = Bar::new(Id::unique("menubar"), "Commands", &menus).menu_bar(ui);
    host.record(event);
    ui.button("Workspace").on_hover_text("Workspace");
}

#[test]
fn menus_open_and_escape_one_level_at_a_time() {
    let mut host = Harness::new_ui_state(menu_bar, Host::new(700.0));
    host.get_by_label("Workspace").focus();
    host.run();
    host.key_press(Key::F10);
    host.run();
    let bar = host.get_by_role_and_label(Role::MenuBar, "Commands");
    assert!(
        bar.get_by_role_and_label(Role::MenuItem, "File")
            .is_focused(),
        "F10 enters the bar"
    );
    host.key_press(Key::ArrowDown);
    host.run();
    let list = host.get_by_role_and_label(Role::Menu, "File");
    let checked = list.get_by_role_and_label(Role::MenuItemCheckBox, "Autosave");
    assert_eq!(
        checked.accesskit_node().data().keyboard_shortcut(),
        Some("Ctrl+S"),
        "shortcut in tree"
    );
    assert_eq!(
        checked.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "checked state"
    );
    assert!(
        list.get_by_role_and_label(Role::MenuItem, "Recent")
            .is_focused(),
        "skip disabled commands"
    );
    assert!(
        list.get_by_role_and_label(Role::MenuItemRadio, "Draft")
            .accesskit_node()
            .toggled()
            .is_some(),
        "radio state"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "Recent document")
            .is_focused(),
        "open child"
    );
    for parent in ["Recent", "File", "Workspace"] {
        host.key_press(Key::Escape);
        host.run();
        assert!(host.get_by_label(parent).is_focused(), "back to {parent}");
    }
    assert!(
        host.state().events.is_empty(),
        "navigation alone does not dispatch"
    );
}

fn context(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::DarkContrast,
        Density::Touch,
        Motion::Reduced,
    );
    let response = ui.button("Document");
    let items = [
        Item::command(1, "Save").shortcut("Ctrl+S"),
        Item::command(2, "Move"),
    ];
    host.record(
        Bar::new(Id::unique("context"), "Document actions", &items).context_menu(ui, &response),
    );
}

#[test]
fn the_context_menu_returns_focus_to_the_invoking_control() {
    use egui::Modifiers;
    let mut host = Harness::new_ui_state(context, Host::new(400.0));
    let opener = host.get_by_label("Document");
    assert!(
        opener
            .accesskit_node()
            .data()
            .supports_action(egui::accesskit::Action::ShowContextMenu),
        "advertise context menu"
    );
    opener.focus();
    host.run();
    host.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    host.run();
    let menu = host.get_by_role_and_label(Role::Menu, "Document actions");
    assert!(
        menu.get_by_label("Save").is_focused(),
        "start at first command"
    );
    host.key_press(Key::ArrowDown);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().events, [Event::Activate(2)], "one command");
    assert!(host.get_by_label("Document").is_focused(), "restore opener");
    host.get_by_label("Document").click_secondary();
    host.run();
    assert!(host.get_by_label("Save").is_focused(), "secondary click");
    host.key_press(Key::Escape);
    host.run();
    host.key_press(Key::Menu);
    host.run();
    host.get_by_label("Save").click_accesskit();
    host.run();
    assert_eq!(
        host.state().events,
        [Event::Activate(2), Event::Activate(1)],
        "Menu key and accessibility click"
    );
}

fn toolbar(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::LightContrast,
        Density::Touch,
        Motion::Reduced,
    );
    ui.set_width(host.width);
    let entries = [
        Item::command(1, "Save"),
        Item::check(2, "Expand", true).group_start(),
    ];
    host.record(Bar::new(Id::unique("tools"), "Tools", &entries).toolbar(ui));
    ui.button("Done").on_hover_text("Done");
}

#[test]
fn toolbar_is_one_region_with_keyboard_and_overflow_access() {
    let mut host = Harness::new_ui_state(toolbar, Host::new(700.0));
    host.key_press(Key::F6);
    host.run();
    let group = host.get_by_role_and_label(Role::Toolbar, "Tools");
    let save = group.get_by_role_and_label(Role::Button, "Save");
    assert!(save.is_focused(), "F6 reaches the toolbar");
    let toggle = group.get_by_role_and_label(Role::Button, "Expand");
    assert!(
        toggle.rect().left() - save.rect().right() >= 12.0,
        "group separator stays in the clear gap"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    host.state_mut().width = 96.0;
    host.run();
    host.get_by_role_and_label(Role::Button, "Tools").click();
    host.run();
    host.get_by_role_and_label(Role::MenuItem, "Save").click();
    host.run();
    assert_eq!(
        host.state().events,
        [Event::Activate(2), Event::Activate(1)],
        "same command keys in both presentations"
    );
}

#[test]
fn alt_and_access_keys_activate_one_command_and_return_to_work() {
    let mut host = Harness::new_ui_state(menu_bar, Host::new(700.0));
    host.get_by_label("Workspace").focus();
    host.run();
    host.key_press(Key::AltLeft);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "File")
            .is_focused(),
        "Alt enters the menu bar"
    );
    host.key_press(Key::F);
    host.run();
    assert!(
        host.output().shapes.iter().any(
            |clip| matches!(&clip.shape, egui::Shape::Text(text) if text.galley.text() == "Ctrl+S")
        ),
        "visible command shortcut"
    );
    host.key_press(Key::A);
    host.run();
    assert_eq!(
        host.state().events,
        [Event::Activate(4)],
        "mnemonic submits only its own command"
    );
    assert!(
        host.get_by_label("Workspace").is_focused(),
        "invoking region restored after command"
    );
}

#[test]
fn overflow_submenus_remain_reachable_with_short_viewports() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(tabs, Host::new(96.0));
    host.get_by_role_and_label(Role::Button, "Views").click();
    host.run();
    host.key_press(Key::End);
    host.run();
    let panel = host.get_by_role_and_label(Role::MenuItem, "Panel");
    assert!(
        panel.is_focused() && panel.rect().bottom() <= 300.0,
        "last menu entry is visible"
    );
    host.key_press(Key::Enter);
    host.run();
    host.get_by_label("Move").click();
    host.run();
    assert_eq!(
        host.state().events,
        [Event::Activate(6)],
        "command in submenu"
    );
    assert_eq!(host.state().selected, 1, "preserve selected task");
    host.get_by_role_and_label(Role::Button, "Views").click();
    host.run();
    host.get_by_role_and_label(Role::MenuItemRadio, "Fourth")
        .click_accesskit();
    host.run();
    assert_eq!(host.state().selected, 4, "choose directly in the overflow");
    host.set_size(egui::vec2(800.0, 440.0));
    host.state_mut().width = 700.0;
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Tab, "Fourth").is_focused(),
        "wide focus follows the selected tab"
    );
}

#[test]
fn document_close_is_a_separate_target_with_a_delete_alternative() {
    let mut host = Harness::new_ui_state(
        |ui, state: &mut Host| {
            let _palette = appearance::brand(
                ui.style_mut(),
                Mode::DarkContrast,
                Density::Touch,
                Motion::Reduced,
            );
            ui.set_width(state.width);
            let entries = [
                Item::document(1, "Notes", "Close notes"),
                Item::tab(2, "Welcome"),
            ];
            state.record(
                Bar::new(Id::unique("documents"), "Documents", &entries).tabs(ui, state.selected),
            );
        },
        Host::new(700.0),
    );
    let tab = host.get_by_role_and_label(Role::Tab, "Notes");
    let close = host.get_by_role_and_label(Role::Button, "Close notes");
    assert!(
        close.rect().width() >= 48.0 && close.rect().left() - tab.rect().right() >= 12.0,
        "independent touch target"
    );
    tab.focus();
    host.run();
    host.key_press(Key::Delete);
    host.run();
    host.state_mut().width = 96.0;
    host.run();
    host.get_by_role_and_label(Role::Button, "Documents")
        .click();
    host.run();
    host.get_by_label("Close notes").click();
    host.run();
    assert_eq!(
        host.state().events,
        [Event::Close(1), Event::Close(1)],
        "host owns removal"
    );
}

#[cfg(feature = "icons")]
#[test]
fn the_toolbar_uses_icons_and_the_overflow_preserves_their_names() {
    use flieder_egui::icons::Icon;
    let mut host = Harness::new_ui_state(
        |ui, state: &mut Host| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            ui.set_width(state.width);
            let entries = [
                Item::command(1, "Save this document")
                    .icon(Icon::Save)
                    .shortcut("Ctrl+S"),
                Item::check(2, "Show details", true).icon(Icon::Information),
            ];
            state.record(Bar::new(Id::unique("icon tools"), "Tools", &entries).toolbar(ui));
        },
        Host::new(700.0),
    );
    let save = host.get_by_role_and_label(Role::Button, "Save this document");
    assert_eq!(save.rect().size(), egui::Vec2::splat(48.0), "icon target");
    assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape, egui::Shape::Rect(frame) if frame.brush.is_some() && frame.rect.size() == egui::Vec2::splat(24.0))), "full toolbar outline");
    host.state_mut().width = 96.0;
    host.run();
    host.get_by_role_and_label(Role::Button, "Tools").click();
    host.run();
    host.get_by_role_and_label(Role::MenuItem, "Save this document")
        .click();
    host.run();
    assert_eq!(host.state().events, [Event::Activate(1)], "same command");
}

#[test]
fn enlarged_bilingual_labels_keep_a_visible_entry_and_settle_at_fractional_edges() {
    for mode in [
        Mode::Light,
        Mode::Dark,
        Mode::LightContrast,
        Mode::DarkContrast,
    ] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 300.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(
                move |ui, state: &mut Host| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    ui.style_mut().override_font_id = Some(egui::FontId::proportional(28.0));
                    ui.set_width(state.width);
                    let items = [
                        Item::tab(1, "Benutzereinstellungen und Gerätekonfiguration"),
                        Item::tab(2, "Customise the application layout"),
                    ];
                    state.record(
                        Bar::new(Id::unique("localised"), "All panels", &items)
                            .tabs(ui, state.selected),
                    );
                },
                Host::new(95.75),
            );
        let trigger = host.get_by_role_and_label(Role::Button, "All panels");
        assert!(
            trigger.rect().height() <= 150.0 && trigger.rect().width() <= 96.0,
            "bound long current label"
        );
        trigger.click();
        host.run();
        host.key_press(Key::End);
        host.run();
        let last =
            host.get_by_role_and_label(Role::MenuItemRadio, "Customise the application layout");
        assert!(
            last.is_focused() && last.rect().bottom() <= 300.0 && last.rect().top() >= 0.0,
            "last label visible"
        );
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(host.state().selected, 2, "localised choice selected once");
    }
}

#[test]
fn existing_focus_scrolls_back_after_fractional_reflow_without_repaint_loop() {
    let mut host = Harness::builder()
        .with_max_steps(12)
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(1.5)
        .build_ui_state(
            |ui, top: &mut f32| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::DarkContrast,
                    Density::Touch,
                    Motion::Reduced,
                );
                egui::ScrollArea::vertical()
                    .max_height(136.0)
                    .show(ui, |ui| {
                        ui.add_space(*top);
                        let items = [Item::tab(1, "First"), Item::tab(2, "Second")];
                        let _event = Bar::new(Id::unique("anchored"), "Tasks", &items).tabs(ui, 2);
                        ui.add_space(120.0);
                    });
            },
            12.0,
        );
    host.get_by_role_and_label(Role::Tab, "Second").focus();
    host.run();
    *host.state_mut() = 164.25;
    host.run();
    let tab = host.get_by_role_and_label(Role::Tab, "Second");
    assert!(
        tab.is_focused() && tab.rect().bottom() <= 144.0,
        "focused tab visible after moving"
    );
    assert!(host.try_run().is_ok(), "stable between input events");
}

#[test]
fn submenu_touch_back_returns_to_the_parent_choice() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 360.0))
        .build_ui_state(tabs, Host::new(96.0));
    host.get_by_role_and_label(Role::Button, "Views").click();
    host.run();
    host.get_by_role_and_label(Role::MenuItem, "Panel").click();
    host.run();
    host.get_by_role_and_label(Role::MenuItem, "Views").click();
    host.run();
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "Panel")
            .is_focused(),
        "back reaches the parent item"
    );
    assert!(
        host.state().events.is_empty(),
        "return is not a host command"
    );
}

#[test]
fn disabling_a_group_suppresses_its_mnemonics_and_direct_accessibility_clicks() {
    let mut host = Harness::new_ui_state(
        |ui, state: &mut Host| {
            ui.add_enabled_ui(false, |ui| {
                let items = [Item::command(1, "Save").access_key(Key::S)];
                state.record(Bar::new(Id::unique("disabled"), "Commands", &items).menu_bar(ui));
            });
        },
        Host::new(700.0),
    );
    host.key_press_modifiers(egui::Modifiers::ALT, Key::S);
    host.run();
    let command = host.get_by_role_and_label(Role::MenuItem, "Save");
    assert!(command.accesskit_node().is_disabled(), "disabled state");
    command.click_accesskit();
    host.run();
    assert!(host.state().events.is_empty(), "disabled menu stays inert");
}

#[test]
fn an_empty_group_forgets_its_open_menu_and_preserves_the_new_focus() {
    let mut host = Harness::new_ui_state(
        |ui, available: &mut bool| {
            ui.button("Workspace").on_hover_text("Workspace");
            let commands = [Item::command(1, "Save")];
            let menus = [Item::submenu(2, "File", &commands)];
            let entries = if *available { menus.as_slice() } else { &[] };
            let event = Bar::new(Id::unique("commands"), "Commands", entries).menu_bar(ui);
            assert!(
                event.is_none(),
                "repopulating the menu must not run a command"
            );
        },
        true,
    );
    host.get_by_role_and_label(Role::MenuItem, "File").click();
    host.run();
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "Save")
            .is_focused(),
        "the open menu has keyboard focus"
    );
    *host.state_mut() = false;
    host.run();
    assert!(
        host.query_by_role(Role::MenuBar).is_none(),
        "empty group is absent"
    );
    host.get_by_label("Workspace").focus();
    host.run();
    *host.state_mut() = true;
    host.run();
    assert!(
        host.query_by_role(Role::Menu).is_none(),
        "repopulated menu stays closed"
    );
    assert!(
        host.get_by_label("Workspace").is_focused(),
        "returning commands leave focus in the workspace"
    );
    host.get_by_role_and_label(Role::MenuItem, "File").click();
    host.run();
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "Save")
            .is_focused(),
        "the menu can be opened deliberately"
    );
}
