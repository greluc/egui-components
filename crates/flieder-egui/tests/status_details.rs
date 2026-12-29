//! Keyboard, touch and accessibility checks for a bounded message history.

use egui::accesskit::{Action, Role};
use egui::{
    Event, Id, Key, Modifiers, PointerButton, Rect, Shape, Style, TouchDeviceId, TouchId,
    TouchPhase, Ui, UiBuilder,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::system::Settings;
use flieder_egui::{Density, Motion, ViewTheme, status};

const NAME: &str = "Alle Meldungen";
const FIRST: &str = "Beginn";
const LONG: &str = "Bitte die vollständige Meldung mit allen Einzelheiten bis zum Ende lesen.";
const LAST: &str = "Ende";
const HEIGHT: f32 = 120.0;

fn bounds(ui: &Ui) -> Rect {
    let mut bounds = ui.ctx().content_rect();
    bounds.min.y = bounds.bottom() - HEIGHT;
    bounds
}

fn details(ui: &mut Ui, scale: &mut f32) {
    let bounds = bounds(ui);
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(bounds));
    ui.set_clip_rect(ui.ctx().content_rect());
    let view = ViewTheme::new(Palette::brand(Mode::Light), Density::Touch, Motion::Reduced);
    let settings = Settings::default()
        .with_text_scale(*scale)
        .unwrap_or_default();
    ui.set_style(settings.style(&Style::default(), view));
    status::details(ui, Id::unique("details"), NAME, &[FIRST, LONG, LAST]);
    assert!(
        bounds.expand(0.5).contains_rect(ui.min_rect()),
        "allocated {:?}",
        ui.min_rect()
    );
}

fn history() -> Harness<'static, f32> {
    Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(details, 2.25)
}

fn check_content(host: &Harness<'_, f32>) {
    let region = host.get_by_role_and_label(Role::ScrollView, NAME);
    assert!(region.is_focused(), "single focus target");
    let bounds = region.rect();
    assert!(
        bounds.top() >= 300.0 - HEIGHT && bounds.bottom() <= 300.0 && bounds.height() >= 48.0,
        "scroll bounds {bounds:?}"
    );
    let node = region.accesskit_node();
    for action in [Action::ScrollUp, Action::ScrollDown] {
        assert!(node.data().supports_action(action), "{action:?}");
    }
    for text in [FIRST, LONG, LAST] {
        let label = region.get_by_role_and_label(Role::Label, text);
        assert_eq!(label.value().as_deref(), Some(text), "complete text");
    }
    for entry in &host.output().shapes {
        if let Shape::Text(text) = &entry.shape {
            let ink = text.visual_bounding_rect().intersect(entry.clip_rect);
            assert!(
                ink.top() >= 300.0 - HEIGHT && ink.bottom() <= 300.0,
                "clipped text {ink:?}"
            );
        }
    }
}

fn visible(host: &Harness<'_, f32>, message: &str) -> bool {
    host.output().shapes.iter().any(|entry| matches!(&entry.shape, Shape::Text(text)
        if text.galley.text() == message && entry.clip_rect.contains_rect(text.visual_bounding_rect())))
}

#[test]
fn keyboard_and_assistive_actions_reach_complete_messages_after_text_resizing() {
    let mut host = history();
    host.key_press(Key::Tab);
    host.run();
    let original = host.get_by_label(FIRST).rect().height();
    let id = host
        .get_by_role_and_label(Role::ScrollView, NAME)
        .accesskit_node()
        .id();
    for scale in [2.25, 3.0] {
        *host.state_mut() = scale;
        host.step();
        check_content(&host);
        host.run();
        assert_eq!(
            host.get_by_role_and_label(Role::ScrollView, NAME)
                .accesskit_node()
                .id(),
            id,
            "same target"
        );
        assert!(visible(&host, FIRST), "first line at {scale}");
        host.key_press(Key::PageDown);
        host.run();
        assert!(!visible(&host, FIRST), "page down at {scale}");
        host.key_press(Key::PageUp);
        host.run();
        assert!(visible(&host, FIRST), "page up at {scale}");
        host.key_press(Key::End);
        host.run();
        check_content(&host);
        assert!(visible(&host, LAST), "last line at {scale}");
        host.key_press(Key::Home);
        host.run();
        assert!(visible(&host, FIRST), "home at {scale}");
    }
    assert!(
        host.get_by_label(FIRST).rect().height() > original,
        "larger type"
    );
    host.get_by_role_and_label(Role::ScrollView, NAME)
        .scroll_down();
    host.run();
    assert!(!visible(&host, FIRST), "assistive page down");
    host.get_by_role_and_label(Role::ScrollView, NAME)
        .scroll_up();
    host.run();
    assert!(visible(&host, FIRST), "assistive page up");
    host.get_by_label(LAST).scroll_to_me();
    host.run();
    assert!(
        visible(&host, LAST),
        "assistive request reveals the last label"
    );
}

#[test]
fn touch_drags_scroll_only_the_bounded_details() {
    let mut host = history();
    host.run();
    assert!(visible(&host, FIRST), "touch start");
    for (phase, y) in [
        (TouchPhase::Start, 288.0),
        (TouchPhase::Move, 260.0),
        (TouchPhase::Move, 200.0),
        (TouchPhase::End, 200.0),
    ] {
        let pos = egui::pos2(100.0, y);
        host.event(Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        });
        host.event(Event::PointerMoved(pos));
        if phase != TouchPhase::Move {
            host.event(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: phase == TouchPhase::Start,
                modifiers: Modifiers::NONE,
            });
        }
        host.step();
    }
    assert!(!visible(&host, FIRST), "drag crossed the first line");
}
