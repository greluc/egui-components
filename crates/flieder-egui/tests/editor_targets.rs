//! Public text input targets, insertion feedback and cancellation.

use egui::accesskit::Role;
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Event, Id, ImeEvent, Key, Modifiers, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::inputs::{Edit, EditEvent};

#[derive(Default)]
struct Draft {
    text: String,
    rejected: usize,
    decisions: Vec<EditEvent>,
    submitted: usize,
}

fn pattern() -> Edit<'static> {
    Edit::new(Id::unique("pattern"), "Pattern").char_limit(5)
}

fn window() -> Harness<'static, Draft> {
    let mut host = Harness::new_ui_state(
        |ui, state: &mut Draft| {
            let output = pattern().show_editor(ui, &mut state.text, "*.xml");
            state.rejected += usize::from(output.rejected);
            state.decisions.extend(output.decision.event);
            state.submitted += usize::from(output.decision.submitted);
        },
        Draft {
            text: "*.xml".to_owned(),
            ..Draft::default()
        },
    );
    pattern().target().request_focus(&host.ctx);
    host.run();
    host
}

#[test]
fn target_matches_focus_of_the_native_editor() {
    let mut host = window();
    let target = pattern().target();
    assert!(target.has_focus(&host.ctx), "input initially focused");
    host.input_mut().focused = false;
    host.run();
    assert!(!target.has_focus(&host.ctx), "window lost focus");
    host.input_mut().focused = true;
    target.request_focus(&host.ctx);
    host.run();
    assert!(target.has_focus(&host.ctx), "window regained focus");
}

#[test]
fn rejected_text_keeps_an_existing_suffix() {
    let mut host = window();
    let target = pattern().target();
    target.select(&host.ctx, CCursorRange::one(CCursor::new(0)));
    host.event(Event::Paste("ü".into()));
    host.run();
    assert_eq!(host.state().text, "*.xml", "existing suffix");
    assert_eq!(host.state().rejected, 1, "one rejection");
    assert!(host.state().decisions.is_empty(), "no commit");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().submitted, 1, "unchanged Enter");
    assert!(
        host.state().decisions.is_empty(),
        "no validation of identical text"
    );
}

#[test]
fn selection_replacement_can_be_undone_and_reverted() {
    let mut host = window();
    let target = pattern().target();
    let selection = CCursorRange::two(CCursor::new(0), CCursor::new(1));
    target.select(&host.ctx, selection);
    assert_eq!(
        target.selection(&host.ctx),
        Some(selection),
        "selection set"
    );
    host.event(Event::Paste("üX".into()));
    host.run();
    assert_eq!(host.state().text, "ü.xml", "prefix only");
    assert_eq!(host.state().rejected, 1, "one clipped paste");
    host.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    host.run();
    assert_eq!(host.state().text, "*.xml", "undo");
    target.select(&host.ctx, selection);
    host.event(Event::Text("β".into()));
    host.run();
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.state().decisions,
        [EditEvent::Revert],
        "one cancellation"
    );
    assert_eq!(host.state().text, "*.xml", "initial value restored");
    assert!(target.has_focus(&host.ctx), "retains focus");
    target.select(&host.ctx, selection);
    host.event(Event::Text("Z".into()));
    host.run();
    assert_eq!(host.state().text, "Z.xml", "re-entry");
}

#[test]
fn preedit_and_commit_preserve_unselected_characters() {
    let mut host = window();
    pattern().target().select(
        &host.ctx,
        CCursorRange::two(CCursor::new(0), CCursor::new(1)),
    );
    host.event(Event::Ime(ImeEvent::Preedit {
        text: "üø".into(),
        active_range_chars: Some(0..2),
    }));
    host.run();
    assert_eq!(host.state().text, "ü.xml", "limited preedit");
    host.event(Event::Ime(ImeEvent::Commit("Äé".into())));
    host.run();
    assert_eq!(host.state().text, "Ä.xml", "single scalar retained");
    assert_eq!(
        host.state().rejected,
        2,
        "feedback for each overflowing edit"
    );
    assert!(
        host.state().decisions.is_empty(),
        "composition is not form submission"
    );
}

#[test]
fn masked_rejection_reaches_only_the_host() -> Result<(), &'static str> {
    let item = Edit::new(Id::unique("masked"), "Masked").char_limit(2);
    let mut host = Harness::new_ui_state(
        move |ui, state: &mut Draft| {
            let output = item.masked_editor(ui, &mut state.text);
            state.rejected += usize::from(output.rejected);
            state.decisions.extend(output.decision.event);
        },
        Draft::default(),
    );
    let target = item.target();
    target.request_focus(&host.ctx);
    host.run();
    host.event(Event::Paste("üXY".into()));
    host.run();
    assert_eq!(host.state().rejected, 1, "masked rejection");
    assert_eq!(host.state().text.chars().count(), 2, "length only");
    let field = host.get_by_role_and_label(Role::PasswordInput, "Masked");
    assert!(
        !field.value().unwrap_or_default().contains("üX"),
        "masked accessibility value"
    );
    for entry in &host.output().shapes {
        if let Shape::Text(text) = &entry.shape {
            assert!(!text.galley.text().contains("üX"), "masked rendering");
        }
    }
    let state = TextEditState::load(&host.ctx, target.id()).ok_or("editor state missing")?;
    let cursor = CCursorRange::one(CCursor::new(0));
    assert!(
        !state.undoer().has_undo(&(cursor, String::new())),
        "no persistent plain text history"
    );
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.state().decisions,
        [EditEvent::Revert],
        "host restores masked value"
    );
    Ok(())
}
