//! Number fields and sliders expose a single value with the host's localised unit.

use std::error::Error;

use egui::accesskit::{Action, Role};
use egui::{Event, Id, Key, Modifiers, PointerButton, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Number, NumberEvent, Scale, Slider};
use flieder_egui::{Motion, appearance};

fn format(value: f64) -> String {
    format!("{value:.2} mm").replace('.', ",")
}

fn parse(draft: &str) -> Option<f64> {
    let (value, factor) = draft.strip_suffix(" in").map_or_else(
        || (draft.strip_suffix(" mm").unwrap_or(draft), 1.0),
        |inches| (inches, 25.4),
    );
    let magnitude = if let Some((a, b)) = value.split_once('/') {
        a.parse::<f64>().ok()? / b.parse::<f64>().ok()?
    } else {
        value.replace(',', ".").parse::<f64>().ok()?
    };
    Some(magnitude * factor)
}

struct Measurement {
    value: f64,
    draft: String,
    invalid: bool,
    scale: Scale,
}

fn number(ui: &mut Ui, measure: &mut Measurement) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    let response = Number::new(Id::unique("length"), "Length", measure.scale)
        .error(measure.invalid.then_some("Check the length"))
        .show(ui, &mut measure.draft, measure.value, parse, format);
    if let Some(input) = response {
        measure.invalid = matches!(input, NumberEvent::Invalid(_));
        if let NumberEvent::Commit(value) = input {
            measure.value = value;
        }
    }
}

fn expect_value(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-8,
        "expected {expected}, found {actual}"
    );
}

#[test]
fn units_are_visible_while_editing_and_only_valid_values_commit() -> Result<(), Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 0.5)?;
    let mut host = Harness::builder().build_ui_state(
        number,
        Measurement {
            value: 20.0,
            draft: format(20.0),
            invalid: false,
            scale,
        },
    );
    host.key_press(Key::Tab);
    host.run();
    let node = host.get_by_role_and_label(Role::SpinButton, "Length");
    assert!(
        node.is_focused() && node.rect().height() >= 48.0,
        "spin focus"
    );
    let data = node.accesskit_node().data();
    assert_eq!(data.value(), Some("20,00 mm"), "value text including unit");
    assert_eq!(data.numeric_value(), Some(20.0), "numeric value");
    assert_eq!(data.min_numeric_value(), Some(0.0), "minimum");
    assert_eq!(data.max_numeric_value(), Some(100.0), "maximum");
    assert_eq!(data.numeric_value_step(), Some(0.5), "step");
    for action in [Action::Increment, Action::Decrement, Action::SetValue] {
        assert!(data.supports_action(action), "support {action:?}");
    }
    for (input, expected) in [("1 in", 25.4), ("25,4 mm", 25.4), ("3/4 in", 19.05)] {
        host.key_press_modifiers(Modifiers::COMMAND, Key::A);
        host.run();
        host.event(Event::Text(input.into()));
        host.run();
        host.key_press(Key::Enter);
        host.run();
        expect_value(host.state().value, expected);
    }
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    host.event(Event::Text("1000".into()));
    host.run();
    assert!(!host.state().invalid, "no validation while typing");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().draft, "1000", "keep invalid draft");
    assert!(host.state().invalid, "invalid");
    host.key_press(Key::Escape);
    host.run();
    assert_eq!(host.state().draft, "19,05 mm", "escape restores original");
    assert!(!host.state().invalid, "cancel clears the correction");
    host.get_by_role(Role::SpinButton).set_value_accesskit(30.0);
    host.run();
    host.get_by_role(Role::SpinButton).increment_accesskit();
    host.run();
    expect_value(host.state().value, 30.5);
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::PageUp);
    host.run();
    expect_value(host.state().value, 35.5);
    Ok(())
}

#[test]
fn slider_has_one_stop_and_both_numeric_and_text_values() -> Result<(), Box<dyn Error>> {
    for mode in Mode::ALL {
        let scale = Scale::try_new(0.0..=100.0, 1.0)?;
        let mut host = Harness::builder()
            .with_size(egui::vec2(270.0, 320.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(
                move |ui, value: &mut f64| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    if let Some(next) =
                        Slider::new(Id::unique("size"), "Size", scale).show(ui, *value, format)
                    {
                        *value = next;
                    }
                },
                40.0,
            );
        host.key_press(Key::Tab);
        host.run();
        let slider = host.get_by_role_and_label(Role::Slider, "Size");
        assert!(
            slider.is_focused() && slider.rect().height() >= 48.0,
            "target"
        );
        let data = slider.accesskit_node().data();
        assert_eq!(
            data.value(),
            Some("40,00 mm"),
            "complete value for screen readers"
        );
        assert_eq!(
            data.numeric_value(),
            Some(40.0),
            "separate numeric value for bridges"
        );
        assert_eq!(
            host.query_all_by_role(Role::SpinButton).count(),
            0,
            "single target"
        );
        let end = slider.rect().right_center() - egui::vec2(2.0, 0.0);
        for pressed in [true, false] {
            host.event(Event::PointerButton {
                pos: end,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            host.run();
        }
        expect_value(*host.state(), 50.0);
        for (key, value) in [
            (Key::ArrowRight, 51.0),
            (Key::PageDown, 41.0),
            (Key::End, 100.0),
            (Key::Home, 0.0),
        ] {
            host.key_press(key);
            host.run();
            expect_value(*host.state(), value);
        }
        host.get_by_role(Role::Slider).set_value_accesskit(42.0);
        host.run();
        host.get_by_role(Role::Slider).decrement_accesskit();
        host.run();
        expect_value(*host.state(), 41.0);
    }
    Ok(())
}

#[test]
fn vertical_track_only_drags_from_the_thumb() -> Result<(), Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    let mut host = Harness::builder().build_ui_state(
        |ui, value: &mut f64| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            ui.spacing_mut().slider_width = 220.0;
            if let Some(next) = Slider::new(Id::unique("vertical"), "Vertical", scale)
                .vertical()
                .show(ui, *value, format)
            {
                *value = next;
            }
        },
        50.0,
    );
    let rect = host.get_by_role(Role::Slider).rect();
    let end = rect.center_top() + egui::vec2(0.0, 8.0);
    for (from, expected) in [
        (rect.center_bottom() - egui::vec2(0.0, 8.0), 50.0),
        (rect.center(), 100.0),
    ] {
        host.event(Event::PointerMoved(from));
        host.event(Event::PointerButton {
            pos: from,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        host.event(Event::PointerMoved(end));
        host.event(Event::PointerButton {
            pos: end,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        host.run();
        expect_value(*host.state(), expected);
    }
    Ok(())
}

#[test]
fn unusable_scales_fail_before_drawing() {
    for (start, end, step) in [
        (0.0, 0.0, 1.0),
        (1.0, 0.0, 1.0),
        (0.0, 1.0, f64::NAN),
        (0.0, f64::INFINITY, 1.0),
        (0.0, 1.0, 0.0),
    ] {
        assert!(
            Scale::try_new(start..=end, step).is_err(),
            "reject {start}..{end}/{step}"
        );
    }
}
