//! Product-independent editor contracts.
use egui::{Id, Key};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::inputs::{Channels, Completion, Edit, EditEvent, Proposition, Suggestions};
#[test]
fn masked_submission_and_escape() {
    let mut host = Harness::builder().build_ui_state(
        |ui, s: &mut (String, usize, usize)| {
            let result = Edit::new(Id::unique("field"), "Private").masked(ui, &mut s.0);
            s.1 += usize::from(result.submitted);
            s.2 += usize::from(result.event == Some(EditEvent::Revert));
        },
        (String::from("sample"), 0, 0),
    );
    host.get_by_label("Private").focus();
    host.run();
    assert!(
        !host
            .get_by_label("Private")
            .value()
            .unwrap_or_default()
            .contains("sample"),
        "masked"
    );
    host.key_press(Key::Enter);
    host.run();
    host.key_press(Key::Escape);
    host.run();
    assert_eq!((host.state().1, host.state().2), (1, 1), "one per command");
}
#[test]
fn suggestion_keys_precede_editor_commands() {
    let mut host = Harness::builder().build_ui_state(
        |ui, s: &mut (String, Vec<Completion<u8>>)| {
            let list = [Proposition::new(1, "Red"), Proposition::new(2, "Blue")];
            let result = Suggestions::new(Id::unique("editor"), "Editor").show(
                ui,
                &mut s.0,
                &list,
                "Two results",
            );
            if let Some(action) = result {
                s.1.push(action);
            }
        },
        (String::new(), Vec::new()),
    );
    host.get_by_label("Editor").focus();
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().1, [Completion::Accept(2)], "accept");
    assert!(host.state().0.is_empty(), "no newline");
    host.key_press(Key::Tab);
    host.run();
    assert_eq!(
        host.state().1.last(),
        Some(&Completion::Accept(1)),
        "tab accepts"
    );
    host.key_press_modifiers(egui::Modifiers::COMMAND, Key::Enter);
    host.run();
    assert_eq!(host.state().1.last(), Some(&Completion::Submit), "submit");
    host.event(egui::Event::Ime(egui::ImeEvent::Preedit {
        text: "Cafe".into(),
        active_range_chars: None,
    }));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().1.len(), 3, "no request during preedit");
    host.event(egui::Event::Ime(egui::ImeEvent::Commit("Café".into())));
    host.run();
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.state().1.last(),
        Some(&Completion::Dismiss),
        "list only"
    );
}
#[test]
fn reset_retains_original_channels() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut [u8; 3]| {
            let channels = Channels::new(Id::unique("rgb"), ["Red", "Green", "Blue"]);
            if let Some(next) = channels.show(ui, *state, [1, 127, 254], "Reset") {
                *state = next;
            }
        },
        [40, 50, 60],
    );
    host.get_by_label("Reset").click();
    host.run();
    assert_eq!(*host.state(), [1, 127, 254], "original");
}
