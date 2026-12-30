//! Contrast at the egui boundary for focus, selected text and progress.

use egui::accesskit::Role;
use egui::text::{CCursor, CCursorRange};
use egui::{Button, Color32, Key, Shape, Style, TextEdit};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb, Theme};
use flieder_egui::{appearance, progress};

fn rgb(colour: Color32) -> Rgb {
    assert!(colour.is_opaque(), "{colour:?} must be opaque");
    Rgb::new(colour.r(), colour.g(), colour.b())
}

#[test]
fn brand_progress_uses_status_ink_on_a_passive_track() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let host = Harness::new_ui(|ui| {
            appearance::complete(
                ui.style_mut(),
                &palette,
                flieder_egui::Density::Touch,
                appearance::Motion::Reduced,
            );
            progress::show(ui, 0.5, "50 %");
        });
        let bar = host.get_by_role(Role::ProgressIndicator).rect();
        assert!((bar.height() - 8.0).abs() < 0.1, "passive track {bar:?}");
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(r) if r.fill == appearance::colour(palette.success) && bar.contains(r.rect.center()))),
            "distinct progress ink in {mode:?}");
    }
}

#[test]
fn progress_has_a_separate_label_and_visible_fill() {
    let label = "Dateien lesen · 25 %";
    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::VIOLET);
        let harness = Harness::new_ui(|ui| {
            appearance::apply(ui.style_mut(), &palette);
            progress::show(ui, 0.25, label);
        });
        let indicator = harness.get_by_role_and_label(Role::ProgressIndicator, label);
        assert_eq!(
            indicator.accesskit_node().numeric_value(),
            Some(25.0),
            "{mode:?} value"
        );
        let rect = indicator.rect();
        let shapes = &harness.output().shapes;
        assert!(
            shapes.iter().any(|clip| matches!(&clip.shape,
                Shape::Rect(bar) if bar.fill == appearance::colour(palette.accent)
                    && rect.contains(bar.rect.center())
                    && rect.width().mul_add(-0.25, bar.rect.width()).abs() < 1.0
            )),
            "{mode:?} visible fill"
        );
        assert!(shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == label && !rect.intersects(text.visual_bounding_rect())
        )), "{mode:?} external text");
        assert!(
            palette.accent.contrast(palette.canvas) >= 3.0,
            "{mode:?} fill contrast"
        );
    }
}

#[test]
fn selected_button_and_text_field_paint_the_same_readable_pair() {
    for mode in Mode::ALL {
        for theme in Theme::BUILT_INS {
            check_selection(mode, theme);
        }
    }
}

fn check_selection(mode: Mode, theme: Theme) {
    let palette = Palette::new(mode, theme.accent());
    let mut style = Style::default();
    appearance::apply(&mut style, &palette);
    let selected = style.visuals.selection;
    let mut content = String::from("Edit");
    let mut harness = Harness::builder()
        .with_context_setup(appearance::install)
        .build_ui(|ui| {
            appearance::apply(ui.style_mut(), &palette);
            ui.add(Button::new("Toggle").selected(true));
            let caption = ui.label("Title");
            let mut field = TextEdit::singleline(&mut content).show(ui);
            let response = field.response.response.labelled_by(caption.id);
            response.request_focus();
            let range = CCursorRange::two(CCursor::new(0), CCursor::new(4));
            field.state.cursor.set_char_range(Some(range));
            field.state.store(ui.ctx(), response.id);
        });
    harness.run();
    let shapes = &harness.output().shapes;
    assert!(
        shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(field) if field.fill == appearance::colour(palette.control)
                && field.stroke.color == appearance::colour(palette.accent)
                && (field.stroke.width - selected.stroke.width).abs() < f32::EPSILON
        )),
        "{mode:?} focused input frame"
    );
    assert!(
        shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(button) if button.fill == selected.bg_fill
        )),
        "{mode:?} {theme:?} selected button"
    );
    assert!(shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == "Toggle" && text.fallback_color == selected.stroke.color
        )), "{mode:?} {theme:?} selected button label");
    assert!(
        shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == "Edit" && text.galley.rows.iter().any(|row| {
                let vertices = &row.visuals.mesh.vertices;
                vertices.iter().any(|v| v.color == selected.bg_fill)
                    && vertices.iter().any(|v| v.color == selected.stroke.color)
            })
        )),
        "{mode:?} text selection"
    );
}

#[test]
fn keyboard_focus_tracks_mode_changes_without_moving_the_field() {
    let mut value = String::from("Flieder");
    let mut harness = Harness::builder()
        .with_context_setup(appearance::install)
        .with_pixels_per_point(1.5)
        .build_ui_state(
            |ui, mode: &mut Mode| {
                appearance::apply(ui.style_mut(), &Palette::new(*mode, Rgb::VIOLET));
                let label = ui.label("Profile");
                ui.add(TextEdit::singleline(&mut value))
                    .labelled_by(label.id);
                ui.add(Button::new("Apply"));
            },
            Mode::Dark,
        );
    let initial = harness.get_by_label("Profile").rect();
    harness.key_press(Key::Tab);
    for mode in Mode::ALL {
        *harness.state_mut() = mode;
        harness.run();
        let field = harness.get_by_label("Profile");
        assert!(field.is_focused(), "{mode:?} field focus");
        assert_eq!(field.rect(), initial, "{mode:?} field bounds");
        let palette = Palette::new(mode, Rgb::VIOLET);
        assert!(
            harness
                .output()
                .shapes
                .iter()
                .any(|clip| matches!(&clip.shape,
                    Shape::Rect(frame) if frame.fill == appearance::colour(palette.control)
                        && frame.stroke.color == appearance::colour(palette.accent)
                )),
            "{mode:?} frame must follow the current palette"
        );
    }
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness.get_by_label("Apply").is_focused(),
        "tab leaves the field"
    );
    let palette = Palette::new(*harness.state(), Rgb::VIOLET);
    assert!(
        harness
            .output()
            .shapes
            .iter()
            .any(|clip| matches!(&clip.shape,
                Shape::Rect(frame) if frame.fill == appearance::colour(palette.control)
                    && frame.stroke.color == appearance::colour(palette.border)
                    && frame.rect.contains(initial.center())
            )),
        "resting border"
    );
}

#[test]
fn focused_read_only_text_keeps_its_transparent_surface_and_gains_an_outline() {
    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::VIOLET);
        let mut harness = Harness::builder()
            .with_context_setup(appearance::install)
            .build_ui(|ui| {
                appearance::apply(ui.style_mut(), &palette);
                let label = ui.label("Reference");
                ui.add(TextEdit::singleline(&mut "Flieder"))
                    .labelled_by(label.id);
            });
        let initial = harness.get_by_label("Reference").rect();
        harness.key_press(Key::Tab);
        harness.run();
        let field = harness.get_by_label("Reference");
        assert!(field.is_focused(), "{mode:?} read-only focus");
        assert_eq!(field.rect(), initial, "{mode:?} read-only bounds");
        assert!(
            harness
                .output()
                .shapes
                .iter()
                .any(|clip| matches!(&clip.shape,
                    Shape::Rect(frame) if frame.fill == Color32::TRANSPARENT
                        && frame.stroke.color == appearance::colour(palette.accent)
                        && frame.stroke.width >= 2.0
                        && frame.rect.contains(initial.center())
                )),
            "{mode:?} read-only focus outline"
        );
    }
}

#[test]
fn selection_is_distinct_from_the_field_and_preserves_focus() {
    for mode in Mode::ALL {
        let control = Palette::new(mode, Rgb::SKY).control;
        for accent in Theme::BUILT_INS.map(Theme::accent).into_iter().chain([
            Rgb::WHITE,
            Rgb::BLACK,
            control,
            Rgb::new(93, 46, 143),
        ]) {
            let palette = Palette::new(mode, accent);
            let mut style = Style::default();
            appearance::apply(&mut style, &palette);
            let visuals = &style.visuals;
            let fill = rgb(visuals.selection.bg_fill);
            let ink = rgb(visuals.selection.stroke.color);
            let field = rgb(visuals.text_edit_bg_color());
            assert!(
                ink.contrast(fill) >= mode.text_minimum(),
                "{mode:?} selected text"
            );
            assert!(
                rgb(visuals.widgets.active.bg_stroke.color).contrast(field) >= 3.0,
                "{mode:?} focused input frame"
            );
            assert!(
                fill.contrast(field) >= 3.0,
                "{mode:?} {accent:?} marked span vs field: {}",
                fill.contrast(field)
            );
            assert_eq!(
                rgb(visuals.table_selected_row_fill()),
                palette.selection,
                "{mode:?} row"
            );
            assert_eq!(
                rgb(visuals.widgets.active.bg_stroke.color),
                palette.accent,
                "{mode:?} keyboard focus"
            );
        }
    }
}
