//! Editable modal forms and their safe default action.

use egui::accesskit::Role;
use egui::os::OperatingSystem;
use egui::{Event, Id, ImeEvent, Key, Modifiers, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::dialog::{self, Choice, Outcome};
use flieder_egui::inputs::{self, Edit, EditEvent, Number, NumberEvent, Scale};
use flieder_egui::{Action, Motion, appearance};

#[derive(Clone, Copy, Default)]
enum Content {
    #[default]
    Name,
    Notes,
    Disabled,
    Invalid,
    Rejected,
    Number(Scale),
    Destructive,
    Selection,
}

#[derive(Default)]
struct State {
    open: bool,
    draft: String,
    saved: String,
    commits: usize,
    chosen: Vec<u8>,
    content: Content,
}

fn draw(ui: &mut Ui, state: &mut State) {
    let palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    let opener = ui.add(Action::new(Id::unique("opener"), "Bearbeiten"));
    state.open |= opener.clicked();
    let first = if matches!(state.content, Content::Destructive) {
        Choice::destructive(0, "Löschen")
    } else {
        Choice::primary(0, "Speichern", &palette)
    };
    let choices = [first, Choice::cancel(1, "Abbrechen")];
    let outcome = dialog::form(ui, &opener, state.open, "Einstellungen", &choices, |ui| {
        if let Content::Number(scale) = state.content {
            let event = Number::new(Id::unique("length"), "Länge", scale).show_optional(
                ui,
                &mut state.draft,
                None,
                |text| text.parse().ok(),
                |n| format!("{n}"),
            );
            if let Some(NumberEvent::Commit(value)) = event {
                state.saved = format!("{value}");
                state.commits += 1;
            }
            return true;
        }
        let field = Edit::new(Id::unique("name"), "Name");
        let field = match state.content {
            Content::Notes => field.multiline(3),
            Content::Invalid => field.error(Some("Name benötigt")),
            Content::Name
            | Content::Number(_)
            | Content::Disabled
            | Content::Rejected
            | Content::Selection
            | Content::Destructive => field,
        };
        let event = ui
            .add_enabled_ui(!matches!(state.content, Content::Disabled), |ui| {
                field.show(ui, &mut state.draft, &state.saved)
            })
            .inner;
        if event == Some(EditEvent::Commit) {
            if matches!(state.content, Content::Rejected) {
                return false;
            }
            state.saved.clone_from(&state.draft);
            state.commits += 1;
        }
        if matches!(state.content, Content::Selection) {
            let items = [
                inputs::Choice::new(0, "Text"),
                inputs::Choice::new(1, "Bild"),
            ];
            let _picked = inputs::Choices::new(Id::unique("format"), "Format", &items).combo(ui, 0);
        }
        true
    });
    if let Outcome::Chosen(key) = outcome {
        state.chosen.push(key);
    }
    state.open = outcome == Outcome::Pending && state.open;
}

fn window(os: OperatingSystem, content: Content) -> Harness<'static, State> {
    let mut host = Harness::builder().with_os(os).build_ui_state(
        draw,
        State {
            content,
            ..State::default()
        },
    );
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert!(
        host.state().open && host.state().chosen.is_empty(),
        "opening key"
    );
    host
}

#[test]
fn enter_accepts_one_change_before_requesting_the_safe_default() {
    let mut host = window(OperatingSystem::Windows, Content::Name);
    let dialog = host.get_by_role_and_label(Role::Dialog, "Einstellungen");
    assert!(dialog.accesskit_node().is_modal(), "modal dialog");
    assert!(
        host.get_by_role(Role::TextInput).is_focused(),
        "initial focus"
    );
    host.get_by_role_and_label(Role::DefaultButton, "Speichern");
    host.event(Event::Text("Entwurf".into()));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().commits, 1, "one change");
    assert_eq!(host.state().saved, "Entwurf", "accepted draft");
    assert_eq!(host.state().chosen, [0], "safe default");
    assert!(host.get_by_label("Bearbeiten").is_focused(), "return focus");
}

#[test]
fn a_popup_gets_first_refusal_of_cancel() {
    for (os, modifiers, key) in [
        (OperatingSystem::Windows, Modifiers::NONE, Key::Escape),
        (OperatingSystem::Mac, Modifiers::COMMAND, Key::Period),
    ] {
        let mut host = window(os, Content::Selection);
        host.key_press(Key::Tab);
        host.run();
        host.key_press(Key::Space);
        host.run();
        host.get_by_role(Role::ListBox);
        host.key_press_modifiers(modifiers, key);
        host.run();
        assert!(
            host.query_by_role(Role::ListBox).is_none() && host.state().open,
            "cancel popup on {os:?}"
        );
        host.key_press_modifiers(modifiers, key);
        host.run();
        assert!(
            !host.state().open && host.state().chosen.is_empty(),
            "dismiss on {os:?}"
        );
    }
}

#[test]
fn unrelated_shortcuts_and_backdrop_clicks_do_not_dismiss() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let mut host = window(os, Content::Name);
        host.key_press_modifiers(Modifiers::COMMAND, Key::Period);
        host.run();
        host.key_press_modifiers(Modifiers::SHIFT, Key::Escape);
        host.run();
        let outside = egui::pos2(1.0, 1.0);
        host.drag_at(outside);
        host.run();
        host.drop_at(outside);
        host.run();
        assert!(host.state().open, "explicit dismissal only on {os:?}");
        host.get_by_label("Abbrechen").click();
        host.run();
        assert_eq!(host.state().chosen, [1], "cancel on {os:?}");
    }
}

#[test]
fn cancelling_reverts_the_draft_before_closing_and_restoring_focus()
-> Result<(), Box<dyn std::error::Error>> {
    for (content, role) in [
        (Content::Name, Role::TextInput),
        (
            Content::Number(Scale::try_new(0.0..=10.0, 1.0)?),
            Role::SpinButton,
        ),
    ] {
        for (os, modifiers, key) in [
            (OperatingSystem::Windows, Modifiers::NONE, Key::Escape),
            (OperatingSystem::Mac, Modifiers::COMMAND, Key::Period),
        ] {
            let mut host = window(os, content);
            host.event(Event::Text("7".into()));
            host.run();
            host.key_press_modifiers(modifiers, key);
            host.run();
            assert!(
                host.state().open && host.state().draft.is_empty(),
                "reverted on {os:?}"
            );
            assert!(host.get_by_role(role).is_focused(), "field focus on {os:?}");
            host.key_press_modifiers(modifiers, key);
            host.run();
            assert!(
                !host.state().open && host.state().chosen.is_empty(),
                "dismissed on {os:?}"
            );
            assert!(
                host.get_by_label("Bearbeiten").is_focused(),
                "return focus on {os:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn enter_rejects_an_invalid_or_unaccepted_draft() -> Result<(), Box<dyn std::error::Error>> {
    let scale = Scale::try_new(0.0..=10.0, 1.0)?;
    for content in [Content::Invalid, Content::Rejected, Content::Number(scale)] {
        let mut host = window(OperatingSystem::Windows, content);
        host.event(Event::Text("unlesbar".into()));
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert!(
            host.state().open && host.state().chosen.is_empty(),
            "invalid submission"
        );
    }
    let mut host = window(OperatingSystem::Windows, Content::Number(scale));
    host.event(Event::Text("7".into()));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().commits, 1, "one numeric change");
    assert_eq!(host.state().saved, "7", "accepted number");
    assert_eq!(host.state().chosen, [0], "numeric default");
    Ok(())
}

#[test]
fn tab_cycles_in_both_directions_inside_the_form() {
    let mut host = window(OperatingSystem::Windows, Content::Name);
    for (direction, names) in [
        (Modifiers::NONE, ["Speichern", "Abbrechen", "Name"]),
        (Modifiers::SHIFT, ["Abbrechen", "Speichern", "Name"]),
    ] {
        for name in names {
            host.key_press_modifiers(direction, Key::Tab);
            host.run();
            assert!(
                host.get_by_label(name).is_focused(),
                "focus {name} via {direction:?}"
            );
        }
    }
}

#[test]
fn cancel_gets_focus_when_no_editor_is_enabled_or_the_action_is_destructive() {
    for content in [Content::Disabled, Content::Destructive] {
        let mut host = window(OperatingSystem::Windows, content);
        assert!(host.get_by_label("Abbrechen").is_focused(), "safe fallback");
        if matches!(content, Content::Destructive) {
            host.get_by_role(Role::AlertDialog);
            host.get_by_role(Role::TextInput).focus();
            host.run();
            host.key_press(Key::Enter);
            host.run();
            assert!(
                host.state().open && host.state().chosen.is_empty(),
                "no destructive default"
            );
        }
    }
}

#[test]
fn cancelling_a_preedit_does_not_confirm_or_close_the_dialog() {
    let mut host = window(OperatingSystem::Mac, Content::Name);
    host.event(Event::Ime(ImeEvent::Preedit {
        text: "Cafe".into(),
        active_range_chars: None,
    }));
    host.run();
    host.key_press_modifiers(Modifiers::COMMAND, Key::Period);
    host.run();
    assert!(
        host.state().open && host.state().draft.is_empty(),
        "reverted preedit"
    );
    assert_eq!(host.state().commits, 0, "no confirmation");
    host.key_press_modifiers(Modifiers::COMMAND, Key::Period);
    host.run();
    assert!(!host.state().open, "dismissed");
}

#[test]
fn composition_and_newlines_keep_the_form_open() {
    let mut host = window(OperatingSystem::Mac, Content::Notes);
    host.event(Event::Text("First".into()));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().draft, "First\n", "line break");
    assert!(
        host.state().open && host.state().chosen.is_empty(),
        "multiline"
    );
    let mut host = window(OperatingSystem::Mac, Content::Name);
    host.event(Event::Ime(ImeEvent::Preedit {
        text: "Cafe".into(),
        active_range_chars: None,
    }));
    host.run();
    host.input_mut()
        .events
        .push(Event::Ime(ImeEvent::Commit("Café".into())));
    host.key_down(Key::Enter);
    host.run();
    host.key_up(Key::Enter);
    host.run();
    assert!(
        host.state().open && host.state().chosen.is_empty(),
        "composition"
    );
    assert_eq!(host.state().commits, 0, "editing");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().chosen, [0], "explicit confirmation");
    assert_eq!(host.state().saved, "Café", "converted text");
}
