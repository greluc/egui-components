//! Public geometry and interaction checks for a movable label.

use egui::accesskit::{Action, Role};
use egui::{
    Event, Id, Key, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, Ui, Vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Change, Position, PositionPreview};

struct Model {
    enabled: bool,
    id: Option<&'static str>,
    position: Position,
    origin: Pos2,
    size: Vec2,
    events: Vec<Change<Position>>,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            enabled: true,
            id: Some("location"),
            position: Position::new(0.25, 0.75),
            origin: Pos2::ZERO,
            size: egui::vec2(400.0, 160.0),
            events: Vec::new(),
        }
    }
}

fn draw(ui: &mut Ui, model: &mut Model) {
    if !model.enabled {
        ui.disable();
    }
    model.origin = ui.cursor().min;
    let Some(id) = model.id else {
        return;
    };
    let preview =
        PositionPreview::new(Id::unique(id), "Across", "Down").marker_size(egui::vec2(80.0, 40.0));
    if let Some(event) = preview.show(ui, model.size, model.position, "Tag", |n| format!("{n:.2}"))
    {
        model.events.push(event);
    }
}

const fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn grab(host: &mut Harness<'_, Model>) -> Pos2 {
    let origin = host.state().origin;
    let from = host.get_by_label("Tag").rect().min + egui::vec2(12.0, 8.0);
    host.event(Event::PointerMoved(from));
    host.event(button(from, true));
    host.step();
    origin
}

#[test]
fn the_grab_point_stays_under_the_pointer_until_the_last_release_sample() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    let origin = grab(&mut host);
    assert!(host.state().events.is_empty(), "no jump on press");
    host.event(Event::PointerMoved(origin + egui::vec2(172.0, 38.0)));
    host.step();
    let preview = Change::Preview(Position::new(0.5, 0.25));
    assert_eq!(host.state().events, [preview], "offset from marker corner");
    assert_eq!(
        host.get_by_label("Tag").rect().min - origin,
        egui::vec2(160.0, 30.0),
        "draft shown"
    );
    host.event(button(origin + egui::vec2(450.0, -40.0), false));
    host.run();
    host.step();
    assert_eq!(
        host.state().events,
        [
            preview,
            Change::Commit {
                value: Position::new(1.0, 0.0),
                changed: true
            }
        ],
        "one final value outside the area"
    );
    assert_eq!(
        host.get_by_label("Tag").rect().min - origin,
        egui::vec2(80.0, 90.0),
        "host declined"
    );
}

#[test]
fn losing_input_reverts_the_drag_and_ignores_a_late_release() {
    for cancel in [
        Event::PointerGone,
        Event::WindowFocused(false),
        Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(2),
            phase: TouchPhase::Start,
            pos: Pos2::ZERO,
            force: None,
        },
        button(egui::pos2(108.0, 110.0), true),
    ] {
        let mut host = Harness::builder().build_ui_state(draw, Model::default());
        let origin = grab(&mut host);
        host.event(Event::PointerMoved(origin + egui::vec2(172.0, 38.0)));
        host.event(cancel.clone());
        host.event(button(origin, false));
        host.run();
        assert_eq!(
            host.state().events,
            [Change::Preview(Position::new(0.5, 0.25)), Change::Revert],
            "abort on {cancel:?}"
        );
    }
}

#[test]
fn closing_or_replacing_a_control_drops_its_capture() {
    for replacement in [None, Some("other")] {
        let mut host = Harness::builder().build_ui_state(draw, Model::default());
        let origin = grab(&mut host);
        host.event(Event::PointerMoved(origin + egui::vec2(172.0, 38.0)));
        host.step();
        host.state_mut().id = replacement;
        host.step();
        host.state_mut().id = Some("location");
        host.event(button(origin, false));
        host.run();
        assert_eq!(
            host.state().events,
            [Change::Preview(Position::new(0.5, 0.25))],
            "the removed owner clears its own draft"
        );
        assert_eq!(
            host.get_by_label("Tag").rect().min - origin,
            egui::vec2(80.0, 90.0),
            "reopening shows the host value"
        );
    }
}

#[test]
fn keyboard_previews_are_reversible_and_keep_tab_order() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Slider, "Across")
            .is_focused(),
        "first axis"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    let x = host.get_by_role_and_label(Role::Slider, "Across");
    assert_eq!(
        x.accesskit_node().data().value(),
        Some("0.26"),
        "formatted draft"
    );
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.get_by_role_and_label(Role::Slider, "Across")
            .accesskit_node()
            .data()
            .value(),
        Some("0.25"),
        "restore on escape"
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Slider, "Down")
            .is_focused(),
        "second axis"
    );
    host.key_press(Key::ArrowDown);
    host.run();
    host.key_press(Key::End);
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    let bottom = Position::new(0.25, 1.0);
    assert_eq!(
        host.state().events,
        [
            Change::Preview(Position::new(0.26, 0.75)),
            Change::Revert,
            Change::Preview(Position::new(0.25, 0.76)),
            Change::Preview(bottom),
            Change::Commit {
                value: bottom,
                changed: false
            },
        ],
        "physical direction, bounds and a single decision"
    );
}

#[test]
fn invalid_host_values_are_bounded_without_editing() {
    assert_eq!(
        Position::new(f32::NAN, f32::INFINITY),
        Position::default(),
        "invalid coordinates fall back independently"
    );
    assert_eq!(
        Position::new(-1.0, 3.0),
        Position::new(0.0, 1.0),
        "finite coordinates are bounded"
    );
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    host.state_mut().size = egui::vec2(f32::NAN, f32::INFINITY);
    host.run();
    assert!(
        host.state().events.is_empty(),
        "invalid dimensions cannot save a position"
    );
}

#[test]
fn the_two_axes_share_one_row_when_both_tracks_fit() {
    let host = Harness::builder()
        .with_size(egui::vec2(540.0, 480.0))
        .build_ui_state(draw, Model::default());
    let x = host.get_by_role_and_label(Role::Slider, "Across").rect();
    let y = host.get_by_role_and_label(Role::Slider, "Down").rect();
    assert!(
        x.right() < y.left() && x.y_range().intersects(y.y_range()),
        "both axes remain visible in a short view"
    );
}

#[test]
fn egui_revoking_pointer_capture_aborts_the_drag() {
    for delay in [false, true] {
        let mut host = Harness::builder().build_ui_state(draw, Model::default());
        let origin = grab(&mut host);
        host.event(Event::PointerMoved(origin + egui::vec2(172.0, 38.0)));
        host.step();
        host.ctx.stop_dragging();
        if delay {
            host.step();
        }
        host.event(button(origin, false));
        host.run();
        assert_eq!(
            host.state().events,
            [Change::Preview(Position::new(0.5, 0.25)), Change::Revert],
            "capture lost, intervening pass: {delay}"
        );
    }
}

#[test]
fn scaled_and_shifted_previews_clamp_all_four_edges() {
    for zoom in [1.0, 1.5, 2.0] {
        let mut host = Harness::builder()
            .with_pixels_per_point(zoom)
            .build_ui_state(
                |ui, model| {
                    ui.add_space(60.0);
                    ui.indent("inset", |ui| draw(ui, model));
                },
                Model::default(),
            );
        let origin = grab(&mut host);
        assert!(origin.x > 10.0 && origin.y >= 60.0, "offset preview");
        for (x, y, expected) in [
            (172.0, 38.0, Position::new(0.5, 0.25)),
            (-1.0, 38.0, Position::new(0.0, 0.25)),
            (172.0, -4.0, Position::new(0.5, 0.0)),
            (470.0, 38.0, Position::new(1.0, 0.25)),
            (172.0, 240.0, Position::new(0.5, 1.0)),
        ] {
            host.event(Event::PointerMoved(origin + egui::vec2(x, y)));
            host.run();
            assert_eq!(
                host.state().events.last(),
                Some(&Change::Preview(expected)),
                "at {zoom}x, {x} by {y}"
            );
        }
        host.state_mut().size = egui::vec2(180.0, 100.0);
        host.step();
        assert_eq!(
            host.state().events.len(),
            5,
            "resize does not move the draft"
        );
        host.event(button(origin + egui::vec2(172.0, 240.0), false));
        host.run();
        assert_eq!(
            host.state().events.last(),
            Some(&Change::Commit {
                value: Position::new(0.5, 1.0),
                changed: false
            }),
            "release at unchanged pointer"
        );
    }
}

#[test]
fn an_oversized_marker_only_loses_the_axis_without_travel() {
    for (size, expected) in [
        (egui::vec2(60.0, 160.0), Position::new(0.0, 0.25)),
        (egui::vec2(400.0, 30.0), Position::new(0.5, 0.0)),
        (egui::vec2(60.0, 30.0), Position::default()),
    ] {
        let mut host = Harness::builder().build_ui_state(
            draw,
            Model {
                size,
                ..Model::default()
            },
        );
        let origin = grab(&mut host);
        host.event(button(origin + egui::vec2(172.0, 38.0), false));
        host.run();
        assert_eq!(
            host.state().events,
            [Change::Commit {
                value: expected,
                changed: true
            }],
            "inner size {size}"
        );
    }
}

#[test]
fn disabling_reverts_and_rejects_late_keyboard_and_accesskit_input() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    let origin = grab(&mut host);
    host.event(Event::PointerMoved(origin + egui::vec2(172.0, 38.0)));
    host.step();
    host.state_mut().enabled = false;
    host.step();
    for axis in host.query_all_by_role(Role::Slider) {
        let data = axis.accesskit_node().data();
        assert!(data.is_disabled(), "disabled axis");
        for action in [Action::SetValue, Action::Increment, Action::Decrement] {
            assert!(!data.supports_action(action), "suppress {action:?}");
        }
        axis.increment_accesskit();
    }
    host.key_press(Key::ArrowUp);
    host.run();
    host.state_mut().enabled = true;
    host.event(button(origin, false));
    host.run();
    assert_eq!(
        host.state().events,
        [Change::Preview(Position::new(0.5, 0.25)), Change::Revert],
        "disable wins"
    );
}

#[test]
fn keyboard_focus_loss_discards_and_accessible_actions_commit_directly() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    host.key_press(Key::Tab);
    host.key_press(Key::Home);
    host.key_press(Key::Tab);
    host.run();
    assert_eq!(
        host.state().events,
        [Change::Preview(Position::new(0.0, 0.75)), Change::Revert],
        "tab cancels the draft"
    );
    let down = host.get_by_role_and_label(Role::Slider, "Down");
    let data = down.accesskit_node().data();
    assert_eq!(data.numeric_value(), Some(0.75), "independent axis");
    assert_eq!(data.numeric_value_step(), Some(0.01), "step");
    assert_eq!(
        (data.min_numeric_value(), data.max_numeric_value()),
        (Some(0.0), Some(1.0)),
        "limits"
    );
    down.set_value_accesskit(1.0);
    host.step();
    assert_eq!(
        host.state().events.last(),
        Some(&Change::Commit {
            value: Position::new(0.25, 1.0),
            changed: true
        }),
        "assistive change"
    );
    let down = host.get_by_role_and_label(Role::Slider, "Down");
    assert!(
        !down
            .accesskit_node()
            .data()
            .supports_action(Action::Increment),
        "no increase at the limit"
    );
    host.step();
    host.get_by_role_and_label(Role::Slider, "Across")
        .decrement_accesskit();
    host.run();
    assert_eq!(
        host.state().events.last(),
        Some(&Change::Commit {
            value: Position::new(0.24, 0.75),
            changed: true
        }),
        "independent decrement"
    );
}

#[test]
fn secondary_wheel_and_background_actions_cannot_move_the_marker() {
    use egui::{MouseWheelSource, MouseWheelUnit};

    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    let pos = host.get_by_label("Tag").rect().center();
    host.event(Event::PointerMoved(pos));
    host.event(Event::MouseWheel {
        source: MouseWheelSource::Unknown,
        unit: MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 30.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    let far = host.state().origin + egui::vec2(300.0, 12.0);
    for pressed in [true, false] {
        host.event(Event::PointerButton {
            pos: if pressed { pos } else { far },
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    host.event(button(far, true));
    host.event(Event::PointerMoved(pos));
    host.event(button(pos, false));
    host.run();
    assert!(
        host.state().events.is_empty(),
        "only a primary press inside owns the drag"
    );
}

#[test]
fn escape_cancels_the_marker_without_committing_the_release() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    let origin = grab(&mut host);
    host.event(Event::PointerMoved(origin + egui::vec2(172.0, 38.0)));
    host.key_press(Key::Escape);
    host.event(button(origin, false));
    host.run();
    assert_eq!(
        host.state().events,
        [Change::Preview(Position::new(0.5, 0.25)), Change::Revert],
        "abort, then release"
    );
}

#[test]
fn starting_a_pointer_gesture_cannot_keep_a_keyboard_draft() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    host.key_press(Key::Tab);
    host.key_press(Key::ArrowRight);
    host.run();
    let _origin = grab(&mut host);
    host.event(Event::PointerGone);
    host.run();
    assert_eq!(
        host.state().events,
        [Change::Preview(Position::new(0.26, 0.75)), Change::Revert],
        "the draft is cleared exactly once"
    );
}

#[test]
fn an_assistive_change_cannot_confirm_a_draft_on_the_other_axis() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    host.key_press(Key::Tab);
    host.key_press(Key::End);
    host.run();
    host.get_by_role_and_label(Role::Slider, "Down")
        .set_value_accesskit(0.5);
    host.run();
    assert_eq!(
        host.state().events,
        [Change::Preview(Position::new(1.0, 0.75))],
        "finish the active edit first"
    );
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(
        host.state().events.last(),
        Some(&Change::Revert),
        "escape discards that edit"
    );
}

#[test]
fn keyboard_focus_and_the_draft_survive_reflow_between_rows_and_columns() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    host.key_press(Key::Tab);
    host.key_press(Key::Home);
    host.run();
    host.state_mut().size = egui::vec2(150.0, 160.0);
    host.set_size(egui::vec2(170.0, 600.0));
    host.run();
    let x = host.get_by_role_and_label(Role::Slider, "Across");
    assert!(x.is_focused(), "the same axis retains focus");
    assert_eq!(
        x.accesskit_node().data().value(),
        Some("0.00"),
        "the draft is still visible"
    );
    assert_eq!(
        host.state().events,
        [Change::Preview(Position::new(0.0, 0.75))],
        "reflow has no effect on values"
    );
}

#[test]
fn dragging_an_axis_moves_the_marker_and_releases_the_other_axis() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    let control = host.get_by_role_and_label(Role::Slider, "Down").rect();
    let inset = control.height() * 0.5;
    let thumb = egui::pos2(
        egui::lerp(control.left() + inset..=control.right() - inset, 0.75),
        control.center().y,
    );
    host.event(button(thumb, true));
    host.event(Event::PointerMoved(control.center()));
    host.run();
    let origin = host.state().origin;
    assert_eq!(
        host.get_by_label("Tag").rect().min - origin,
        egui::vec2(80.0, 60.0),
        "move down axis only"
    );
    host.event(button(control.center(), false));
    host.run();
    host.get_by_role_and_label(Role::Slider, "Across")
        .increment_accesskit();
    host.run();
    let half = Position::new(0.25, 0.5);
    assert_eq!(
        host.state().events,
        [
            Change::Preview(half),
            Change::Commit {
                value: half,
                changed: false
            },
            Change::Commit {
                value: Position::new(0.26, 0.75),
                changed: true
            },
        ],
        "declined previous proposal"
    );
}

#[test]
fn layout_uses_the_measured_travel_without_editing() {
    let mut host = Harness::builder().build_ui_state(draw, Model::default());
    for (x, y, left, top) in [(1.0, 0.5, 320.0, 60.0), (0.25, 0.75, 80.0, 90.0)] {
        host.state_mut().position = Position::new(x, y);
        host.run();
        let marker = host.get_by_label("Tag").rect();
        assert_eq!(
            marker.min - host.state().origin,
            egui::vec2(left, top),
            "physical offset"
        );
        assert_eq!(marker.size(), egui::vec2(80.0, 40.0), "outer size");
    }
    assert!(
        host.state().events.is_empty(),
        "layout leaves the model alone"
    );
}
