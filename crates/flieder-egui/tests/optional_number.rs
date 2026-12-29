//! Empty and mixed numeric drafts with host-localised units.

use std::error::Error;

use egui::accesskit::{Action, Role};
use egui::os::OperatingSystem;
use egui::{Event, Id, Key, Modifiers, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Number, NumberError, NumberEvent, Scale};

const MIXED: &str = "Mehrere Werte";
const EMPTY: &str = "Keine Angabe";

struct Host {
    value: Option<f64>,
    placeholder: &'static str,
    draft: String,
    events: Vec<NumberEvent>,
    clearable: bool,
}

fn format(value: f64) -> String {
    format!("{value} mm").replace('.', ",")
}

fn window(
    value: Option<f64>,
    placeholder: &'static str,
) -> Result<Harness<'static, Host>, Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 0.5)?;
    let mut host = Harness::builder()
        .with_os(OperatingSystem::Mac)
        .build_ui_state(
            move |ui: &mut Ui, host: &mut Host| {
                let field =
                    Number::new(Id::unique("length"), "Länge", scale).placeholder(host.placeholder);
                let field = if host.clearable {
                    field.clearable()
                } else {
                    field
                };
                let parse = |text: &str| {
                    text.strip_suffix(" mm")
                        .unwrap_or(text)
                        .replace(',', ".")
                        .parse()
                        .ok()
                };
                if let Some(event) =
                    field.show_optional(ui, &mut host.draft, host.value, parse, format)
                {
                    if let NumberEvent::Commit(next) = event {
                        host.value = Some(next);
                    } else if event == NumberEvent::Cleared {
                        host.value = None;
                        host.placeholder = EMPTY;
                    }
                    host.events.push(event);
                }
            },
            Host {
                value,
                placeholder,
                draft: value.map_or_default(format),
                events: Vec::new(),
                clearable: false,
            },
        );
    host.key_press(Key::Tab);
    host.run();
    Ok(host)
}

fn press(host: &mut Harness<'_, Host>, key: Key) {
    host.key_press(key);
    host.run();
}

fn assert_placeholder(host: &Harness<'_, Host>, placeholder: &str) {
    let field = host.get_by_role_and_label(Role::SpinButton, "Länge");
    let node = field.accesskit_node().data();
    assert_eq!(node.numeric_value(), None, "no invented numeric value");
    assert_eq!(
        node.value(),
        Some(placeholder),
        "localised accessible value"
    );
    assert!(
        !node.supports_action(Action::Increment),
        "no step without an origin"
    );
    assert!(host.output().shapes.iter().any(|entry| matches!(&entry.shape, Shape::Text(text)
        if text.galley.text() == placeholder && entry.clip_rect.contains_rect(text.visual_bounding_rect()))), "visible placeholder");
}

#[test]
fn empty_and_mixed_fields_have_no_implicit_zero() -> Result<(), Box<dyn Error>> {
    for placeholder in [EMPTY, MIXED] {
        let mut host = window(None, placeholder)?;
        assert_placeholder(&host, placeholder);
        press(&mut host, Key::ArrowUp);
        press(&mut host, Key::Enter);
        assert!(host.state().events.is_empty(), "unchanged {placeholder}");
        host.event(Event::Text("0".into()));
        host.run();
        press(&mut host, Key::Enter);
        assert_eq!(
            host.state().events,
            [NumberEvent::Commit(0.0)],
            "explicit zero"
        );
        let zero = host.get_by_role(Role::SpinButton);
        assert_eq!(zero.accesskit_node().data().value(), Some("0 mm"), "unit");
        assert_eq!(
            zero.accesskit_node().data().numeric_value(),
            Some(0.0),
            "actual zero"
        );
    }
    Ok(())
}

#[test]
fn clearing_is_an_explicit_host_policy() -> Result<(), Box<dyn Error>> {
    for clearable in [false, true] {
        let mut host = window(Some(0.0), MIXED)?;
        host.state_mut().clearable = clearable;
        host.key_press_modifiers(Modifiers::COMMAND, Key::A);
        host.run();
        press(&mut host, Key::Delete);
        press(&mut host, Key::Enter);
        if clearable {
            assert_eq!(
                host.state().events,
                [NumberEvent::Cleared],
                "explicit clear"
            );
            assert_placeholder(&host, EMPTY);
            press(&mut host, Key::Enter);
            assert_eq!(host.state().events.len(), 1, "no repeated clear");
        } else {
            assert_eq!(
                host.state().events,
                [NumberEvent::Invalid(NumberError::Empty)],
                "required value"
            );
            assert_eq!(host.state().value, Some(0.0), "last accepted value");
        }
    }
    Ok(())
}

#[test]
fn deleting_a_mixed_value_is_distinct_from_leaving_it_untouched() -> Result<(), Box<dyn Error>> {
    let mut host = window(None, MIXED)?;
    host.state_mut().clearable = true;
    press(&mut host, Key::Enter);
    assert!(host.state().events.is_empty(), "unchanged mixed value");
    press(&mut host, Key::Delete);
    press(&mut host, Key::Enter);
    assert_eq!(
        host.state().events,
        [NumberEvent::Cleared],
        "clear mixed value"
    );
    assert_placeholder(&host, EMPTY);
    Ok(())
}

#[test]
fn mixed_drafts_revert_and_step_from_the_typed_number() -> Result<(), Box<dyn Error>> {
    let mut host = window(None, MIXED)?;
    for (modifiers, key) in [
        (Modifiers::NONE, Key::Escape),
        (Modifiers::COMMAND, Key::Period),
    ] {
        host.event(Event::Text("20".into()));
        host.run();
        host.key_press_modifiers(modifiers, key);
        host.run();
        assert_eq!(
            host.state_mut().events.pop(),
            Some(NumberEvent::Revert),
            "discard draft"
        );
        assert_placeholder(&host, MIXED);
    }
    host.event(Event::Text("40".into()));
    host.run();
    press(&mut host, Key::ArrowUp);
    assert_eq!(
        host.state().events,
        [NumberEvent::Commit(40.5)],
        "increment from draft"
    );
    assert_eq!(host.state().draft, "40,5 mm", "localised result");
    Ok(())
}
