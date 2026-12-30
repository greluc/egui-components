//! Changes during input, focus transfer and pointer activation.
use egui::accesskit::Role;
use egui::{Event, Id, ImeEvent, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Annotation, Completion, Proposition, Suggestions};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Choice {
    First,
    Replacement,
}

#[derive(Default)]
struct Draft {
    text: String,
    result: Vec<Completion<Choice>>,
    replacement: Option<&'static str>,
    disabled: bool,
}

fn editor() -> Suggestions<'static> {
    Suggestions::new(Id::unique("editor"), "Editor")
}

fn harness() -> Harness<'static, Draft> {
    Harness::builder().build_ui_state(
        |ui, state: &mut Draft| {
            let item = state.replacement.map_or_else(
                || Proposition::new(Choice::First, "A"),
                |label| Proposition::new(Choice::Replacement, label),
            );
            let marks = [Annotation::error(0, "ß", "Fehler")];
            let event = ui
                .add_enabled_ui(!state.disabled, |ui| {
                    editor()
                        .annotations(&marks)
                        .show(ui, &mut state.text, &[item], "One result")
                })
                .inner;
            if let Some(event) = event {
                state.result.push(event);
            }
            let _outside = ui.button("Outside");
        },
        Draft::default(),
    )
}

#[test]
fn a_new_focus_session_starts_without_an_old_composition() {
    for disable in [false, true] {
        let mut host = harness();
        editor().target().request_focus(&host.ctx);
        host.run();
        host.event(Event::Ime(ImeEvent::Preedit {
            text: "ü".into(),
            active_range_chars: None,
        }));
        host.run();
        if disable {
            host.state_mut().disabled = true;
        } else {
            host.get_by_label("Outside").click();
        }
        host.run();
        assert!(host.query_by_role(Role::ListBox).is_none(), "list closed");
        host.state_mut().disabled = false;
        editor().target().request_focus(&host.ctx);
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().result.last(),
            Some(&Completion::Accept(Choice::First)),
            "no stale composition after disable={disable}"
        );
    }
}

#[test]
fn a_different_candidate_cannot_inherit_a_press() {
    for label in ["A", "C"] {
        let mut host = harness();
        editor().target().request_focus(&host.ctx);
        host.run();
        let option = host.get_by_role_and_label(Role::ListBoxOption, "A");
        let pos = option.rect().center();
        let pointer = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        option.hover();
        host.event(pointer(true));
        host.run();
        host.state_mut().replacement = Some(label);
        host.event(pointer(false));
        host.run();
        assert!(
            host.state().result.is_empty(),
            "a replacement cannot receive a stale pointer release"
        );
        assert!(
            editor().target().has_focus(&host.ctx),
            "editor retains focus"
        );
        host.get_by_role_and_label(Role::ListBoxOption, label)
            .click_accesskit();
        host.run();
        assert_eq!(
            host.state().result,
            [Completion::Accept(Choice::Replacement)],
            "explicit assistive click"
        );
    }
}

#[test]
fn correction_follows_the_post_edit_text_in_the_same_pass() {
    let mut host = harness();
    editor().target().request_focus(&host.ctx);
    host.run();
    host.event(Event::Text("ß".into()));
    host.step();
    let field = host.get_by_role(Role::MultilineTextInput);
    assert_eq!(
        field.accesskit_node().data().description(),
        Some("Fehler"),
        "new error on first pass"
    );
    host.event(Event::Key {
        key: Key::Backspace,
        physical_key: Some(Key::Backspace),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    host.step();
    let field = host.get_by_role(Role::MultilineTextInput);
    assert_eq!(
        field.accesskit_node().data().invalid(),
        None,
        "cleared immediately"
    );
    assert_eq!(
        field.accesskit_node().data().description(),
        None,
        "no stale correction"
    );
    assert!(
        host.query_by_label("Fehler").is_none(),
        "no stale visual error"
    );
}
