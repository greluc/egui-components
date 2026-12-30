//! An unbounded spin button has no fabricated end points.

use std::error::Error;

use egui::accesskit::{Action, ActionRequest, Invalid, Role};
use egui::text::{CCursor, CCursorRange};
use egui::{Event, Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Number, NumberError, NumberEvent};

struct Model {
    text: String,
    value: Option<f64>,
    last: Option<NumberEvent>,
}

fn format(value: f64) -> String {
    value.to_string().replace('.', ",")
}

fn window(number: Number<'static>, value: Option<f64>) -> Harness<'static, Model> {
    Harness::new_ui_state(
        move |ui, state: &mut Model| {
            let error =
                matches!(state.last, Some(NumberEvent::Invalid(_))).then_some("Korrigieren");
            let out = number.error(error).show_response(
                ui,
                &mut state.text,
                state.value,
                |s| s.replace(',', ".").parse().ok(),
                format,
            );
            assert_eq!(out.response.id, number.target().id(), "native editor");
            if let Some(event) = out.inner {
                state.last = Some(event);
                if let NumberEvent::Commit(value) = event {
                    state.value = Some(value);
                }
            }
        },
        Model {
            text: value.map_or_default(format),
            value,
            last: None,
        },
    )
}

#[test]
fn unbounded_steps_use_the_confirmed_numeric_origin() -> Result<(), Box<dyn Error>> {
    let number = Number::try_stepped(Id::unique("position"), "Position", 0.5)?.unit("mm");
    let mut host = window(number, Some(0.0));
    let target = number.target();
    target.request_focus(&host.ctx);
    host.run();
    let field = host.get_by_role(Role::SpinButton);
    let node = field.accesskit_node().data();
    assert_eq!(node.numeric_value_step(), Some(0.5), "increment");
    assert_eq!(node.numeric_value_jump(), Some(5.0), "page");
    assert!(
        node.min_numeric_value().is_none() && node.max_numeric_value().is_none(),
        "no range"
    );
    for (key, next) in [
        (Key::PageDown, -5.0),
        (Key::ArrowUp, -4.5),
        (Key::PageUp, 0.5),
        (Key::ArrowDown, 0.0),
    ] {
        host.key_press(key);
        host.run();
        assert_eq!(host.state().value, Some(next), "{key:?}");
    }
    for (action, next) in [(Action::Increment, 0.5), (Action::Decrement, 0.0)] {
        let field = host.get_by_role(Role::SpinButton);
        assert!(
            field.accesskit_node().data().supports_action(action),
            "available {action:?}"
        );
        let (target_node, target_tree) = field.accesskit_node().locate();
        host.event(Event::AccessKitActionRequest(ActionRequest {
            action,
            target_node,
            target_tree,
            data: None,
        }));
        host.run();
        assert_eq!(host.state().value, Some(next), "{action:?}");
        let field = host.get_by_role(Role::SpinButton);
        assert_eq!(
            field.value(),
            Some(format!("{} mm", format(next))),
            "separate suffix"
        );
    }
    target.select(
        &host.ctx,
        CCursorRange::two(CCursor::new(0), CCursor::new(1)),
    );
    host.event(Event::Text("40".into()));
    host.run();
    assert_eq!(host.state().value, Some(0.0), "retains confirmed value");
    host.key_press(Key::ArrowUp);
    host.run();
    assert_eq!(host.state().text, "40,5", "typed origin");
    Ok(())
}

#[test]
fn mixed_clear_invalid_and_escape_keep_their_distinct_states() -> Result<(), Box<dyn Error>> {
    for label in ["Mixed", "Keine Angabe"] {
        let number = Number::try_stepped(Id::unique("quantity"), "Menge", 0.5)?
            .placeholder(label)
            .unit("mm");
        let mut host = window(number, None);
        let target = number.target();
        target.request_focus(&host.ctx);
        host.run();
        let field = host.get_by_role(Role::SpinButton);
        let data = field.accesskit_node().data();
        assert_eq!(data.value(), Some(label), "localised placeholder");
        assert_eq!(data.numeric_value(), None, "no implicit zero");
        assert!(!data.supports_action(Action::Increment), "no origin");
        host.key_press(Key::PageUp);
        host.run();
        assert!(host.state().last.is_none(), "no implicit step");
        host.event(Event::Paste("bad".into()));
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().last,
            Some(NumberEvent::Invalid(NumberError::Invalid)),
            "host validation"
        );
        assert_eq!(
            host.get_by_role(Role::SpinButton)
                .accesskit_node()
                .data()
                .invalid(),
            Some(Invalid::True),
            "error linked"
        );
        host.key_press(Key::Escape);
        host.run();
        assert!(host.state().text.is_empty(), "host value restored");
        assert!(target.has_focus(&host.ctx), "re-enter after cancellation");
        host.event(Event::Text("12,5".into()));
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().last,
            Some(NumberEvent::Commit(12.5)),
            "valid correction"
        );
    }
    Ok(())
}

#[test]
fn step_validation_and_read_only_semantics() -> Result<(), Box<dyn Error>> {
    for invalid in [0.0, -0.5, f64::INFINITY, f64::NAN] {
        assert!(
            Number::try_stepped(Id::unique("invalid"), "Value", invalid).is_err(),
            "rejected {invalid}"
        );
    }
    let field = Number::try_stepped(Id::unique("value"), "Menge", 0.5)?
        .side_label()
        .unit("mm");
    let host = Harness::new_ui(move |ui| {
        field.read_only(ui, 1.5, format);
        Number::unbounded(Id::unique("plain"), "Plain").read_only(ui, 0.0, format);
    });
    let spin = host.get_by_role(Role::SpinButton);
    let node = spin.accesskit_node().data();
    assert!(node.is_read_only(), "immutable spin button");
    assert_eq!(node.numeric_value_step(), Some(0.5), "step retained");
    assert_eq!(node.value(), Some("1,5 mm"), "unit retained");
    for action in [Action::SetValue, Action::Increment, Action::Decrement] {
        assert!(!node.supports_action(action), "unavailable {action:?}");
    }
    let plain = host.get_by_role_and_label(Role::TextInput, "Plain");
    assert!(
        plain.accesskit_node().data().numeric_value_step().is_none(),
        "plain text by default"
    );
    Ok(())
}
