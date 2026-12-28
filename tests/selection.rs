//! Contrast at the egui boundary for focus, selected text and progress.

use egui::accesskit::Role;
use egui::text::{CCursor, CCursorRange};
use egui::{Button, Color32, Shape, Style, TextEdit};
use egui_components::design::{Mode, Palette, Rgb};
use egui_components::{appearance, progress};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

fn rgb(colour: Color32) -> Rgb {
    assert!(colour.is_opaque(), "{colour:?} must be opaque");
    Rgb::new(colour.r(), colour.g(), colour.b())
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
        let palette = Palette::new(mode, Rgb::SKY);
        let mut style = Style::default();
        appearance::apply(&mut style, &palette);
        let selected = style.visuals.selection;
        let mut content = String::from("Edit");
        let mut harness = Harness::new_ui(|ui| {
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
                    && field.stroke == selected.stroke
            )),
            "{mode:?} focused input frame"
        );
        assert!(
            shapes.iter().any(|clip| matches!(&clip.shape,
                Shape::Rect(button) if button.fill == selected.bg_fill
            )),
            "{mode:?} selected button"
        );
        assert!(shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == "Toggle" && text.fallback_color == selected.stroke.color
        )), "{mode:?} selected button label");
        assert!(shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == "Edit" && text.galley.rows.iter().any(|row| {
                let vertices = &row.visuals.mesh.vertices;
                vertices.iter().any(|v| v.color == selected.bg_fill)
                    && vertices.iter().any(|v| v.color == selected.stroke.color)
            })
        )), "{mode:?} text selection");
    }
}

#[test]
fn selection_is_distinct_from_the_field_and_preserves_focus() {
    for mode in Mode::ALL {
        let control = Palette::new(mode, Rgb::SKY).control;
        for accent in [Rgb::SKY, Rgb::VIOLET, Rgb::WHITE, Rgb::BLACK, control] {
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
            assert!(ink.contrast(field) >= 3.0, "{mode:?} focused input frame");
            assert!(
                fill.contrast(field) > palette.selection.contrast(field),
                "{mode:?} marked span"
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
