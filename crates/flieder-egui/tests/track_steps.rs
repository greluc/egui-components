//! Independent pointer and keyboard precision on short and long tracks.

use egui::accesskit::{Action, ActionRequest, Role};
use egui::{Event, Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{InvalidScale, Scale, Slider};

#[test]
fn the_middle_of_a_short_track_remains_reachable() -> Result<(), InvalidScale> {
    let scale = Scale::try_with_steps(0.0..=0.5, 0.001, 0.5, 5.0)?.with_step_aligned_pages();
    let mut host = Harness::builder().build_ui_state(
        move |ui, value: &mut f64| {
            let slider = Slider::new(Id::unique("position"), "Position", scale).seek_on_press();
            let output = slider.show_phased_with_response(ui, *value, |n| format!("{n} s"));
            if let Some(event) = output.inner {
                *value = event.display(*value);
            }
        },
        0.0,
    );
    let slider = host.get_by_role(Role::Slider);
    let node = slider.accesskit_node().data();
    assert_eq!(node.numeric_value_step(), Some(0.5), "keyboard step");
    assert_eq!(node.numeric_value_jump(), Some(5.0), "page step");
    slider.click();
    host.run();
    assert_eq!(Some(*host.state()), Some(0.25), "halfway by pointer");
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(Some(*host.state()), Some(0.5), "bounded keyboard step");
    Ok(())
}

fn assert_numeric(host: &Harness<'_, f64>, expected: f64) {
    let slider = host.get_by_role(Role::Slider);
    let read = slider.accesskit_node().data().numeric_value();
    assert!(
        read.is_some_and(|number| (number - expected).abs() < 1e-10),
        "expected {expected}, got {read:?}"
    );
}

#[test]
fn the_keyboard_and_accesskit_preserve_offsets_between_grid_points() -> Result<(), InvalidScale> {
    for (end, small, page) in [(1.0, 0.1, 0.25), (7200.0, 5.0, 30.0), (60.0, 1.0, 5.0)] {
        let scale = Scale::try_with_steps(0.0..=end, 0.001, small, page)?;
        let mut host = Harness::builder().build_ui_state(
            move |ui, value: &mut f64| {
                let slider = Slider::new(Id::unique("level"), "Level", scale);
                if let Some(event) = slider.show_phased(ui, *value, |v| format!("{v}")) {
                    *value = event.display(*value);
                }
            },
            0.123,
        );
        host.key_press(Key::Tab);
        host.run();
        for (key, expected) in [
            (Key::ArrowRight, 0.123 + small),
            (Key::ArrowLeft, 0.123),
            (Key::ArrowUp, 0.123 + small),
            (Key::ArrowDown, 0.123),
            (Key::PageUp, 0.123 + page),
            (Key::PageDown, 0.123),
        ] {
            host.key_press(key);
            host.run();
            assert_numeric(&host, expected);
        }
        for (action, expected) in [
            (Action::Increment, 0.123 + small),
            (Action::Decrement, 0.123),
        ] {
            let node = host.get_by_role(Role::Slider);
            let (target_node, target_tree) = node.accesskit_node().locate();
            host.event(Event::AccessKitActionRequest(ActionRequest {
                target_node,
                target_tree,
                action,
                data: None,
            }));
            host.run();
            assert_numeric(&host, expected);
        }
        for (key, expected) in [
            (Key::End, end),
            (Key::PageUp, end),
            (Key::Home, 0.0),
            (Key::PageDown, 0.0),
        ] {
            host.key_press(key);
            host.run();
            assert_numeric(&host, expected);
        }
    }
    Ok(())
}

#[test]
fn each_distance_must_be_finite_and_positive() {
    for bad in [0.0, -0.01, f64::INFINITY, f64::NAN] {
        for (grid, step, page) in [(bad, 0.1, 0.25), (0.01, bad, 0.25), (0.01, 0.1, bad)] {
            assert!(
                Scale::try_with_steps(0.0..=1.0, grid, step, page).is_err(),
                "rejected {bad}"
            );
        }
    }
}

#[test]
fn a_centre_press_seeks_from_either_end_at_minimum_width() -> Result<(), InvalidScale> {
    let scale = Scale::try_with_steps(0.0..=0.5, 0.001, 1.0, 5.0)?;
    for start in [0.0, 0.5] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(96.0, 200.0))
            .build_ui_state(
                move |ui, value: &mut f64| {
                    ui.set_width(48.0);
                    let slider = Slider::new(Id::unique("clip"), "Time", scale).seek_on_press();
                    if let Some(next) = slider.show(ui, *value, |n| format!("{n} s")) {
                        *value = next;
                    }
                },
                start,
            );
        host.get_by_role(Role::Slider).click();
        host.run();
        assert_numeric(&host, 0.25);
    }
    Ok(())
}

#[test]
fn the_response_and_readout_change_in_the_same_pass() -> Result<(), InvalidScale> {
    let scale = Scale::try_with_steps(0.0..=1.0, 0.001, 0.1, 0.25)?;
    let mut host = Harness::builder().build_ui_state(
        move |ui, state: &mut (f64, bool)| {
            let slider = Slider::new(Id::unique("volume"), "Volume", scale);
            let output = slider.show_with_response(ui, state.0, |v| format!("{v}"));
            state.0 = output.inner.unwrap_or(state.0);
            state.1 = output.response.changed();
        },
        (0.9, false),
    );
    host.get_by_role(Role::Slider).focus();
    host.run();
    for changed in [true, false] {
        host.key_down(Key::ArrowUp);
        host.step();
        let node = host.get_by_role(Role::Slider);
        assert_eq!(
            node.accesskit_node().data().numeric_value(),
            Some(1.0),
            "immediate value"
        );
        assert_eq!(host.state().1, changed, "immediate response");
        host.key_up(Key::ArrowUp);
        host.step();
        assert!(!host.state().1, "key release makes no second change");
    }
    Ok(())
}

#[test]
fn external_caption_and_value_leave_one_named_track_on_either_axis() -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    for vertical in [true, false] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(480.0, 360.0))
            .build_ui_state(
                move |ui, value: &mut f64| {
                    ui.label("Speed");
                    ui.label(format!("{value} %"));
                    let slider = Slider::new(Id::unique("level"), "Speed", scale)
                        .external_labels()
                        .length(160.0)
                        .touch_thumb()
                        .seek_on_press();
                    let slider = if vertical { slider.vertical() } else { slider };
                    if let Some(next) = slider.show(ui, *value, |v| format!("{v} %")) {
                        *value = next;
                    }
                    let _stop = ui.button("Stop");
                },
                0.0,
            );
        let track = host.get_by_role_and_label(Role::Slider, "Speed");
        let rect = track.rect();
        let length = if vertical {
            rect.height()
        } else {
            rect.width()
        };
        assert!((length - 160.0).abs() < 0.1, "length {length}");
        assert_eq!(
            track.accesskit_node().data().value(),
            Some("0 %"),
            "spoken value"
        );
        assert_eq!(
            host.get_all_by_role(Role::Label).count(),
            2,
            "one caption and one value"
        );
        assert!(
            host.get_by_role(Role::Button).rect().bottom() <= 360.0,
            "stop visible"
        );
        track.click();
        host.run();
        assert_numeric(&host, 50.0);
        host.key_press(if vertical {
            Key::ArrowUp
        } else {
            Key::ArrowRight
        });
        host.run();
        assert_numeric(&host, 51.0);
    }
    Ok(())
}
