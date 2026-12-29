//! Compare the text, focus and thumb drawn for a phased slider with its accessible values.

use std::error::Error;

use egui::accesskit::Role;
use egui::{Color32, Id, Key, Rect, Shape, StrokeKind, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode, Palette, Rgb};
use flieder_egui::inputs::{Change, Scale, Slider};
use flieder_egui::{Motion, appearance};

const LABEL: &str = "A deliberately long description of a setting · مستوى A-07";
const READOUTS: [(f64, &str); 5] = [
    (0.0, "0%"),
    (40.0, "6.3%"),
    (52.0, "13%"),
    (88.0, "100%"),
    (100.0, "200%"),
];

fn curve(mode: Mode, zoom: f32, scale: Scale) -> Harness<'static, f64> {
    Harness::builder()
        .with_size(egui::vec2(235.0, 300.0))
        .with_pixels_per_point(zoom)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui: &mut Ui, current: &mut f64| {
                let _palette =
                    appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
                let control = Slider::new(Id::unique("curve"), LABEL, scale);
                let format = |step: f64| {
                    READOUTS
                        .iter()
                        .find(|(n, _)| n.eq(&step))
                        .map_or_else(|| step.to_string(), |(_, text)| (*text).to_owned())
                };
                if let Some(Change::Commit { value, .. }) =
                    control.show_phased(ui, *current, format)
                {
                    *current = value;
                }
            },
            50.0,
        )
}

fn contrast(ink: Color32, canvas: Rgb) -> f64 {
    assert!(ink.is_opaque(), "{ink:?} must be opaque");
    Rgb::new(ink.r(), ink.g(), ink.b()).contrast(canvas)
}

fn check_caption(host: &Harness<'_, f64>, mode: Mode, caption: &str) {
    let visible = host.output().shapes.iter().any(|clip| {
        let Shape::Text(text) = &clip.shape else {
            return false;
        };
        let ink = text.override_text_color.unwrap_or(text.fallback_color);
        let bounds = Rect::from_min_size(text.pos, text.galley.size());
        text.galley.text() == caption
            && !text.galley.elided
            && clip.clip_rect.contains_rect(bounds)
            && contrast(ink, Palette::brand(mode).canvas) >= mode.text_minimum()
    });
    assert!(
        visible,
        "{mode:?} lays out {caption} in full with sufficient contrast"
    );
}

#[test]
fn the_readout_matches_the_accessible_step_on_input() -> Result<(), Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    for mode in Mode::ALL {
        for zoom in [1.5, 2.0] {
            let mut host = curve(mode, zoom, scale);
            for (step, expected) in READOUTS {
                host.get_by_role(Role::Slider).set_value_accesskit(step);
                host.step();
                assert!(host.state().eq(&step), "immediate commit");
                let slider = host.get_by_role_and_label(Role::Slider, LABEL);
                let node = slider.accesskit_node().data();
                assert_eq!(
                    node.numeric_value_step(),
                    Some(1.0),
                    "single-step increment"
                );
                assert_eq!(node.numeric_value(), Some(step), "unconverted numeric step");
                assert_eq!(node.value(), Some(expected), "accessible text with unit");
                check_caption(&host, mode, LABEL);
                check_caption(&host, mode, expected);
            }
        }
    }
    Ok(())
}

#[test]
fn focus_and_thumb_remain_distinguishable_at_large_scales() -> Result<(), Box<dyn Error>> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    for mode in Mode::ALL {
        let canvas = Palette::brand(mode).canvas;
        for zoom in [1.5, 2.0] {
            let mut host = curve(mode, zoom, scale);
            host.key_press(Key::Tab);
            host.run();
            let slider = host.get_by_role(Role::Slider);
            assert!(slider.is_focused(), "tab focus");
            let rect = slider.rect();
            let shapes = &host.output().shapes;
            assert!(
                shapes.iter().any(|clip| matches!(&clip.shape,
                    Shape::Rect(frame) if frame.stroke_kind == StrokeKind::Outside
                        && frame.rect.contains_rect(rect)
                        && clip.clip_rect.contains_rect(frame.rect.expand(frame.stroke.width))
                        && frame.stroke.width >= 2.0
                        && contrast(frame.stroke.color, canvas) >= 3.0
                )),
                "{mode:?} at {zoom} has an unclipped focus ring"
            );
            assert!(
                shapes.iter().any(|clip| matches!(&clip.shape,
                    Shape::Circle(thumb) if thumb.center.distance(rect.center()) < 0.01
                        && contrast(thumb.fill, canvas) >= 3.0
                )),
                "{mode:?} at {zoom} shows the thumb at the midpoint"
            );
        }
    }
    Ok(())
}
