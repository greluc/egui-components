//! Toasts preserve the order, identity and focus of user-initiated work.

use std::time::Duration;

use egui::accesskit::{Live, Role};
use egui::{Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::status::{Queue, ToastOutcome};
use flieder_egui::{Action, Density, Motion, appearance};

const MESSAGE: &str = "The file has been exported.";
const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct State {
    queue: Queue,
    closed: Vec<ToastOutcome>,
}

fn window() -> Harness<'static, State> {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, state: &mut State| {
                let _palette =
                    appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
                ui.add(Action::new(Id::unique("editor"), "Editor"));
                if let Some(outcome) =
                    state
                        .queue
                        .show_toast(ui, Id::unique("messages"), "Close", TIMEOUT)
                    && outcome != ToastOutcome::Visible
                {
                    state.closed.push(outcome);
                }
            },
            State::default(),
        );
    host.key_press(Key::Tab);
    host.run();
    host.state_mut().queue.push(MESSAGE);
    host.run();
    host
}

fn advance(host: &mut Harness<'_, State>, seconds: f64) {
    let now = host.ctx.input(|input| input.time);
    host.input_mut().time = Some(now + seconds);
    host.step();
    host.input_mut().time = None;
    host.run();
}

#[test]
fn equally_worded_toasts_each_get_their_own_time_and_live_node() {
    let mut host = window();
    host.state_mut().queue.push(MESSAGE);
    let first = host.get_by_role_and_label(Role::Status, MESSAGE);
    let first_id = first.accesskit_node().id();
    assert_eq!(
        first.accesskit_node().live(),
        Live::Polite,
        "one polite message"
    );
    assert!(
        host.get_by_label("Editor").is_focused(),
        "opening leaves focus alone"
    );
    advance(&mut host, 4.0);
    assert_eq!(
        first_id,
        host.get_by_label(MESSAGE).accesskit_node().id(),
        "the first toast is still present"
    );
    advance(&mut host, 1.5);
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Expired],
        "only the first occurrence expired"
    );
    let second = host.get_by_role_and_label(Role::Status, MESSAGE);
    assert_ne!(
        first_id,
        second.accesskit_node().id(),
        "the second occurrence has a new identity"
    );
    advance(&mut host, 5.5);
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Expired, ToastOutcome::Expired],
        "independent lifetimes"
    );
    assert!(host.query_by_role(Role::Status).is_none(), "queue drained");
}

#[test]
fn the_clock_pauses_over_the_whole_toast_and_resumes_with_the_remaining_time() {
    let mut host = window();
    advance(&mut host, 3.0);
    host.get_by_label(MESSAGE).hover();
    host.run();
    advance(&mut host, 60.0);
    assert!(
        host.state().closed.is_empty(),
        "the message pauses the timer"
    );
    host.get_by_label("Close").hover();
    host.run();
    advance(&mut host, 60.0);
    assert!(
        host.state().closed.is_empty(),
        "the close button pauses the same timer"
    );
    host.get_by_label("Editor").hover();
    host.run();
    assert!(host.state().closed.is_empty(), "resumes at pointer exit");
    advance(&mut host, 0.5);
    assert!(
        host.state().closed.is_empty(),
        "time under the pointer is excluded"
    );
    advance(&mut host, 2.0);
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Expired],
        "resume without restarting"
    );
}

#[test]
fn explicit_focus_pauses_expiry_and_escape_returns_to_the_editor() {
    let mut host = window();
    host.state_mut().queue.focus_toast();
    host.run();
    assert!(
        host.get_by_label("Close").is_focused(),
        "the close button takes focus on request"
    );
    advance(&mut host, 60.0);
    assert!(host.state().closed.is_empty(), "focus holds the message");
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Dismissed],
        "Escape closes once"
    );
    assert!(
        host.get_by_label("Editor").is_focused(),
        "restore earlier focus"
    );
    assert!(host.query_by_role(Role::Status).is_none(), "dismissed");
}

#[test]
fn escape_on_the_first_frame_after_focus_returns_to_the_editor() {
    let mut host = window();
    host.state_mut().queue.focus_toast();
    host.step();
    assert!(host.get_by_label("Close").is_focused(), "immediate focus");
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Dismissed],
        "first Escape closes"
    );
    assert!(
        host.get_by_label("Editor").is_focused(),
        "restore earlier focus"
    );
}

#[test]
fn closing_the_first_toast_does_not_also_close_its_successor() {
    let mut host = window();
    host.state_mut().queue.push(MESSAGE);
    host.get_by_label("Close").click();
    host.run();
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Dismissed],
        "pointer closes once"
    );
    assert!(
        host.get_by_label("Close").rect().is_positive(),
        "the second toast appears"
    );
    host.state_mut().queue.focus_toast();
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().closed,
        [ToastOutcome::Dismissed, ToastOutcome::Dismissed],
        "Enter closes once"
    );
    assert!(
        host.query_by_role(Role::Status).is_none(),
        "both messages dismissed"
    );
}

#[test]
fn a_long_toast_leaves_the_close_button_visible_at_triple_text_size() {
    use egui::{FontId, Pos2, Rect};
    use flieder_egui::design::metrics;

    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 300.0));
    let message =
        "Die Daten wurden exportiert. Die vorherige Sicherung bleibt in deinem Ordner erhalten.";
    for mode in Mode::ALL {
        let mut queue = Queue::default();
        queue.push(message);
        queue.focus_toast();
        let builder = Harness::builder()
            .with_size(screen.size())
            .with_pixels_per_point(2.0);
        #[cfg(feature = "noto-sans")]
        let builder = builder.with_context_setup(|ctx| {
            use egui::FontDefinitions;
            use flieder_egui::typography;

            let mut fonts = FontDefinitions::default();
            typography::install(&mut fonts);
            ctx.set_fonts(fonts);
        });
        let mut host = builder.build_ui_state(
            |ui, queue: &mut Queue| {
                let _palette =
                    appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                ui.style_mut().override_font_id =
                    Some(FontId::proportional(3.0 * f32::from(metrics::BODY)));
                let _outcome = queue.show_toast(ui, Id::unique("updates"), "Schließen", TIMEOUT);
            },
            queue,
        );
        host.run();
        let close = host.get_by_role_and_label(Role::Button, "Schließen");
        assert!(close.is_focused(), "initial focus request in {mode:?}");
        assert!(
            screen.contains_rect(close.rect().expand(3.0)),
            "visible target {:?} in {mode:?}",
            close.rect()
        );
        let body = host.get_by_role_and_label(Role::Status, message).rect();
        assert!(
            body.top() >= close.rect().bottom() && body.top() < screen.bottom(),
            "message starts within the toast at {body:?}"
        );
        host.key_press(Key::End);
        host.run();
        let body = host.get_by_role_and_label(Role::Status, message).rect();
        assert!(
            body.bottom() <= screen.bottom(),
            "the end can be read below the action"
        );
    }
}

#[test]
fn queued_or_visible_toasts_keep_the_focus_route() {
    let mut host = window();
    assert!(!host.state().queue.is_empty(), "visible");
    host.state_mut().queue.push(MESSAGE);
    host.get_by_label("Close").click();
    host.run();
    assert!(!host.state().queue.is_empty(), "second survives dismissal");
    host.hover_at(egui::pos2(1.0, 1.0));
    host.run();
    advance(&mut host, 6.0);
    assert!(host.state().queue.is_empty(), "expired");
}
