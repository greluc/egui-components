//! Explicit submission and delayed validation in a host-managed form.
use egui::{Event, Id, ImeEvent, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::inputs::{Edit, EditEvent};

#[test]
fn tab_validates_once_when_the_host_has_not_updated_the_saved_value() {
    let mut host = Harness::new_ui_state(
        |ui, state: &mut (String, Vec<EditEvent>)| {
            let edit = Edit::new(Id::unique("address"), "Address");
            state
                .1
                .extend(edit.show(ui, &mut state.0, "example.invalid"));
            let _next = ui.button("Next");
        },
        ("example.invalid".to_owned(), Vec::new()),
    );
    host.key_press(Key::Tab);
    host.run();
    host.event(Event::Text("x".into()));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().1, [EditEvent::Commit], "explicit validation");
    host.state_mut().1.clear();
    host.key_press(Key::Tab);
    host.run();
    assert_eq!(host.state().1, [EditEvent::Commit], "one focus loss");
}

#[derive(Default)]
struct Host {
    draft: String,
    submits: usize,
    disabled: bool,
    passes: usize,
}

#[test]
fn only_an_explicit_enter_submits() {
    let mut host = Harness::new_ui_state(
        |ui, state: &mut Host| {
            ui.add_enabled_ui(!state.disabled, |ui| {
                let decision =
                    Edit::new(Id::unique("item"), "Item").show_response(ui, &mut state.draft, "");
                state.submits += usize::from(decision.submitted);
                state.passes += 1;
                if decision.submitted {
                    ui.ctx().request_discard("host relayout");
                }
            });
            let _next = ui.button("Next");
            assert!(
                !ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter)),
                "no outer action"
            );
        },
        Host::default(),
    );
    host.key_press(Key::Tab);
    host.run();
    let before = host.state().passes;
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().submits, 1, "unchanged");
    assert!(host.state().passes > before + 1, "multiple passes");
    host.event(Event::Ime(ImeEvent::Preedit {
        text: "Cafe".into(),
        active_range_chars: None,
    }));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    host.input_mut()
        .events
        .push(Event::Ime(ImeEvent::Commit("Café".into())));
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().draft, "Café", "IME commit");
    assert_eq!(host.state().submits, 1, "IME only");
    host.key_down(Key::Enter);
    host.run();
    host.key_down(Key::Enter);
    host.run();
    host.key_up(Key::Enter);
    host.run();
    host.key_press(Key::Tab);
    host.run();
    host.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    host.run();
    host.event(Event::Text("x".into()));
    host.run();
    host.get_by_label("Next").click();
    host.run();
    assert_eq!(host.state().submits, 2, "outside click does not submit");
    host.get_by_label("Item").click();
    host.run();
    host.state_mut().disabled = true;
    host.run();
    assert_eq!(host.state().submits, 2, "changed only once");
}
