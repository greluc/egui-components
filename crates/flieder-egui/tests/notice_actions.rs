//! A persistent notice announces one message and keeps independent, stable actions.

use egui::accesskit::{Live, Role};
use egui::{FontId, Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, metrics};
use flieder_egui::inputs::Choice;
use flieder_egui::{Density, Motion, Notice, Severity, appearance};

const MESSAGE: &str = "The preview is unavailable.";
const GROUP: &str = "Preview options";
const RETRY: &str = "Try again";
const CANCEL: &str = "Keep the original";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Reply {
    Retry,
    Keep,
}

#[derive(Default)]
struct State {
    focus: bool,
    reverse: bool,
    chosen: Vec<Reply>,
}

fn draw(ui: &mut Ui, state: &mut State, mode: Mode) {
    let palette = appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
    ui.style_mut().override_font_id = Some(FontId::proportional(3.0 * f32::from(metrics::BODY)));
    let _start = ui.button("Start");
    let mut choices = [
        Choice::new(Reply::Retry, RETRY),
        Choice::new(Reply::Keep, CANCEL),
    ];
    if state.reverse {
        choices.reverse();
    }
    let style = appearance::notice(&palette, Severity::Warning);
    let mut notice = Notice::new(MESSAGE, Severity::Warning, style).with_id(Id::unique("preview"));
    if std::mem::take(&mut state.focus) {
        notice = notice.focus_first();
    }
    state
        .chosen
        .extend(notice.show_actions(ui, GROUP, &choices));
}

#[test]
fn a_disabled_answer_is_skipped_when_focusing_the_notice() {
    let mut pending = true;
    let mut host = Harness::new_ui_state(
        move |ui, chosen: &mut Vec<Reply>| {
            let palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            let style = appearance::notice(&palette, Severity::Error);
            let mut notice =
                Notice::new(MESSAGE, Severity::Error, style).with_id(Id::unique("actions"));
            if std::mem::take(&mut pending) {
                notice = notice.focus_first();
            }
            let replies = [
                Choice::new(Reply::Retry, RETRY).disabled(),
                Choice::new(Reply::Keep, CANCEL),
            ];
            chosen.extend(notice.show_actions(ui, GROUP, &replies));
        },
        Vec::new(),
    );
    assert!(
        host.get_by_label(CANCEL).is_focused(),
        "first enabled action"
    );
    let retry = host.get_by_label(RETRY);
    assert!(retry.accesskit_node().is_disabled(), "disabled action");
    retry.click_accesskit();
    host.run();
    assert!(host.state().is_empty(), "disabled action cannot dispatch");
    assert_eq!(
        host.get_by_role(Role::Alert).accesskit_node().live(),
        Live::Assertive,
        "error priority"
    );
}

#[test]
fn an_answer_keeps_its_identity_across_reordering_and_only_the_message_is_live() {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size(egui::vec2(260.0, 1200.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(|ui, state| draw(ui, state, mode), State::default());
        host.key_press(Key::Tab);
        host.run();
        assert!(
            host.get_by_label("Start").is_focused(),
            "the notice leaves focus alone"
        );
        let group = host.get_by_role_and_label(Role::Group, GROUP);
        assert_eq!(
            group.accesskit_node().live(),
            Live::Off,
            "actions stay outside the live region"
        );
        let message = group.get_by_role_and_label(Role::Status, MESSAGE);
        assert_eq!(
            message.accesskit_node().live(),
            Live::Polite,
            "one announcement"
        );
        let message_id = message.accesskit_node().id();
        let retry = group.get_by_label(RETRY).rect();
        let keep = group.get_by_label(CANCEL).rect();
        assert!(!retry.intersects(keep), "disjoint targets");
        assert!(
            retry.right() <= 260.0 && keep.right() <= 260.0,
            "wrapped choices"
        );
        host.state_mut().focus = true;
        host.run();
        assert!(
            host.get_by_label(RETRY).is_focused(),
            "target the first answer"
        );
        host.key_press(Key::Tab);
        host.run();
        let second = host.get_by_label(CANCEL);
        assert!(
            second.is_focused(),
            "second answer is independently reachable"
        );
        let identity = second.accesskit_node().id();
        host.state_mut().reverse = true;
        host.run();
        let first = host.get_by_label(CANCEL);
        assert_eq!(first.accesskit_node().id(), identity, "stable action");
        assert!(first.is_focused(), "reordering preserves focus");
        assert_eq!(
            host.get_by_label(MESSAGE).accesskit_node().id(),
            message_id,
            "stable announcement"
        );
        host.key_press(Key::Enter);
        host.run();
        host.get_by_label(RETRY).click();
        host.run();
        assert_eq!(
            host.state().chosen,
            [Reply::Keep, Reply::Retry],
            "one stable key per response"
        );
    }
}
