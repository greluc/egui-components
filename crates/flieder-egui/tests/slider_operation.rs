//! A discrete scale pages by a rounded tenth and only drags from its thumb.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{InvalidScale, Scale, Slider};

fn track(slider: Slider<'static>) -> Harness<'static, f64> {
    Harness::builder().build_ui_state(
        move |ui, value: &mut f64| {
            ui.spacing_mut().slider_width = 220.0;
            if let Some(next) = slider.show(ui, *value, |n| format!("{n} mm")) {
                *value = next;
            }
        },
        50.0,
    )
}

fn length() -> Result<Slider<'static>, InvalidScale> {
    let scale = Scale::try_new(0.0..=126.0, 1.0)?;
    Ok(Slider::new(
        Id::unique("length"),
        "Length",
        scale.with_step_aligned_pages(),
    ))
}

fn confirm(host: &Harness<'_, f64>, expected: f64) {
    let control = host.get_by_role_and_label(Role::Slider, "Length");
    let node = control.accesskit_node().data();
    assert_eq!(node.max_numeric_value(), Some(126.0), "scale maximum");
    assert_eq!(node.numeric_value_step(), Some(1.0), "one step");
    assert_eq!(node.numeric_value_jump(), Some(13.0), "one rounded page");
    assert_eq!(node.numeric_value(), Some(expected), "numeric value");
    assert_eq!(
        node.value(),
        Some(format!("{expected} mm").as_str()),
        "visible unit"
    );
    assert!(
        (*host.state() - expected).abs() < f64::EPSILON,
        "host value"
    );
}

#[test]
fn ordinary_sliders_preserve_the_exact_tenth() -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=126.0, 1.0)?;
    let mut host = track(Slider::new(Id::unique("length"), "Length", scale));
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::PageUp);
    host.run();
    let slider = host.get_by_role(Role::Slider);
    let node = slider.accesskit_node().data();
    assert_eq!(node.numeric_value_jump(), Some(12.6), "unrounded page");
    assert_eq!(node.numeric_value(), Some(62.6), "unrounded value");
    Ok(())
}

#[test]
fn keyboard_handles_steps_pages_and_limits() -> Result<(), InvalidScale> {
    let mut host = track(length()?);
    host.key_press(Key::Tab);
    host.run();
    confirm(&host, 50.0);
    for (key, expected) in [
        (Key::ArrowUp, 51.0),
        (Key::ArrowRight, 52.0),
        (Key::ArrowDown, 51.0),
        (Key::ArrowLeft, 50.0),
        (Key::PageUp, 63.0),
        (Key::PageDown, 50.0),
        (Key::End, 126.0),
        (Key::ArrowUp, 126.0),
        (Key::Home, 0.0),
    ] {
        host.key_press(key);
        host.run();
        confirm(&host, expected);
    }
    Ok(())
}

#[test]
fn track_clicks_page_on_both_axes() -> Result<(), InvalidScale> {
    let horizontal = length()?;
    for slider in [horizontal, horizontal.vertical()] {
        let mut host = track(slider);
        let bounds = host.get_by_role(Role::Slider).rect();
        let pos = if bounds.width() > bounds.height() {
            bounds.right_center() - egui::vec2(2.0, 0.0)
        } else {
            bounds.center_top() + egui::vec2(0.0, 2.0)
        };
        host.hover_at(pos);
        host.run();
        for pressed in [true, false] {
            host.event(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            host.run();
        }
        confirm(&host, 63.0);
    }
    Ok(())
}

#[test]
fn dragging_beside_the_thumb_does_not_seek() -> Result<(), InvalidScale> {
    let mut host = track(length()?.vertical());
    let bounds = host.get_by_role(Role::Slider).rect();
    let thumb = bounds
        .center_bottom()
        .lerp(bounds.center_top(), 50.0 / 126.0);
    for (from, expected) in [
        (bounds.center_bottom() - egui::vec2(0.0, 2.0), 50.0),
        (thumb, 126.0),
    ] {
        let end = bounds.center_top();
        host.hover_at(from);
        host.run();
        host.drag_at(from);
        host.run();
        host.hover_at(from.lerp(end, 0.5));
        host.run();
        host.hover_at(end);
        host.run();
        host.drop_at(end);
        host.run();
        confirm(&host, expected);
    }
    Ok(())
}
