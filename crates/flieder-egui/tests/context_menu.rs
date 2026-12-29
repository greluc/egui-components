//! Row menu outcomes in a table whose host owns the action target.

use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, PointerButton, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{Collection, Column, DataError, Selection, State};
use flieder_egui::navigation::{self, Bar, ContextMenuOutcome, Event, Item};

struct Host {
    rows: State<u32>,
    target: Option<u32>,
    choices: Vec<(Option<u32>, Event<u8>)>,
    visible: bool,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let menu_id = Id::unique("file-menu");
    if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Num3)) {
        navigation::close_context_menu(ui, menu_id);
        host.target = None;
        host.visible = false;
    }
    if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Num1)) {
        host.visible = true;
    }
    if !host.visible {
        ui.label("Archive");
        return;
    }
    let columns = [Column::new("Name")];
    let table = Collection::table(Id::unique("files"), "Files", &columns)
        .with_menu()
        .show_external(
            ui,
            &mut host.rows,
            |_| false,
            |key, _| format!("File {key}"),
        );
    if let Some(menu) = table.menu {
        host.target = Some(menu.key);
    }
    let items = [Item::command(1, "Save")];
    if host.target.is_some() {
        assert!(table.opened.is_none(), "no activation beneath a menu");
    }
    let bar = Bar::new(menu_id, "File actions", &items).without_pointer_preselection();
    let outcome = bar.context_menu_for(ui, &table.response, table.menu.map(|menu| menu.place));
    if outcome != ContextMenuOutcome::Open {
        let target = host.target.take();
        if let ContextMenuOutcome::Chosen(event) = outcome {
            host.choices.push((target, event));
        }
    }
}

fn table() -> Result<Harness<'static, Host>, DataError> {
    let mut rows = State::new(Selection::Multiple);
    rows.set_rows([10, 20])?;
    Ok(Harness::new_ui_state(
        draw,
        Host {
            rows,
            target: None,
            choices: Vec::new(),
            visible: true,
        },
    ))
}

#[test]
fn the_command_keeps_its_original_row_across_idle_frames() -> Result<(), DataError> {
    let mut host = table()?;
    host.key_press(Key::Tab);
    host.run();
    host.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    host.run();
    assert_eq!(host.state().target, Some(10), "keyboard target");
    host.state_mut().rows.set_rows([20, 10])?;
    host.run();
    assert_eq!(host.state().target, Some(10), "idle menu retains its key");
    assert!(
        host.get_by_role_and_label(Role::MenuItem, "Save")
            .is_focused()
    );
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().choices, [(Some(10), Event::Activate(1))]);
    assert_eq!(host.state().target, None, "choice releases the key");
    Ok(())
}

#[test]
fn a_workspace_shortcut_discards_the_menu_before_the_table_disappears() -> Result<(), DataError> {
    let mut host = pointed_menu()?;
    host.key_press_modifiers(Modifiers::COMMAND, Key::Num3);
    host.run();
    assert!(
        host.query_by_role(Role::Grid).is_none(),
        "left the workspace"
    );
    assert_eq!(host.state().target, None);
    host.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
    host.run();
    assert!(
        host.query_by_role(Role::Grid).is_some(),
        "returned to the table"
    );
    assert!(host.query_by_role(Role::Menu).is_none(), "no stale menu");
    host.key_press(Key::Enter);
    host.run();
    assert!(host.state().choices.is_empty(), "no command after return");
    Ok(())
}

fn pointed_menu() -> Result<Harness<'static, Host>, DataError> {
    let mut host = table()?;
    host.get_by_role_and_label(Role::Row, "File 20")
        .click_secondary();
    host.run();
    host.run();
    assert_eq!(host.state().target, Some(20), "pointed row");
    host.get_by_role_and_label(Role::Menu, "File actions");
    Ok(host)
}

#[test]
fn enter_waits_for_a_deliberate_choice_on_the_original_row() -> Result<(), DataError> {
    let mut host = pointed_menu()?;
    assert!(host.get_by_role(Role::Menu).is_focused(), "focus the menu");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().choices, [], "no implicit command");
    assert_eq!(host.state().target, Some(20), "retain the target");
    host.state_mut().rows.set_rows([20, 10])?;
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    assert!(
        host.get_by_label("Save").is_focused(),
        "first deliberate choice"
    );
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().choices,
        [(Some(20), Event::Activate(1))],
        "original key after sorting"
    );
    assert!(
        host.get_by_role(Role::Grid)
            .accesskit_node()
            .is_focused_in_tree(),
        "back to the grid"
    );
    Ok(())
}

#[test]
fn a_pointer_choice_uses_the_pointed_row() -> Result<(), DataError> {
    let mut host = pointed_menu()?;
    host.get_by_role_and_label(Role::MenuItem, "Save").click();
    host.run();
    assert_eq!(host.state().choices, [(Some(20), Event::Activate(1))]);
    assert_eq!(host.state().target, None, "choice releases the key");
    Ok(())
}

#[test]
fn dismissal_discards_the_target_without_a_choice() -> Result<(), DataError> {
    for outside in [false, true] {
        let mut host = pointed_menu()?;
        if outside {
            let pos = host.ctx.content_rect().right_bottom() - egui::vec2(4.0, 4.0);
            let item = host.get_by_role(Role::MenuItem);
            assert!(!item.rect().contains(pos), "click outside the command");
            host.hover_at(pos);
            for pressed in [true, false] {
                host.event(egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                host.run();
            }
        } else {
            host.key_press(Key::Escape);
            host.run();
        }
        assert_eq!(host.state().target, None, "discard the dismissed row");
        assert!(host.query_by_role(Role::Menu).is_none());
        host.key_press(Key::Enter);
        host.run();
        assert!(host.state().choices.is_empty(), "no late command");
    }
    Ok(())
}
