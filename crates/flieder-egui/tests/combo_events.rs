//! Opening and confirming independent selectors in a host form.

use egui::accesskit::{Action, ActionRequest, Role};
use egui::{Event, Id, Key, Modifiers, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Choice, Choices};

#[derive(Default)]
struct Host {
    items: Vec<Choice<'static, u8>>,
    opened: Vec<u8>,
    confirmed: Vec<u8>,
    submits: usize,
}

fn form(ui: &mut Ui, host: &mut Host) {
    for index in 0..2 {
        let output = Choices::new(Id::unique(index), "View", &host.items).combo_response(
            ui,
            (index == 1).then_some(1),
            "—",
        );
        if output.opened {
            host.opened.push(index);
        }
        host.confirmed.extend(output.confirmed);
    }
    if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter)) {
        host.submits += 1;
    }
}

fn window() -> Harness<'static, Host> {
    Harness::builder()
        .with_size(egui::vec2(460.0, 360.0))
        .build_ui_state(
            form,
            Host {
                items: vec![Choice::new(1, "Same"), Choice::new(2, "Same")],
                ..Host::default()
            },
        )
}

#[test]
fn enter_belongs_to_the_last_list_even_for_the_current_key() {
    let mut host = window();
    for key in [
        Key::Tab,
        Key::Tab,
        Key::Enter,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::Enter,
    ] {
        host.key_press(key);
        host.run();
    }
    assert_eq!(host.state().opened, [1], "one transition");
    assert_eq!(host.state().confirmed, [1], "current key confirmed");
    assert_eq!(host.state().submits, 0, "no host action");
}

#[test]
fn opening_is_an_edge_and_the_placeholder_is_never_an_option() -> Result<(), &'static str> {
    let mut host = window();
    let first = host
        .query_all_by_role(Role::ComboBox)
        .next()
        .ok_or("first field")?;
    assert_eq!(
        first.accesskit_node().data().value(),
        Some("—"),
        "local fallback"
    );
    first.click();
    host.run();
    assert_eq!(
        host.query_all_by_role(Role::ListBoxOption).count(),
        2,
        "real choices"
    );
    host.key_press(Key::Escape);
    host.run();
    host.key_press_modifiers(Modifiers::ALT, Key::ArrowDown);
    host.run();
    host.key_press(Key::Tab);
    host.run();
    let (target_node, target_tree) = host
        .query_all_by_role(Role::ComboBox)
        .last()
        .ok_or("second field")?
        .accesskit_node()
        .locate();
    host.event(Event::AccessKitActionRequest(ActionRequest {
        action: Action::Expand,
        target_node,
        target_tree,
        data: None,
    }));
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.state_mut().items.reverse();
    host.run();
    host.state_mut().items.clear();
    host.state_mut().items.push(Choice::new(1, "Same"));
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().opened, [0, 0, 1], "each opening once");
    assert!(host.state().confirmed.is_empty(), "no substitution");
    assert_eq!(host.state().submits, 0, "removed key cannot submit");
    host.state_mut().items.clear();
    host.run();
    assert!(
        host.query_all_by_role(Role::ComboBox)
            .all(|node| node.accesskit_node().data().is_disabled()),
        "empty lists disabled"
    );
    Ok(())
}

#[test]
fn outside_click_closes_without_confirmation() -> Result<(), &'static str> {
    let mut host = window();
    host.query_all_by_role(Role::ComboBox)
        .last()
        .ok_or("last field")?
        .click();
    host.run();
    let pos = egui::pos2(430.0, 340.0);
    let list = host.get_by_role(Role::ListBox).rect();
    assert!(!list.contains(pos), "outside {list:?}");
    host.hover_at(pos);
    host.run();
    for pressed in [true, false] {
        host.event(Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        host.run();
    }
    assert!(host.query_by_role(Role::ListBox).is_none(), "list closed");
    assert_eq!(host.state().opened, [1], "opened once");
    assert!(host.state().confirmed.is_empty(), "no confirmation");
    Ok(())
}

#[test]
fn empty_refresh_cannot_confirm_or_submit() {
    let mut host = window();
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert!(host.state().confirmed.is_empty(), "no automatic selection");
    host.state_mut().items.clear();
    host.key_press(Key::Enter);
    host.run();
    assert!(host.state().confirmed.is_empty(), "empty list");
    assert_eq!(host.state().submits, 0, "list owns the key while closing");
}

#[test]
fn reordered_values_keep_the_focused_key() -> Result<(), &'static str> {
    let mut host = window();
    host.query_all_by_role(Role::ComboBox)
        .last()
        .ok_or("last field")?
        .click();
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.state_mut().items.reverse();
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().confirmed, [2], "selection follows the key");
    Ok(())
}
