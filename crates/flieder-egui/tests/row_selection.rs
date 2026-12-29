//! Selected row ink and leading markers in both reading directions.

use egui::{Align, Color32, Id, Layout, Rect, Shape};
use egui_kittest::Harness;
use flieder_egui::design::{ControlColours, Density, Focus, Mode, Palette, Rgb, Selection};
use flieder_egui::{Motion, ViewTheme, appearance, selection};

#[test]
fn the_marker_is_on_the_surrounding_surface_in_both_directions() {
    let palette = Palette::brand(Mode::LightContrast);
    let controls = ControlColours::new(
        Rgb::BLACK,
        Rgb::BLACK,
        Focus::new(Rgb::BLACK, Rgb::WHITE),
        Selection::new(Rgb::AUBERGINE, Rgb::WHITE, Rgb::BLACK),
    );
    let theme = ViewTheme::new(palette, Density::Touch, Motion::Reduced).with_controls(controls);
    for align in [Align::Min, Align::Max] {
        let host = Harness::new_ui(|ui| {
            theme.scope(ui, Id::unique("view"), |ui| {
                ui.with_layout(Layout::top_down(align), |ui| {
                    selection::row(ui, Id::unique("entry"), true, |ui| {
                        assert_eq!(ui.visuals().text_color(), Color32::WHITE, "row ink");
                        ui.label("Test");
                    });
                });
                assert_eq!(ui.visuals().text_color(), Color32::BLACK, "adjacent text");
            });
        });
        let mut fill = Rect::NOTHING;
        let mut mark = Rect::NOTHING;
        for clip in &host.output().shapes {
            if let Shape::Rect(frame) = &clip.shape {
                if frame.fill == appearance::colour(Rgb::AUBERGINE) {
                    fill = frame.rect;
                } else if frame.fill == Color32::BLACK {
                    mark = frame.rect;
                }
            }
        }
        assert!(
            fill.is_positive() && mark.is_positive(),
            "painted row and mark"
        );
        assert!((mark.width() - 3.0).abs() < f32::EPSILON, "marker width");
        if align == Align::Min {
            assert!(mark.right() < fill.left(), "LTR mark before the fill");
        } else {
            assert!(mark.left() > fill.right(), "RTL mark before the fill");
        }
    }
}
