//! A unit remains separate from editable text and the last confirmed value.
use egui::accesskit::{Invalid, Role};
use egui::{Event, Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Number, NumberError, NumberEvent};

#[test]
fn separate_units_and_unbounded_values() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(460.0, 360.0))
        .with_pixels_per_point(1.5)
        .build_ui_state(
            |ui, state: &mut (String, Option<NumberEvent>)| {
                let error =
                    matches!(state.1, Some(NumberEvent::Invalid(_))).then_some("Invalid length");
                let field = Number::unbounded(Id::unique("length"), "Length")
                    .unit("mm")
                    .error(error);
                if let Some(event) = field.show(
                    ui,
                    &mut state.0,
                    42.0,
                    |s| s.parse().ok(),
                    |n| n.to_string(),
                ) {
                    state.1 = Some(event);
                }
                Number::unbounded(Id::unique("width"), "Width")
                    .unit("mm")
                    .read_only(ui, 74.0, |n| n.to_string());
            },
            ("bad".to_owned(), None),
        );
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().1,
        Some(NumberEvent::Invalid(NumberError::Invalid)),
        "invalid"
    );
    assert_eq!(host.state().0, "bad", "draft retained");
    let field = host.get_by_role_and_label(Role::TextInput, "Length");
    let node = field.accesskit_node().data();
    assert_eq!(node.numeric_value(), Some(42.0), "confirmed value");
    assert_eq!(node.value(), Some("42 mm"), "unit retained");
    assert_eq!(node.invalid(), Some(Invalid::True), "error linked");
    assert!(
        node.min_numeric_value().is_none() && node.max_numeric_value().is_none(),
        "no invented range"
    );
    let other = host.get_by_role_and_label(Role::TextInput, "Width");
    assert!(other.accesskit_node().data().is_read_only(), "immutable");
    assert_eq!(
        other.accesskit_node().data().value(),
        Some("74 mm"),
        "formatted"
    );
    assert_eq!(
        host.query_all_by_role_and_label(Role::Label, "mm").count(),
        2,
        "visible separate units"
    );
    host.state_mut().0.clear();
    host.event(Event::Text("-1000000000".into()));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().1,
        Some(NumberEvent::Commit(-1.0e9)),
        "host input without suffix"
    );
}
