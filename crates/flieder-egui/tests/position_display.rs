//! Compare the positioned text and both accessible readouts with the host's palette.

use egui::accesskit::Role;
use egui::{Align, Id, Layout, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Position, PositionPreview};
use flieder_egui::{Motion, appearance};

const ACROSS: &str = "Horizontal position on the preview surface · X";
const DOWN: &str = "Vertical position on the preview surface · Y";
const NAME: &str = "Name · اسم A-07";

#[test]
fn narrow_views_preserve_the_physical_origin_and_the_full_logical_copy() {
    for mode in Mode::ALL {
        for zoom in [1.5, 2.0] {
            for align in [Align::Min, Align::Max] {
                let host = Harness::builder()
                    .with_size(egui::vec2(180.0, 620.0))
                    .with_pixels_per_point(zoom)
                    .allow_missing_glyphs()
                    .build_ui(move |ui| {
                        let palette = appearance::brand(
                            ui.style_mut(),
                            mode,
                            Density::Touch,
                            Motion::Reduced,
                        );
                        ui.with_layout(Layout::top_down(align), |ui| {
                            let preview = PositionPreview::new(Id::unique("caption"), ACROSS, DOWN);
                            let size = egui::vec2(ui.available_width(), 160.0);
                            let change =
                                preview.show(ui, size, Position::new(0.0, 1.0), NAME, |n| {
                                    format!("{:.0} %", n * 100.0)
                                });
                            assert!(change.is_none(), "read-only layout");
                        });
                        assert!(
                            palette.text.contrast(palette.control) >= mode.text_minimum(),
                            "text on marker"
                        );
                        assert!(palette.border.contrast(palette.panel) >= 3.0, "marker edge");
                    });
                let marker = host.get_by_role_and_label(Role::Label, NAME).rect();
                let x = host.get_by_role_and_label(Role::Slider, ACROSS);
                let y = host.get_by_role_and_label(Role::Slider, DOWN);
                assert!(x.rect().bottom() < y.rect().top(), "stack both axes");
                assert!(
                    (marker.left() - x.rect().left()).abs() < 1.0,
                    "physical left edge"
                );
                assert_eq!(x.accesskit_node().data().value(), Some("0 %"), "left");
                assert_eq!(y.accesskit_node().data().value(), Some("100 %"), "bottom");
                for caption in [ACROSS, DOWN, NAME, "0 %", "100 %"] {
                    let painted = host.output().shapes.iter().any(|clip| {
                        let Shape::Text(text) = &clip.shape else {
                            return false;
                        };
                        let bounds = text.galley.rect.translate(text.pos.to_vec2());
                        if text.galley.text() != caption {
                            return false;
                        }
                        assert!(
                            clip.clip_rect.contains_rect(bounds),
                            "{caption}: {bounds:?} in {:?}, {:?}, {align:?}",
                            clip.clip_rect,
                            text.galley.rect
                        );
                        assert!(
                            caption != NAME || marker.contains_rect(bounds),
                            "marker {marker:?} contains {bounds:?}"
                        );
                        !text.galley.elided
                    });
                    assert!(painted, "{caption} at {zoom} in {mode:?}, {align:?}");
                }
            }
        }
    }
}
