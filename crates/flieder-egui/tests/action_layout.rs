//! Action rows and canvas focus across scales, roles and languages.

use egui::accesskit::Role;
use egui::{Align, FontId, Id, Key, Layout, Rect, Shape, StrokeKind, Ui, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette};
use flieder_egui::preview::Viewport;
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance};

const DENSITIES: [Density; 3] = [Density::Compact, Density::Comfortable, Density::Touch];

fn variants<'label>(id: Id, label: &'label str, palette: &Palette) -> [Action<'label>; 9] {
    [
        Action::primary(id.with(0), label, palette),
        Action::destructive(id.with(1), label),
        Action::new(id.with(2), label),
        Action::flat(id.with(3), label),
        Action::quiet_destructive(id.with(4), label),
        Action::toolbar(id.with(5), label),
        Action::toggle(id.with(6), label, true),
        Action::toggle(id.with(7), label, false),
        Action::link(id.with(8), label),
    ]
}

fn each_window(verify: impl Fn(Mode, Density, Vec2, f32)) {
    for mode in Mode::ALL {
        for density in DENSITIES {
            for size in [egui::vec2(640.0, 400.0), egui::vec2(1280.0, 800.0)] {
                for scale in [1.0, 1.5, 2.0] {
                    verify(mode, density, size, scale);
                }
            }
        }
    }
}

#[test]
fn action_width_matches_every_single_line_target() {
    each_window(|mode, density, size, scale| {
        let _host = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(scale)
            .build_ui(|ui| {
                let palette = appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
                for (column, label) in ["Löschen", "Delete"].into_iter().enumerate() {
                    for enabled in [true, false] {
                        ui.horizontal_wrapped(|ui| {
                            let id = Id::unique((column, enabled));
                            verify_widths(ui, variants(id, label, &palette), enabled);
                        });
                    }
                }
            });
    });
}

fn verify_widths(ui: &mut Ui, row: [Action<'_>; 9], enabled: bool) {
    for (index, action) in row.into_iter().enumerate() {
        let measured = action.width(ui);
        let drawn = ui.add_enabled(enabled, action).rect.width();
        assert!(
            (measured - drawn).abs() < 0.001,
            "variant {index} measured {measured} but drew {drawn}"
        );
    }
}

fn action_row<'label>(palette: &Palette, labels: [&'label str; 4]) -> [Action<'label>; 4] {
    let [first, second, third, last] = labels;
    [
        Action::new(Id::unique("first"), first),
        Action::primary(Id::unique("second"), second, palette),
        Action::destructive(Id::unique("third"), third),
        Action::new(Id::unique("last"), last),
    ]
}

fn right_aligned(ui: &mut Ui, palette: &Palette) {
    let row = action_row(palette, ["Standard", "Primary", "Delete", "Close"]);
    let width = 3.0_f32.mul_add(
        ui.spacing().item_spacing.x,
        row.iter().map(|action| action.width(ui)).sum::<f32>(),
    );
    ui.set_width(width);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let mut centre = None;
        for action in row {
            let measured = action.width(ui);
            let bounds = ui.add(action).rect;
            let baseline = centre.get_or_insert_with(|| bounds.center().y);
            assert!(
                (bounds.center().y - *baseline).abs() < 0.01
                    && (bounds.width() - measured).abs() < 0.01,
                "one complete line {bounds:?} at {measured}"
            );
        }
    });
}

#[test]
fn a_right_aligned_row_fits_exactly() {
    for density in DENSITIES {
        for mode in Mode::ALL {
            for size in [14.0, 21.0] {
                let host = Harness::builder()
                    .with_size(egui::vec2(480.0, 360.0))
                    .with_pixels_per_point(1.25)
                    .build_ui(|ui| {
                        let palette =
                            appearance::brand(ui.style_mut(), mode, density, Motion::Standard);
                        ui.style_mut().override_font_id = Some(FontId::proportional(size));
                        right_aligned(ui, &palette);
                    });
                for name in ["Standard", "Primary", "Delete", "Close"] {
                    single_line(&host, name);
                }
            }
        }
    }
}

fn single_line<T>(host: &Harness<'_, T>, caption: &str) {
    assert!(
        host.output()
            .shapes
            .iter()
            .any(|entry| matches!(&entry.shape, Shape::Text(text)
        if text.galley.text()==caption && text.galley.rows.len()==1)),
        "one line for {caption}"
    );
}

#[test]
fn a_short_final_label_moves_whole_at_the_boundary_and_after_a_language_change() {
    for spare in [-0.5, 0.0, 0.5] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(640.0, 400.0))
            .with_pixels_per_point(1.5)
            .build_ui_state(
                |ui, english: &mut bool| {
                    let palette = appearance::brand(
                        ui.style_mut(),
                        Mode::Dark,
                        Density::Touch,
                        Motion::Reduced,
                    );
                    let labels = if *english {
                        ["Add item …", "Import …", "Edit …", "Delete"]
                    } else {
                        [
                            "Fahrzeug hinzufügen …",
                            "Importieren …",
                            "Ändern …",
                            "Löschen",
                        ]
                    };
                    let [first, second, third, last] = labels;
                    let row = [
                        Action::primary(Id::unique(0), first, &palette),
                        Action::new(Id::unique(1), second),
                        Action::new(Id::unique(2), third),
                        Action::destructive(Id::unique(3), last),
                    ];
                    let width = 3.0_f32.mul_add(
                        ui.spacing().item_spacing.x,
                        row.iter().map(|action| action.width(ui)).sum::<f32>(),
                    );
                    ui.set_width(width + spare);
                    ui.horizontal_wrapped(|ui| {
                        let [a, _, _, last]: [Rect; 4] = row.map(|action| ui.add(action).rect);
                        assert_eq!(
                            last.top() >= a.bottom(),
                            spare < 0.0,
                            "{a:?} {last:?}, spare {spare}"
                        );
                    });
                },
                false,
            );
        single_line(&host, "Löschen");
        *host.state_mut() = true;
        host.run();
        single_line(&host, "Delete");
    }
}

#[test]
fn the_canvas_keeps_a_complete_ring_and_reset_is_not_a_drag() {
    each_window(|mode, density, size, scale| {
        for (drawing, reset) in [("Zeichnung", "Zurücksetzen"), ("Drawing", "Reset")] {
            let mut host = Harness::builder()
                .with_size(size)
                .with_pixels_per_point(scale)
                .build_ui_state(
                    |ui, state: &mut (bool, bool)| {
                        let _palette =
                            appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
                        ui.set_clip_rect(ui.available_rect_before_wrap().shrink(1.0));
                        let view = Viewport::new(Id::unique("preview"), drawing).canvas().show(
                            ui,
                            reset,
                            |_| {},
                        );
                        assert!(
                            ui.clip_rect()
                                .contains_rect(ViewTheme::focus_rect(&view.response)),
                            "visible at clipping boundary"
                        );
                        assert!(
                            view.visible.intersect(view.tools).area() <= 0.0,
                            "separate reset"
                        );
                        state.0 |= view.reset;
                        state.1 |= view.response.clicked() || view.response.dragged();
                    },
                    (false, false),
                );
            host.get_by_role_and_label(Role::Canvas, drawing).focus();
            host.run();
            let complete_ring = host.output().shapes.iter().any(|entry| {
                matches!(&entry.shape, Shape::Rect(r)
                if r.stroke_kind == StrokeKind::Outside && r.stroke.width >= 2.0
                && entry.clip_rect.contains_rect(r.rect.expand(r.stroke.width)))
            });
            assert!(complete_ring, "whole focus ring at {scale}× for {drawing}");
            host.key_press(Key::Home);
            host.run();
            assert_eq!(*host.state(), (true, false), "keyboard reset");
            *host.state_mut() = (false, false);
            host.get_by_label(reset).click();
            host.run();
            assert_eq!(*host.state(), (true, false), "pointer reset");
        }
    });
}
