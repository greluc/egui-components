//! Permanent input names, IME handling, correction links and selection.

use egui::accesskit::{Action, Invalid, Live, Role};
use egui::os::OperatingSystem;
use egui::{Event, Id, ImeEvent, Key, Modifiers, OutputCommand, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Edit, EditEvent};
use flieder_egui::{Motion, appearance};

#[derive(Default)]
struct Form {
    saved: String,
    draft: String,
    commits: usize,
    invalid: bool,
    german: bool,
}

fn form(ui: &mut Ui, state: &mut Form) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    let name = if state.german {
        "Name des Ordners"
    } else {
        "Folder name"
    };
    let edit = Edit::new(Id::unique("name"), name)
        .hint("One line")
        .error(state.invalid.then_some("Enter a name"));
    if edit.show(ui, &mut state.draft, &state.saved) == Some(EditEvent::Commit) {
        state.saved.clone_from(&state.draft);
        state.commits += 1;
    }
    Edit::new(Id::unique("owner"), "Owner").read_only(ui, "Jo Smith");
}

#[test]
fn command_period_discards_only_a_mac_draft() {
    for os in [
        OperatingSystem::Mac,
        OperatingSystem::Windows,
        OperatingSystem::Nix,
    ] {
        let mut host = Harness::builder()
            .with_os(os)
            .build_ui_state(form, Form::default());
        host.key_press(Key::Tab);
        host.run();
        host.event(Event::Text("Draft".into()));
        host.run();
        host.key_press_modifiers(Modifiers::COMMAND, Key::Period);
        host.run();
        let expected = if os == OperatingSystem::Mac {
            ""
        } else {
            "Draft"
        };
        assert_eq!(host.state().draft, expected, "draft on {os:?}");
        assert_eq!(host.state().commits, 0, "no commit on {os:?}");
        assert!(
            host.get_by_label("Folder name").is_focused(),
            "field focus on {os:?}"
        );
    }
}

#[test]
fn assistive_text_submission_requires_an_enabled_editor_but_no_focus() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut Form| {
            ui.add_enabled_ui(!state.invalid, |ui| form(ui, state));
        },
        Form::default(),
    );
    host.get_by_role_and_label(Role::TextInput, "Folder name")
        .set_text_value_accesskit("Review");
    host.run();
    assert_eq!(host.state().saved, "Review", "whole value submitted");
    assert_eq!(host.state().commits, 1, "once");
    host.state_mut().invalid = true;
    host.run();
    let field = host.get_by_role_and_label(Role::TextInput, "Folder name");
    assert!(
        !field
            .accesskit_node()
            .data()
            .supports_action(Action::SetValue),
        "disabled"
    );
    field.set_text_value_accesskit("Unavailable");
    host.run();
    assert_eq!(host.state().draft, "Review", "disabled input unchanged");
}

#[test]
fn multiline_enter_inserts_a_break_and_leaving_submits_once() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut Form| {
            if Edit::new(Id::unique("notes"), "Notes").multiline(3).show(
                ui,
                &mut state.draft,
                &state.saved,
            ) == Some(EditEvent::Commit)
            {
                state.commits += 1;
                state.saved.clone_from(&state.draft);
            }
            Edit::new(Id::unique("owner"), "Owner").read_only(ui, "Jo Smith");
            assert!(
                !ui.input(|input| input.key_pressed(Key::Enter)),
                "notes consume Enter"
            );
        },
        Form::default(),
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role(Role::MultilineTextInput).is_focused(),
        "notes"
    );
    host.event(Event::Text("First".into()));
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().commits, 0, "new line");
    host.get_by_role_and_label(Role::TextInput, "Owner").click();
    host.run();
    assert_eq!(host.state().commits, 1, "click elsewhere commits");
    assert_eq!(host.state().saved, "First\n", "line break");
}

#[test]
fn label_hint_and_error_link_remain_stable_through_relabelling() {
    let mut host = Harness::builder().build_ui_state(form, Form::default());
    host.key_press(Key::Tab);
    host.run();
    let node = host.get_by_role_and_label(Role::TextInput, "Folder name");
    let id = node.accesskit_node().id();
    assert_eq!(
        node.accesskit_node().description().as_deref(),
        Some("One line"),
        "hint"
    );
    host.state_mut().german = true;
    host.state_mut().invalid = true;
    host.run();
    let node = host.get_by_role_and_label(Role::TextInput, "Name des Ordners");
    assert_eq!(node.accesskit_node().id(), id, "stable identity");
    assert!(node.is_focused(), "change language while editing");
    let error = host.get_by_label("Enter a name");
    assert_eq!(
        error.accesskit_node().live(),
        Live::Polite,
        "announce correction"
    );
    assert_eq!(
        node.accesskit_node().data().invalid(),
        Some(Invalid::True),
        "invalid"
    );
    let linked = node.accesskit_node().data().error_message();
    assert_eq!(
        linked,
        Some(error.accesskit_node().locate().0),
        "linked correction"
    );
    assert_eq!(
        node.accesskit_node().description().as_deref(),
        Some("One line\nEnter a name"),
        "hint plus correction"
    );
}

#[test]
fn ime_enter_commits_composition_then_explicit_enter_submits_once() {
    let mut host = Harness::builder().build_ui_state(form, Form::default());
    host.key_press(Key::Tab);
    host.run();
    host.event(Event::Ime(ImeEvent::Preedit {
        text: "Cafe".into(),
        active_range_chars: None,
    }));
    host.run();
    assert_eq!(host.state().draft, "Cafe", "preedit visible");
    host.state_mut().german = true;
    host.input_mut()
        .events
        .push(Event::Ime(ImeEvent::Commit("Café".into())));
    host.key_down(Key::Enter);
    host.run();
    host.key_up(Key::Enter);
    host.run();
    assert_eq!(host.state().draft, "Café", "converted value");
    assert_eq!(host.state().commits, 0, "no form submission");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().commits, 1, "explicit commit");
    assert!(
        host.get_by_label("Name des Ordners").is_focused(),
        "keep focus"
    );
    host.event(Event::Text("x".into()));
    host.run();
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(host.state().draft, "Café", "restore value");
    assert_eq!(host.state().commits, 1, "no duplicate on escape");
}

#[test]
fn read_only_editor_supports_copy_without_mutation() {
    let mut host = Harness::builder().build_ui_state(form, Form::default());
    host.key_press(Key::Tab);
    host.run();
    host.event(Event::Text("Review".into()));
    host.run();
    host.key_press(Key::Tab);
    host.run();
    assert_eq!(host.state().commits, 1, "commit on leaving");
    let owner = host.get_by_role_and_label(Role::TextInput, "Owner");
    assert!(
        owner.is_focused() && owner.accesskit_node().data().is_read_only(),
        "read only"
    );
    assert!(
        !owner
            .accesskit_node()
            .data()
            .supports_action(Action::SetValue),
        "no editable action"
    );
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    host.event(Event::Copy);
    host.step();
    assert!(
        host.output()
            .platform_output
            .commands
            .iter()
            .any(|command| matches!(command, OutputCommand::CopyText(text) if text == "Jo Smith")),
        "selection copied"
    );
    host.event(Event::Text("changed".into()));
    host.run();
    assert_eq!(
        host.get_by_label("Owner")
            .accesskit_node()
            .value()
            .as_deref(),
        Some("Jo Smith"),
        "no mutation"
    );
}
