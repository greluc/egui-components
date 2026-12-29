//! Exercise labelled settings, persistent answers and timed feedback without a native window.

use std::time::Duration;

use egui::accesskit::Toggled;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Choice, Setting};
use flieder_egui::status::{Queue, ToastOutcome};
use flieder_egui::{Motion, Notice, Severity, appearance};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Answer {
    Keep,
    Restore,
}

struct View {
    rows: Toggled,
    reduced: bool,
    answer: Option<Answer>,
    focus_notice: bool,
    updates: Queue,
}

fn draw(ui: &mut Ui, view: &mut View) {
    let motion = if view.reduced {
        Motion::Reduced
    } else {
        Motion::Standard
    };
    let palette = appearance::brand(ui.style_mut(), Mode::Light, Density::Touch, motion);
    let id = Id::unique("preferences");
    let rows = Setting::new(id.with("rows"), "Show all rows")
        .with_hint(Some("Include rows outside the current filter."));
    if let Some(selected) = rows.check(ui, view.rows) {
        view.rows = selected.into();
    }
    let movement = Setting::new(id.with("movement"), "Reduce motion")
        .with_hint(Some("Changes take effect immediately."));
    if let Some(selected) = movement.switch(ui, view.reduced) {
        view.reduced = selected;
    }

    if view.answer.is_none() {
        let answers = [
            Choice::new(Answer::Keep, "Keep changes"),
            Choice::new(Answer::Restore, "Restore defaults"),
        ];
        let style = appearance::notice(&palette, Severity::Warning);
        let mut notice = Notice::new("This view has local changes.", Severity::Warning, style)
            .with_id(id.with("changes"));
        if std::mem::take(&mut view.focus_notice) {
            notice = notice.focus_first();
        }
        if let Some(answer) = notice.show_actions(ui, "View preferences", &answers) {
            view.answer = Some(answer);
            if answer == Answer::Restore {
                view.rows = Toggled::False;
                view.reduced = false;
            }
            view.updates.push("View preferences applied.");
        }
    }
    let _outcome: Option<ToastOutcome> =
        view.updates
            .show_toast(ui, id.with("updates"), "Dismiss", Duration::from_secs(8));
}

fn main() {
    let mut host = Harness::new_ui_state(
        draw,
        View {
            rows: Toggled::Mixed,
            reduced: false,
            answer: None,
            focus_notice: false,
            updates: Queue::default(),
        },
    );
    for key in [Key::Tab, Key::Space, Key::Tab, Key::Space] {
        host.key_press(key);
        host.run();
    }
    assert_eq!(host.state().rows, Toggled::True, "select all rows");
    assert!(host.state().reduced, "apply the switch");
    host.state_mut().focus_notice = true;
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().answer,
        Some(Answer::Keep),
        "identify the chosen answer"
    );
    host.state_mut().updates.focus_toast();
    host.run();
    assert!(
        host.get_by_label("Dismiss").is_focused(),
        "target the toast"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(host.query_by_label("Dismiss").is_none(), "close the toast");
}
