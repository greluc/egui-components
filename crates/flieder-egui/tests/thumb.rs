//! Touch-size tracks with independent theme roles in a compact panel.

use egui::accesskit::Role;
use egui::{
    Event, Id, Key, Modifiers, PointerButton, Shape, TouchDeviceId, TouchId, TouchPhase, Vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode, Palette, Rgb};
use flieder_egui::inputs::{InvalidScale, Scale, Slider};
use flieder_egui::{Motion, appearance};

fn check_track(
    scale: Scale,
    palette: Palette,
    density: Density,
    motion: Motion,
    caption: &str,
    size: Vec2,
    zoom: f32,
) {
    let host = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(zoom)
        .build_ui(|ui| {
            appearance::complete(ui.style_mut(), &palette, density, motion);
            ui.spacing_mut().slider_width = 180.0;
            let output = Slider::new(Id::unique("level"), caption, scale)
                .vertical()
                .touch_thumb()
                .colours(palette.border, palette.accent, palette.text)
                .show_with_response(ui, 50.0, |v| format!("{v} %"));
            assert!(
                output.response.rect.width() >= 48.0,
                "hit area at {density:?}"
            );
        });
    let node = host.get_by_role_and_label(Role::Slider, caption);
    assert_eq!(
        node.accesskit_node().data().value(),
        Some("50 %"),
        "visible value"
    );
    let shapes = &host.output().shapes;
    for tone in [palette.border, palette.accent] {
        assert!(
            shapes.iter().any(|entry| {
                matches!(&entry.shape, Shape::LineSegment { stroke, .. }
                if stroke.color == appearance::colour(tone))
            }),
            "track ink {tone:?}"
        );
    }
    assert!(
        shapes.iter().any(|entry| {
            matches!(&entry.shape, Shape::Circle(circle)
            if circle.fill == appearance::colour(palette.text)
                && circle.radius.mul_add(2.0, circle.stroke.width) >= 48.0)
        }),
        "visible thumb at {density:?}"
    );
}

#[test]
fn the_thumb_and_its_hit_area_keep_their_size_in_every_density() -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    let mut system = Palette::brand(Mode::DarkContrast);
    system.accent = Rgb::new(255, 235, 0);
    system.border = Rgb::new(198, 180, 255);
    let colours = Mode::ALL.into_iter().map(Palette::brand).chain([system]);
    for palette in colours {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for motion in [Motion::Standard, Motion::Reduced] {
                for caption in ["Pegel", "Level"] {
                    for (width, height) in [(640.0, 400.0), (1280.0, 800.0)] {
                        for zoom in [1.0, 1.5, 2.0] {
                            check_track(
                                scale,
                                palette,
                                density,
                                motion,
                                caption,
                                egui::vec2(width, height),
                                zoom,
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn a_finger_drag_and_arrow_keys_operate_the_same_vertical_track() -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    let mut host = Harness::builder().build_ui_state(
        move |ui, value: &mut f64| {
            ui.spacing_mut().slider_width = 220.0;
            let slider = Slider::new(Id::unique("level"), "Level", scale)
                .vertical()
                .touch_thumb();
            if let Some(next) = slider.show(ui, *value, |v| format!("{v} %")) {
                *value = next;
            }
        },
        50.0,
    );
    let rect = host.get_by_role(Role::Slider).rect();
    for (pos, phase) in [
        (rect.center(), TouchPhase::Start),
        (rect.center_top(), TouchPhase::Move),
        (rect.center_top(), TouchPhase::End),
    ] {
        let pointer = if phase == TouchPhase::Move {
            Event::PointerMoved(pos)
        } else {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: phase == TouchPhase::Start,
                modifiers: Modifiers::NONE,
            }
        };
        host.input_mut().events.extend([
            Event::Touch {
                device_id: TouchDeviceId(1),
                id: TouchId(1),
                phase,
                pos,
                force: None,
            },
            pointer,
        ]);
        host.step();
    }
    assert_eq!(Some(*host.state()), Some(100.0), "touch reaches maximum");
    host.get_by_role(Role::Slider).focus();
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    assert_eq!(Some(*host.state()), Some(99.0), "key changes one step");
    Ok(())
}
