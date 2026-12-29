//! Host-controlled selection and input requests on a virtual table.

use std::collections::BTreeSet;

use egui::accesskit::{Action, Role};
use egui::{Id, Key, Modifiers, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{
    Collection, Column, DataError, MenuPlace, RangeMode, Request, RowMenu, Selection, State,
};
use flieder_egui::navigation::{Bar, Event, Item};

struct Host {
    state: State<u32>,
    selected: BTreeSet<u32>,
    requests: Vec<Request<u32>>,
    menu: Option<RowMenu<u32>>,
    command: Option<Event<u32>>,
    calls: usize,
    actions: bool,
    disabled: bool,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    if host.disabled {
        ui.disable();
    }
    let columns = [Column::new("Name").sortable("Ascending", "Descending")];
    let mut table = Collection::table(Id::unique("items"), "Items", &columns).max_height(240.0);
    if host.actions {
        table = table.removable().with_menu();
    }
    host.calls = 0;
    let outcome = table.show_external(
        ui,
        &mut host.state,
        |key| host.selected.contains(&key),
        |key, _| {
            host.calls += 1;
            format!("Item {key}")
        },
    );
    host.requests.extend(outcome.requests);
    if let Some(sort) = outcome.sort {
        host.state.sort_by(sort, u32::cmp);
    }
    let items = [Item::command(1, "Save")];
    let bar = Bar::new(Id::unique("actions"), "Item actions", &items);
    if let Some(menu) = outcome.menu {
        host.menu = Some(menu);
    }
    if let Some(command) = bar.context_menu_at(
        ui,
        &outcome.response,
        outcome.menu.map(|menu| menu.place.anchor()),
    ) {
        host.command = Some(command);
    }
}

fn table(keys: impl IntoIterator<Item = u32>) -> Result<Harness<'static, Host>, DataError> {
    let mut state = State::new(Selection::Multiple);
    state.set_rows(keys)?;
    Ok(Harness::new_ui_state(
        draw,
        Host {
            state,
            selected: BTreeSet::from([11, 99_999]),
            requests: Vec::new(),
            menu: None,
            command: None,
            calls: 0,
            actions: true,
            disabled: false,
        },
    ))
}

#[test]
fn the_host_controls_selection_and_receives_stable_keys() -> Result<(), DataError> {
    let mut host = table([11, 42, 17])?;
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.key_press_modifiers(Modifiers::COMMAND, Key::Space);
    host.run();
    assert_eq!(
        host.state().requests,
        [Request::Focus(42), Request::Toggle(42)],
        "keyed requests"
    );
    host.get_by_role_and_label(Role::GridCell, "Item 17")
        .click_accesskit();
    host.run();
    host.key_press(Key::Delete);
    host.run();
    host.key_press(Key::Backspace);
    host.run();
    assert_eq!(
        host.state().requests,
        [
            Request::Focus(42),
            Request::Toggle(42),
            Request::Choose(17),
            Request::Remove,
            Request::Remove
        ]
    );
    assert_eq!(host.state().state.current(), Some(17));
    assert_eq!(host.state().state.selected().count(), 0, "no local copy");
    for role in [Role::Row, Role::GridCell] {
        let row = host.get_by_role_and_label(role, "Item 11");
        assert_eq!(row.accesskit_node().is_selected(), Some(true));
        let other = host.get_by_role_and_label(role, "Item 17");
        assert_eq!(other.accesskit_node().is_selected(), Some(false));
    }
    host.state_mut().selected.insert(17);
    host.run();
    let row = host.get_by_role_and_label(Role::Row, "Item 17");
    assert_eq!(row.accesskit_node().is_selected(), Some(true));
    Ok(())
}

#[test]
fn ranges_follow_sorted_keys_and_recover_from_a_filtered_anchor() -> Result<(), DataError> {
    let mut host = table([11, 42, 17, 26])?;
    host.get_by_role_and_label(Role::Row, "Item 42").click();
    host.run();
    assert!(
        host.get_by_role(Role::Grid)
            .accesskit_node()
            .is_focused_in_tree(),
        "keyboard focus after pointer selection"
    );
    host.get_by_role_and_label(Role::ColumnHeader, "Name")
        .click();
    host.run();
    assert_eq!(host.state().state.current(), Some(42));
    assert!(
        host.get_by_role(Role::Grid)
            .accesskit_node()
            .is_focused_in_tree(),
        "keyboard focus after sorting"
    );
    host.get_by_role_and_label(Role::Row, "Item 17")
        .click_modifiers(Modifiers::SHIFT);
    host.run();
    assert_eq!(
        host.state().requests,
        [
            Request::Choose(42),
            Request::Extend {
                anchor: 42,
                focused: 17,
                mode: RangeMode::Replace
            }
        ]
    );
    assert_eq!(
        host.state().state.range(42, 17).collect::<Vec<_>>(),
        [17, 26, 42]
    );
    host.state_mut().state.set_rows([11, 17, 26])?;
    host.run();
    assert_eq!(host.state().state.range(42, 17).count(), 0);
    assert_eq!(host.state().state.current(), Some(17));
    assert!(
        host.get_by_role(Role::Grid)
            .accesskit_node()
            .is_focused_in_tree(),
        "keyboard focus retained after pointer range"
    );
    host.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::ArrowUp);
    host.run();
    assert_eq!(
        host.state().requests.last(),
        Some(&Request::Extend {
            anchor: 17,
            focused: 11,
            mode: RangeMode::Add
        })
    );
    assert_eq!(host.state().state.current(), Some(11));
    Ok(())
}

#[test]
fn hidden_external_selections_survive_virtualisation_and_projection_changes()
-> Result<(), DataError> {
    let mut host = table(0..100_000)?;
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::End);
    host.run();
    let last = host.get_by_role_and_label(Role::Row, "Item 99999");
    assert!(last.is_focused(), "off-screen focus revealed");
    assert_eq!(last.accesskit_node().is_selected(), Some(true));
    let identity = last.accesskit_node().id();
    assert!(host.state().calls < 100, "only projected viewport rows");
    host.state_mut().state.set_rows([11, 42])?;
    host.run();
    let first = host.get_by_role_and_label(Role::Row, "Item 11");
    assert_eq!(first.accesskit_node().is_selected(), Some(true));
    host.state_mut().state.set_rows((0..100_000).rev())?;
    host.run();
    let last = host.get_by_role_and_label(Role::Row, "Item 99999");
    assert_eq!(last.accesskit_node().id(), identity);
    assert_eq!(last.accesskit_node().is_selected(), Some(true));
    assert!(host.state().calls < 100, "no eager off-screen text");
    assert_eq!(host.state().selected, BTreeSet::from([11, 99_999]));
    Ok(())
}

#[test]
fn the_row_menu_uses_the_pointer_or_active_row_and_restores_focus() -> Result<(), DataError> {
    let mut host = table([11, 42, 17])?;
    let row = host.get_by_role_and_label(Role::Row, "Item 42");
    let bounds = row.rect();
    row.click_secondary();
    host.run();
    assert!(matches!(host.state().menu,
        Some(RowMenu { key: 42, place: MenuPlace::Pointer(point), .. }) if bounds.contains(point)
    ));
    assert!(host.get_by_label("Save").is_focused());
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_role(Role::Grid)
            .accesskit_node()
            .is_focused_in_tree()
    );
    host.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    host.run();
    let active = host.get_by_role_and_label(Role::Row, "Item 11").rect();
    assert!(matches!(host.state().menu,
        Some(RowMenu { key: 11, place: MenuPlace::Keyboard(rect), .. }) if rect == active
    ));
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().command, Some(Event::Activate(1)));
    assert!(
        host.state().requests.is_empty(),
        "opening a menu does not select"
    );
    Ok(())
}

#[test]
fn assistive_activation_targets_the_cell_owner_and_the_menu_key_reveals_focus()
-> Result<(), DataError> {
    let mut host = table(0..100_000)?;
    let cell = host.get_by_role_and_label(Role::GridCell, "Item 1");
    assert!(
        cell.accesskit_node()
            .data()
            .supports_action(Action::ShowContextMenu)
    );
    let (target_node, target_tree) = cell.accesskit_node().locate();
    host.event(egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            target_node,
            target_tree,
            action: Action::ShowContextMenu,
            data: None,
        },
    ));
    host.run();
    assert!(matches!(
        host.state().menu,
        Some(RowMenu {
            key: 1,
            place: MenuPlace::Keyboard(_),
            ..
        })
    ));
    host.key_press(Key::Escape);
    host.run();
    assert!(host.state_mut().state.focus(99_999));
    host.key_press(Key::Menu);
    host.run();
    assert!(matches!(host.state().menu,
        Some(RowMenu { key: 99_999, place: MenuPlace::Keyboard(rect), .. }) if rect.is_positive()
    ));
    assert!(host.get_by_label("Save").is_focused());
    Ok(())
}

#[test]
fn disabled_tables_and_tables_without_commands_leave_actions_to_the_host() -> Result<(), DataError>
{
    for disabled in [false, true] {
        let mut host = table([11, 42, 17])?;
        host.state_mut().actions = disabled;
        host.state_mut().disabled = disabled;
        host.run();
        let row = host.get_by_role_and_label(Role::Row, "Item 11");
        assert!(
            !row.accesskit_node()
                .data()
                .supports_action(Action::ShowContextMenu)
        );
        row.click_secondary();
        host.run();
        for key in [Key::Tab, Key::Delete, Key::Backspace, Key::Menu] {
            host.key_press(key);
            host.run();
        }
        assert!(host.state().menu.is_none());
        assert!(host.state().requests.is_empty(), "disabled commands");
    }
    Ok(())
}
