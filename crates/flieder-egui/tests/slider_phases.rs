//! Committed values stay under host control during slider interaction.

use std::error::Error;

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton, Pos2, Rect, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Change, Scale, Slider};
use flieder_egui::{Motion, appearance};

const fn proposal(value: f64) -> Change<f64> {
    Change::Commit {
        value,
        changed: true,
    }
}

struct Host {
    confirmed: f64,
    changes: Vec<Change<f64>>,
}

fn reading(host: &Harness<'_, Host>) -> Option<f64> {
    host.get_by_role(Role::Slider)
        .accesskit_node()
        .data()
        .numeric_value()
}

fn caption<'host>(host: &'host Harness<'_, Host>) -> Option<&'host str> {
    host.get_by_role(Role::Slider)
        .accesskit_node()
        .data()
        .value()
}

fn slider(scale: Scale, confirmed: f64) -> Harness<'static, Host> {
    Harness::builder()
        .with_size(egui::vec2(680.0, 170.0))
        .build_ui_state(
            move |ui: &mut Ui, host: &mut Host| {
                let _palette =
                    appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
                let control = Slider::new(Id::unique("length"), "Length", scale);
                ui.set_width(648.0);
                if let Some(event) =
                    control.show_phased(ui, host.confirmed, |v| format!("{v:.2} mm"))
                {
                    host.changes.push(event);
                }
            },
            Host {
                confirmed,
                changes: Vec::new(),
            },
        )
}

#[test]
fn keyboard_changes_commit_once_and_the_host_can_decline() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=300.0, 2.0)?, 100.0);
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role(Role::Slider).is_focused(),
        "single tab stop"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    host.step();
    assert_eq!(
        host.state().changes,
        [proposal(102.0)],
        "discrete adjustment"
    );
    assert_eq!(caption(&host), Some("100.00 mm"), "declined edit");
    host.state_mut().confirmed = 300.0;
    host.step();
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(
        host.state().changes.len(),
        1,
        "no repeat at the upper bound"
    );
    Ok(())
}

#[test]
fn fractional_steps_can_be_accepted_or_declined() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=1.0, 0.05)?, 0.5);
    for (request, expected) in [(0.6749, 0.65), (0.675, 0.70), (0.70, 0.70), (0.725, 0.75)] {
        host.get_by_role(Role::Slider).set_value_accesskit(request);
        host.step();
        assert_eq!(host.state().changes, [proposal(expected)], "snap {request}");
        host.state_mut().changes.clear();
        host.step();
        assert_eq!(reading(&host), Some(0.5), "declined edit");
    }
    host.get_by_role(Role::Slider).set_value_accesskit(0.7);
    host.step();
    if let [Change::Commit { value, .. }] = host.state().changes.as_slice() {
        host.state_mut().confirmed = *value;
    }
    host.step();
    assert_eq!(caption(&host), Some("0.70 mm"), "accepted edit");
    Ok(())
}

fn along(rect: Rect, fraction: f32) -> Pos2 {
    let radius = rect.height() / 2.0;
    let x = egui::lerp(rect.left() + radius..=rect.right() - radius, fraction);
    egui::pos2(x, rect.center().y)
}

const fn primary(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn release_commits_once_even_if_the_preview_is_unchanged() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=300.0, 2.0)?, 100.0);
    let rect = host.get_by_role(Role::Slider).rect();
    let grab = |value: f32| along(rect, value / 300.0) + egui::vec2(8.0, 0.0);
    host.event(primary(grab(100.0), true));
    host.step();
    for step in [102.0, 102.0, 104.0] {
        host.event(Event::PointerMoved(grab(step)));
        host.step();
        assert_eq!(reading(&host), Some(f64::from(step)), "live draft");
    }
    host.event(primary(grab(104.0), false));
    host.run();
    host.step();
    assert_eq!(
        host.state().changes,
        [
            Change::Preview(102.0),
            Change::Preview(104.0),
            Change::Commit {
                value: 104.0,
                changed: false
            }
        ],
        "one preview per distinct step and one final proposal",
    );
    Ok(())
}

#[test]
fn a_release_can_introduce_a_new_value_within_one_frame() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=300.0, 2.0)?, 100.0);
    let rect = host.get_by_role(Role::Slider).rect();
    let from = along(rect, 100.0 / 300.0);
    let release = along(rect, 122.0 / 300.0);
    host.input_mut().events.extend([
        Event::PointerMoved(from),
        primary(from, true),
        Event::PointerMoved(along(rect, 104.0 / 300.0)),
        primary(release, false),
    ]);
    host.step();
    host.step();
    assert_eq!(
        host.state().changes,
        [proposal(122.0)],
        "the release position supplies a new preview and the only final value",
    );
    Ok(())
}

#[test]
fn returning_to_the_start_finishes_without_a_write() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=300.0, 2.0)?, 100.0);
    let rect = host.get_by_role(Role::Slider).rect();
    let from = along(rect, 100.0 / 300.0);
    host.event(primary(from, true));
    host.event(primary(from, false));
    host.run();
    assert!(
        host.state().changes.is_empty(),
        "a stationary click needs no write"
    );
    host.event(primary(from, true));
    host.event(Event::PointerMoved(along(rect, 104.0 / 300.0)));
    host.event(Event::PointerMoved(from));
    host.event(primary(from, false));
    host.run();
    assert_eq!(
        host.state().changes,
        [
            Change::Preview(104.0),
            Change::Preview(100.0),
            Change::Revert
        ],
        "finish the preview even when no storage is needed",
    );
    Ok(())
}

#[test]
fn escape_cancels_a_drag_with_a_concurrent_accessible_action() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=300.0, 2.0)?, 100.0);
    let rect = host.get_by_role(Role::Slider).rect();
    let pending = along(rect, 104.0 / 300.0);
    host.event(primary(along(rect, 100.0 / 300.0), true));
    host.event(Event::PointerMoved(pending));
    host.step();
    host.get_by_role(Role::Slider).increment_accesskit();
    host.step();
    host.key_press(Key::Escape);
    host.step();
    host.event(primary(pending, false));
    host.run();
    assert_eq!(
        host.state().changes,
        [Change::Preview(104.0), Change::Revert],
        "an interrupted gesture never commits"
    );
    assert_eq!(caption(&host), Some("100.00 mm"), "restored value");
    Ok(())
}

#[test]
fn immediate_callers_can_keep_values_between_step_marks() -> Result<(), Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=300.0, 2.0)?;
    let mut host = Harness::builder().build_ui_state(
        move |ui: &mut Ui, current: &mut f64| {
            let control = Slider::new(Id::unique("immediate"), "Immediate", scale);
            if let Some(value) = control.show(ui, *current, |n| n.to_string()) {
                *current = value;
            }
        },
        100.0,
    );
    host.get_by_role(Role::Slider).set_value_accesskit(103.5);
    host.run();
    host.get_by_role(Role::Slider).increment_accesskit();
    host.run();
    assert!(
        host.state().eq(&105.5),
        "the step is relative to the value supplied"
    );
    Ok(())
}

struct List {
    keys: [u8; 2],
    changes: Vec<(u8, Change<f64>)>,
    disabled: bool,
}

fn list() -> Result<Harness<'static, List>, Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    Ok(Harness::builder().build_ui_state(
        move |ui: &mut Ui, state: &mut List| {
            if state.disabled {
                ui.disable();
            }
            for key in state.keys {
                let control = Slider::new(Id::unique(("item", key)), "Size", scale);
                if let Some(event) = control.show_phased(ui, 50.0, |n| format!("{n} mm")) {
                    state.changes.push((key, event));
                }
            }
        },
        List {
            keys: [1, 2],
            changes: Vec::new(),
            disabled: false,
        },
    ))
}

fn start_first(host: &mut Harness<'_, List>) -> Result<Pos2, Box<dyn Error>> {
    let slider = host
        .query_all_by_role(Role::Slider)
        .next()
        .ok_or("missing first slider")?;
    let rect = slider.rect();
    let pending = along(rect, 0.75);
    host.event(primary(rect.center(), true));
    host.event(Event::PointerMoved(pending));
    host.step();
    assert_eq!(
        host.state().changes,
        [(1, Change::Preview(75.0))],
        "only the pressed item previews"
    );
    Ok(pending)
}

#[test]
fn drafts_follow_items_across_reordering_and_replacement() -> Result<(), Box<dyn Error>> {
    let mut host = list()?;
    let pending = start_first(&mut host)?;
    host.state_mut().keys.swap(0, 1);
    host.step();
    let values: Vec<_> = host
        .query_all_by_role(Role::Slider)
        .map(|node| node.accesskit_node().data().numeric_value())
        .collect();
    assert_eq!(
        values,
        [Some(50.0), Some(75.0)],
        "the draft follows its item"
    );
    host.event(primary(pending, false));
    host.run();
    assert_eq!(
        host.state().changes,
        [
            (1, Change::Preview(75.0)),
            (
                1,
                Change::Commit {
                    value: 75.0,
                    changed: false
                }
            )
        ],
        "only the original item may commit"
    );

    let mut host = list()?;
    let pending = start_first(&mut host)?;
    host.state_mut().keys = [3, 2];
    host.step();
    host.event(primary(pending, false));
    host.run();
    assert_eq!(
        host.state().changes.len(),
        1,
        "the replacement ignores the old release"
    );
    assert!(
        host.query_all_by_role(Role::Slider).all(|node| node
            .accesskit_node()
            .data()
            .numeric_value()
            == Some(50.0)),
        "no stale preview"
    );
    Ok(())
}

#[test]
fn disabled_sliders_discard_drafts_and_suppress_actions() -> Result<(), Box<dyn Error>> {
    use egui::accesskit::Action;

    let mut host = list()?;
    let pending = start_first(&mut host)?;
    host.state_mut().disabled = true;
    host.step();
    for slider in host.query_all_by_role(Role::Slider) {
        let data = slider.accesskit_node().data();
        assert!(data.is_disabled(), "disabled state");
        assert_eq!(data.numeric_value(), Some(50.0), "confirmed value restored");
        for action in [Action::SetValue, Action::Increment, Action::Decrement] {
            assert!(!data.supports_action(action), "suppress {action:?}");
        }
    }
    host.event(primary(pending, false));
    host.event(primary(pending, true));
    host.event(primary(pending, false));
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(
        host.state().changes,
        [(1, Change::Preview(75.0)), (1, Change::Revert)],
        "disabled items refuse edits"
    );
    Ok(())
}

#[test]
fn release_only_consumers_can_decline_fractional_steps() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=1.0, 0.05)?, 0.5);
    let rect = host.get_by_role(Role::Slider).rect();
    assert!(
        (rect.width() - rect.height()).eq(&600.0),
        "600 points of travel"
    );
    for (offset, expected) in [
        (14.9, 0.5),
        (15.0, 0.55),
        (15.1, 0.55),
        (104.9, 0.65),
        (105.0, 0.70),
        (105.1, 0.70),
        (120.0, 0.70),
    ] {
        host.event(primary(rect.center(), true));
        host.event(Event::PointerMoved(along(rect, 0.6)));
        host.event(primary(rect.center() + egui::vec2(offset, 0.0), false));
        host.step();
        let event = if expected > 0.5 {
            proposal(expected)
        } else {
            Change::Revert
        };
        assert_eq!(
            host.state().changes,
            [Change::Preview(0.6), event],
            "release {offset} points from the centre"
        );
        host.state_mut().changes.clear();
        host.step();
        assert_eq!(reading(&host), Some(0.5), "unconfirmed");
    }
    Ok(())
}

#[test]
fn vertical_pages_and_steps_commit_immediately() -> Result<(), Box<dyn Error>> {
    use egui::accesskit::Orientation;

    let scale = Scale::try_new(0.0..=17.0, 1.0)?;
    let mut host = Harness::builder().build_ui_state(
        move |ui: &mut Ui, state: &mut Host| {
            ui.spacing_mut().slider_width = 220.0;
            let control = Slider::new(Id::unique("vertical"), "Height", scale).vertical();
            if let Some(event) = control.show_phased(ui, state.confirmed, |n| format!("{n} mm")) {
                if let Change::Commit { value, .. } = event {
                    state.confirmed = value;
                }
                state.changes.push(event);
            }
        },
        Host {
            confirmed: 5.0,
            changes: Vec::new(),
        },
    );
    let track = host.get_by_role(Role::Slider);
    assert_eq!(
        track.accesskit_node().data().orientation(),
        Some(Orientation::Vertical),
        "vertical semantics"
    );
    let end = track.rect().center_top() + egui::vec2(0.0, 5.0);
    host.event(primary(end, true));
    host.event(primary(end, false));
    host.step();
    assert_eq!(
        host.state().changes,
        [proposal(7.0)],
        "snap a page click to a step"
    );
    host.key_press(Key::ArrowUp);
    host.step();
    host.get_by_role(Role::Slider).decrement_accesskit();
    host.step();
    assert_eq!(
        host.state().changes,
        [proposal(7.0), proposal(8.0), proposal(7.0)],
        "keyboard and assistive actions are discrete"
    );
    Ok(())
}

#[test]
fn horizontal_track_clicks_commit_exact_decimal_pages() -> Result<(), Box<dyn Error>> {
    let mut host = slider(Scale::try_new(0.0..=1.0, 0.05)?, 0.7);
    let rect = host.get_by_role(Role::Slider).rect();
    for (fraction, value) in [(0.96, 0.8), (0.04, 0.6)] {
        let click = along(rect, fraction);
        host.event(primary(click, true));
        host.event(primary(click, false));
        host.step();
        assert_eq!(
            host.state().changes,
            [proposal(value)],
            "one page towards {fraction}"
        );
        host.state_mut().changes.clear();
        host.step();
    }
    Ok(())
}

#[test]
fn seeking_follows_a_track_press_but_preserves_a_thumb_grab() -> Result<(), Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    let control = Slider::new(Id::unique("seek"), "Level", scale).seek_on_press();
    let mut host = Harness::builder().build_ui_state(
        move |ui: &mut Ui, changes: &mut Vec<Change<f64>>| {
            if let Some(change) = control.show_phased(ui, 88.0, |v| format!("{v} mm")) {
                changes.push(change);
            }
        },
        Vec::new(),
    );
    let rect = host.get_by_role(Role::Slider).rect();
    let left = rect.left_center() + egui::vec2(1.0, 0.0);
    let right = rect.right_center() - egui::vec2(1.0, 0.0);
    host.event(primary(left, true));
    host.step();
    assert_eq!(
        host.state(),
        &[Change::Preview(0.0)],
        "seek immediately on track press"
    );
    host.event(Event::PointerMoved(right));
    host.step();
    assert_eq!(
        host.state(),
        &[Change::Preview(0.0), Change::Preview(100.0)],
        "drag across the entire range"
    );
    host.event(primary(right, false));
    host.run();
    host.step();
    assert_eq!(
        host.state(),
        &[
            Change::Preview(0.0),
            Change::Preview(100.0),
            Change::Commit {
                value: 100.0,
                changed: false
            }
        ],
        "one commit"
    );
    host.state_mut().clear();
    let offset = egui::vec2(rect.height() / 4.0, 0.0);
    host.event(primary(along(rect, 0.88) + offset, true));
    host.step();
    assert!(
        host.state().is_empty(),
        "a thumb press keeps the initial value"
    );
    host.event(primary(along(rect, 0.62) + offset, false));
    host.run();
    assert_eq!(
        host.state(),
        &[proposal(62.0)],
        "the grab offset is preserved"
    );
    Ok(())
}
