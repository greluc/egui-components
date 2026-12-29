//! Modal decisions with safe initial focus and scrolling for long localised commands.

use egui::accesskit::Role;
use egui::{Id, Key, TextStyle, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Density, Mode};
use flieder_egui::dialog::{self, Choice, Outcome};
use flieder_egui::{Action, Motion, appearance};

const APPLY: &str = "Änderungen an dieser Ansicht für alle geöffneten Dokumente übernehmen";
const BACK: &str = "Zurück zur vorherigen Ansicht ohne die Änderungen zu übernehmen";
const KEEP: &str = "Änderungen nur für das aktuelle Dokument behalten";

#[derive(Default)]
struct State {
    open: bool,
    destructive: bool,
    picked: Option<u8>,
}

fn draw(ui: &mut Ui, state: &mut State) {
    let palette = appearance::brand(
        ui.style_mut(),
        Mode::DarkContrast,
        Density::Touch,
        Motion::Reduced,
    );
    ui.style_mut()
        .text_styles
        .insert(TextStyle::Button, egui::FontId::proportional(28.0));
    let opener = ui.add(Action::new(Id::unique("view"), "Vorschau"));
    state.open |= opener.clicked();
    let first = if state.destructive {
        Choice::destructive(0, "Verwerfen")
    } else {
        Choice::primary(0, APPLY, &palette)
    };
    match dialog::decide(
        ui,
        &opener,
        state.open,
        "Ansicht prüfen",
        &[first, Choice::new(1, KEEP), Choice::cancel(2, BACK)],
    ) {
        Outcome::Chosen(key) => {
            state.picked = Some(key);
            state.open = false;
        }
        Outcome::Dismissed => state.open = false,
        Outcome::Pending => {}
    }
}

#[test]
fn all_wrapping_actions_are_reachable_in_a_short_modal() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(draw, State::default());
    host.get_by_label("Vorschau").click();
    host.run();
    for label in [APPLY, KEEP, BACK] {
        let button = host.get_by_role_and_label(Role::Button, label);
        let rect = button.rect();
        assert!(button.is_focused(), "{label} focused");
        assert!(
            rect.height() >= 48.0
                && rect.bottom() <= 300.0
                && rect.top() >= 0.0
                && rect.right() <= 400.0,
            "{label} visible {rect:?}"
        );
        if label != BACK {
            host.key_press(Key::Tab);
            host.run();
        }
    }
    host.key_press(Key::Escape);
    host.run();
    assert!(
        !host.state().open && host.state().picked.is_none(),
        "cancel"
    );
    assert!(host.get_by_label("Vorschau").is_focused(), "restore focus");
}

#[test]
fn enter_chooses_the_safe_primary_or_focuses_cancel_for_irreversible_actions() {
    for destructive in [false, true] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 300.0))
            .build_ui_state(
                draw,
                State {
                    destructive,
                    ..State::default()
                },
            );
        host.get_by_label("Vorschau").click();
        host.run();
        let expected = if destructive { BACK } else { APPLY };
        assert!(
            host.get_by_label(expected).is_focused(),
            "safe initial action"
        );
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().picked,
            Some(if destructive { 2 } else { 0 }),
            "safe choice"
        );
    }
}
