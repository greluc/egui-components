//! Passive colour samples preserve the host data and accessible identity.

use egui::accesskit::{Action, Role};
use egui::{Color32, Id, Key, Shape, Stroke, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::{Motion, appearance, status};

const BORDER: Stroke = Stroke {
    width: 1.0,
    color: Color32::from_rgb(92, 107, 138),
};
const SPECTRUM: [Color32; 6] = [
    Color32::RED,
    Color32::from_rgb(255, 128, 0),
    Color32::YELLOW,
    Color32::GREEN,
    Color32::BLUE,
    Color32::from_rgb(128, 0, 255),
];

#[test]
fn solid_samples_keep_their_colours_and_diameter_in_disabled_rows() {
    let samples = [
        (Color32::from_rgb(1, 2, 3), Color32::from_rgb(4, 5, 6)),
        (
            Color32::from_rgb(19, 46, 209),
            Color32::from_rgb(9, 21, 142),
        ),
        (Color32::from_rgb(131, 148, 191), BORDER.color),
    ];
    for mode in Mode::ALL {
        for scale in [1.0, 1.5, 2.0] {
            let host = Harness::builder()
                .with_pixels_per_point(scale)
                .build_ui(|ui| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Compact, Motion::Reduced);
                    ui.visuals_mut().disabled_alpha = 0.3;
                    ui.disable();
                    for (id, (fill, edge)) in samples.into_iter().enumerate() {
                        let stroke = Stroke::new(1.0, edge);
                        let response =
                            status::swatch(ui, Id::unique(id), "Sample", 10.0, &[fill], stroke);
                        assert!(
                            response.is_some_and(|r| r.rect.size() == Vec2::splat(10.0)),
                            "fixed diameter"
                        );
                    }
                });
            assert_eq!(
                host.query_all_by_role_and_label(Role::Image, "Sample")
                    .count(),
                samples.len(),
                "named samples"
            );
            for (fill, edge) in samples {
                assert!(
                    host.output().shapes.iter().any(|clip| {
                        matches!(&clip.shape, Shape::Circle(circle)
                        if circle.fill == fill && circle.stroke == Stroke::new(1.0, edge)
                            && (circle.radius - 4.5).abs() < f32::EPSILON)
                    }),
                    "unmodified {fill:?} and {edge:?} at {mode:?} / {scale}"
                );
            }
        }
    }
}

#[test]
fn the_diagonal_runs_from_top_left_to_bottom_right_inside_the_clip() -> Result<(), &'static str> {
    for disabled in [false, true] {
        let host = Harness::builder()
            .with_pixels_per_point(2.0)
            .build_ui(|ui| {
                ui.set_width(10.0);
                let mut clip = ui.clip_rect();
                clip.max.x = ui.cursor().left() + 8.0;
                ui.set_clip_rect(clip);
                if disabled {
                    ui.disable();
                }
                let response =
                    status::swatch(ui, Id::unique("mix"), "Spectrum", 10.0, &SPECTRUM, BORDER);
                assert!(response.is_some(), "valid spectrum");
            });
        let sample = host.get_by_role_and_label(Role::Image, "Spectrum").rect();
        let centre = sample.center();
        let mesh = host
            .output()
            .shapes
            .iter()
            .find_map(|clip| {
                if let Shape::Mesh(mesh) = &clip.shape {
                    assert!(clip.clip_rect.right() <= sample.left() + 8.0, "outer clip");
                    Some(mesh)
                } else {
                    None
                }
            })
            .ok_or("missing gradient")?;
        assert!(
            mesh.is_valid() && !mesh.indices.is_empty(),
            "connected triangles"
        );
        assert!(
            mesh.vertices
                .iter()
                .all(|v| v.pos.distance(centre) <= 4.501),
            "round fill"
        );
        let mut previous = f32::NEG_INFINITY;
        for colour in SPECTRUM {
            let vertex = mesh
                .vertices
                .iter()
                .find(|v| v.color == colour)
                .ok_or("missing colour stop")?;
            let offset = vertex.pos - centre;
            let position = offset.x + offset.y;
            assert!(position > previous, "ordered stop {colour:?}");
            previous = position;
        }
        assert!(
            host.output().shapes.iter().any(|clip| {
                matches!(&clip.shape, Shape::Circle(c)
                if c.center == centre && c.stroke == BORDER && c.fill == Color32::TRANSPARENT)
            }),
            "separate outline"
        );
    }
    Ok(())
}

#[test]
fn an_image_keeps_its_identity_across_rename_and_reordering_without_taking_focus() {
    let mut host = Harness::builder().build_ui_state(
        |ui, swapped: &mut bool| {
            let entries = if *swapped {
                [(2, "Blau"), (1, "Rot")]
            } else {
                [(1, "Red"), (2, "Blue")]
            };
            for (key, name) in entries {
                ui.horizontal(|ui| {
                    let response =
                        status::swatch(ui, Id::unique(key), name, 12.0, &SPECTRUM, BORDER);
                    assert!(
                        response.is_some_and(|r| !r.sense.senses_click() && !r.clicked()),
                        "passive image"
                    );
                    ui.label(name);
                });
            }
            let _next = ui.button("Next");
        },
        false,
    );
    let sample = host.get_by_role_and_label(Role::Image, "Red");
    let id = sample.accesskit_node().id();
    sample.click();
    host.run();
    host.key_press(Key::Tab);
    host.run();
    let next = host.get_by_label("Next").rect();
    *host.state_mut() = true;
    host.run();
    let sample = host.get_by_role_and_label(Role::Image, "Rot");
    let node = sample.accesskit_node().data();
    assert_eq!(sample.accesskit_node().id(), id, "stable host identity");
    assert_eq!(sample.rect().size(), Vec2::splat(12.0), "host size");
    assert!(
        !node.supports_action(Action::Click)
            && !node.supports_action(Action::Focus)
            && node.live().is_none(),
        "passive semantics"
    );
    assert!(host.get_by_label("Next").is_focused(), "tab skips samples");
    assert_eq!(
        host.get_by_label("Next").rect(),
        next,
        "no reflow on rename"
    );
}

#[test]
fn narrow_rows_fit_the_sample_before_reserving_the_border() {
    let host = Harness::new_ui(|ui| {
        ui.set_width(6.0);
        let pair = [Color32::RED, Color32::BLUE];
        let sample = status::swatch(ui, Id::unique("fit"), "Small", 10.0, &pair, Stroke::NONE);
        assert!(
            sample.is_some_and(|r| r.rect.size() == Vec2::splat(6.0)),
            "fit to narrow width"
        );
        ui.scope(|ui| {
            ui.set_width(2.0);
            let hidden = status::swatch(ui, Id::unique("hidden"), "No fill", 10.0, &pair, BORDER);
            assert!(hidden.is_none(), "no interior left after fitting");
        });
    });
    assert_eq!(host.query_all_by_role(Role::Image).count(), 1, "one image");
}

#[test]
fn incomplete_or_invalid_input_reserves_no_space() {
    let host = Harness::new_ui(|ui| {
        let before = ui.cursor();
        let excessive = vec![Color32::BLUE; usize::from(u16::MAX) + 1];
        for (name, diameter, fill, width) in [
            (" ", 10.0, SPECTRUM.as_slice(), 1.0),
            ("Empty", 10.0, &[], 1.0),
            ("Excessive", 10.0, excessive.as_slice(), 1.0),
            ("Small", 0.0, &SPECTRUM, 1.0),
            ("Invalid", f32::NAN, &SPECTRUM, 1.0),
            ("Infinite", f32::INFINITY, &SPECTRUM, 1.0),
            ("Wide", 10.0, &SPECTRUM, 5.0),
            ("Negative", 10.0, &SPECTRUM, -1.0),
            ("Border", 10.0, &SPECTRUM, f32::NAN),
        ] {
            let edge = Stroke::new(width, Color32::BLACK);
            assert!(
                status::swatch(ui, Id::unique(name), name, diameter, fill, edge).is_none(),
                "reject {name}"
            );
        }
        assert_eq!(ui.cursor(), before, "no layout side effects");
    });
    assert!(host.query_by_role(Role::Image).is_none(), "no empty image");
}
