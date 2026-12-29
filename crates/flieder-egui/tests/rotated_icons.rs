//! Host-selected size, angle and colour on a reusable monochrome outline.

#![cfg(feature = "icons")]

use std::f32::consts::FRAC_PI_3;

use egui::emath::Rot2;
use egui::{Color32, Id, Mesh, Pos2, Rect, Shape, TextureOptions, Vec2};
use egui_kittest::Harness;
use flieder_egui::design::{Density, Mode, Palette, Rgb};
use flieder_egui::icons::{Icon, IconSize};
use flieder_egui::{Motion, ViewTheme, appearance};

const GRID: f32 = 24.0;
const SIDE: f32 = 31.5;
const SCALE: f32 = 1.25;
const PERSONAL: Color32 = Color32::from_rgb(0x36, 0xa7, 0xb7);

#[test]
fn the_same_rotated_outline_uses_the_current_semantic_and_personal_colours() -> Result<(), String> {
    let mask = Icon::Expand.rasterize(IconSize::Large, SIDE * SCALE / GRID)?;
    assert_eq!(mask.resolution(), [39, 39], "rounded physical resolution");
    assert!(
        mask.pixels().iter().any(|pixel| pixel.a() > 0),
        "visible outline"
    );
    assert!(
        mask.pixels()
            .iter()
            .all(|pixel| *pixel == Color32::from_white_alpha(pixel.a())),
        "the mask stores coverage independently of its tint"
    );
    let mut pending = Some(mask);
    let mut texture = None;
    let mut host = Harness::builder()
        .with_pixels_per_point(SCALE)
        .build_ui_state(
            move |ui, theme: &mut ViewTheme| {
                if let Some(mask) = pending.take() {
                    texture = Some(
                        ui.ctx()
                            .load_texture("expand", mask, TextureOptions::LINEAR),
                    );
                }
                if let Some(mask) = &texture {
                    theme.scope(ui, Id::unique("tools"), |ui| {
                        let side = Vec2::splat(SIDE);
                        let uv = Rect::from_min_size(Pos2::ZERO, Vec2::splat(1.0));
                        for ink in [appearance::colour(theme.palette.accent), PERSONAL] {
                            let (_, space) = ui.allocate_space(side * std::f32::consts::SQRT_2);
                            let mut mesh = Mesh::with_texture(mask.id());
                            mesh.add_rect_with_uv(
                                Rect::from_center_size(space.center(), side),
                                uv,
                                ink,
                            );
                            mesh.rotate(Rot2::from_angle(FRAC_PI_3), space.center());
                            ui.painter().add(mesh);
                        }
                    });
                }
            },
            ViewTheme::new(Palette::brand(Mode::Light), Density::Touch, Motion::Reduced),
        );
    let mut texture_id = None;
    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::TEAL);
        host.state_mut().palette = palette;
        host.step();
        let mut meshes = host.output().shapes.iter().filter_map(|shape| {
            let Shape::Mesh(mesh) = &shape.shape else {
                return None;
            };
            Some(mesh)
        });
        for ink in [appearance::colour(palette.accent), PERSONAL] {
            let mesh = meshes.next().ok_or("missing rotated outline")?;
            assert_eq!(
                mesh.texture_id,
                *texture_id.get_or_insert(mesh.texture_id),
                "{mode:?} reuses the mask for {ink:?}"
            );
            assert_eq!(mesh.vertices.len(), 4, "{mode:?} square for {ink:?}");
            let centre = mesh.calc_bounds().center();
            for vertex in &mesh.vertices {
                assert_eq!(vertex.color, ink, "{mode:?} first frame");
                let local = Rot2::from_angle(-FRAC_PI_3) * (vertex.pos - centre);
                let source = (vertex.uv.to_vec2() - Vec2::splat(0.5)) * SIDE;
                assert!(
                    (local - source).length() < 0.001,
                    "{mode:?} rotated corner for {ink:?}: {local:?}, expected {source:?}"
                );
            }
        }
        assert!(meshes.next().is_none(), "{mode:?} exactly two draws");
    }
    Ok(())
}
