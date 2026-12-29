//! View-specific palettes for controls, nested layouts and pop-ups.

use std::error::Error;

use egui::{Color32, Id, Popup, Shape, StrokeKind, Style, TextEdit, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{
    ControlColours, ControlSurfaces, Density, Focus, Mode, Palette, Rgb, Selection,
};
use flieder_egui::{Action, Field, Motion, ViewTheme, appearance, dialog, selection};

fn pack(mode: Mode) -> ViewTheme {
    let palette = Palette::new(mode, Rgb::TEAL);
    let controls = ControlColours::new(
        Rgb::AUBERGINE,
        Rgb::BLACK,
        Focus::new(Rgb::BLACK, Rgb::WHITE),
        Selection::new(Rgb::AUBERGINE, Rgb::WHITE, Rgb::BLACK),
    );
    ViewTheme::new(palette, Density::Compact, Motion::Reduced).with_controls(controls)
}

#[test]
fn a_pack_can_separate_button_states_from_the_field_and_row() -> Result<(), Box<dyn Error>> {
    let mut theme = pack(Mode::Light);
    let raised = Rgb::WHITE;
    let hover = Rgb::new(0xef, 0xee, 0xed);
    let pressed = Rgb::new(0xe4, 0xe4, 0xe4);
    let controls = theme
        .controls
        .ok_or("missing pack")?
        .with_surfaces(ControlSurfaces::new(raised, hover, pressed));
    controls.validate(&theme.palette)?;
    theme.controls = Some(controls);
    let mut style = Style::default();
    theme.apply(&mut style);
    let widgets = &style.visuals.widgets;
    assert_eq!(widgets.inactive.bg_fill, Color32::WHITE, "raised button");
    assert_eq!(
        widgets.hovered.weak_bg_fill,
        appearance::colour(hover),
        "hover"
    );
    assert_eq!(
        widgets.active.bg_fill,
        appearance::colour(pressed),
        "pressed"
    );
    assert_eq!(
        style.visuals.text_edit_bg_color(),
        appearance::colour(theme.palette.control),
        "sunken field"
    );
    assert_eq!(
        style.visuals.table_selected_row_fill(),
        appearance::colour(Rgb::AUBERGINE),
        "selected row"
    );
    let mut bad = controls;
    bad.surfaces = Some(ControlSurfaces::new(raised, hover, theme.palette.text));
    assert!(
        bad.validate(&theme.palette).is_err(),
        "unreadable pressed label"
    );
    Ok(())
}

#[test]
fn sibling_views_and_their_popups_keep_separate_styles() {
    let dark = Palette::new(Mode::Dark, Rgb::SKY);
    let other = ViewTheme::new(dark, Density::Touch, Motion::Standard);
    let mut harness = Harness::builder().build_ui_state(
        |ui, first: &mut ViewTheme| {
            let outer = ui.style().clone();
            ui.horizontal(|ui| {
                check_view(ui, first, "west", Rgb::AUBERGINE);
                check_view(ui, &other, "east", dark.accent);
            });
            assert_eq!(ui.style(), &outer, "the parent style stays intact");
        },
        pack(Mode::Light),
    );
    *harness.state_mut() = pack(Mode::LightContrast);
    harness.run();
}

fn check_view(ui: &mut Ui, theme: &ViewTheme, name: &'static str, link: Rgb) {
    let id = Id::unique(name);
    theme.scope(ui, id, |ui| {
        let expected = appearance::colour(link);
        assert_eq!(ui.visuals().hyperlink_color, expected, "{name} links");
        let opener = ui.add(Action::new(id.with("open"), name));
        let popup = theme.popup(Popup::from_response(&opener), |ui| {
            ui.label(name);
            ui.visuals().hyperlink_color
        });
        assert_eq!(
            popup.map(|inner| inner.inner),
            Some(expected),
            "{name} pop-up"
        );
    });
}

fn has_ink(shape: &Shape, label: &str, ink: Color32) -> bool {
    let Shape::Text(text) = shape else {
        return false;
    };
    if text.galley.text() != label {
        return false;
    }
    text.galley.rows.iter().any(|row| {
        row.visuals.mesh.vertices.iter().any(|vertex| {
            let colour = if vertex.color == Color32::PLACEHOLDER {
                text.fallback_color
            } else {
                vertex.color
            };
            text.override_text_color.unwrap_or(colour) == ink
        })
    })
}

#[test]
fn contrasting_views_paint_their_own_canvas_and_protect_nested_controls() {
    let light = pack(Mode::LightContrast);
    let dark = ViewTheme::new(
        Palette::brand(Mode::Dark),
        Density::Compact,
        Motion::Reduced,
    );
    let mut host = Harness::new_ui(|ui| {
        ui.horizontal(|ui| {
            dark.scope(ui, Id::unique("dark"), |ui| {
                ui.label("Dark view");
            });
            light.scope(ui, Id::unique("light"), |ui| {
                ui.label("Light view");
                selection::row(ui, Id::unique("row"), true, |ui| {
                    ui.label("Selected");
                    ui.add(Action::new(Id::unique("tools"), "Tools"));
                });
            });
        });
    });
    host.run();
    let shapes = &host.output().shapes;
    for (label, theme) in [("Dark view", dark), ("Light view", light)] {
        let centre = host.get_by_label(label).rect().center();
        assert!(shapes.iter().any(|clip| matches!(&clip.shape, Shape::Rect(frame)
           if frame.rect.contains(centre) && frame.fill == appearance::colour(theme.palette.canvas))),
            "{label} canvas");
    }
    for (label, ink) in [("Selected", Color32::WHITE), ("Tools", Color32::BLACK)] {
        assert!(
            shapes.iter().any(|clip| has_ink(&clip.shape, label, ink)),
            "{label} ink"
        );
    }
}

#[test]
fn nested_default_and_modal_preview_resolve_their_own_selection() {
    let theme = pack(Mode::LightContrast);
    let nested = ViewTheme::new(Palette::brand(Mode::Light), Density::Touch, Motion::Reduced);
    let mut host = Harness::new_ui(|ui| {
        theme.scope(ui, Id::unique("parent"), |ui| {
            nested.scope(ui, Id::unique("nested"), |ui| {
                selection::row(ui, Id::unique("inner"), true, |ui| {
                    assert_eq!(
                        ui.visuals().text_color(),
                        appearance::colour(nested.palette.text),
                        "inner ink"
                    );
                    ui.label("Item");
                });
            });
            let open = ui.button("Preview");
            let visible = dialog::preview(ui, &open, true, "View", "Close", |ui| {
                selection::row(ui, Id::unique("outer"), true, |ui| {
                    assert_eq!(
                        ui.visuals().text_color(),
                        Color32::WHITE,
                        "modal inherits row ink"
                    );
                    ui.label("Example");
                });
            });
            assert!(visible, "keep preview open");
        });
    });
    host.run();
}

#[test]
fn field_inside_a_detached_popup_keeps_the_two_pack_strokes() {
    let theme = pack(Mode::LightContrast);
    let mut value = String::from("Title");
    let mut host = Harness::builder()
        .with_context_setup(appearance::install)
        .build_ui(|ui| {
            let open = ui.button("Settings");
            theme.popup(Popup::from_response(&open), |ui| {
                let editor = TextEdit::singleline(&mut value);
                ui.add(Field::new(Id::unique("name"), "Name", editor))
                    .request_focus();
            });
        });
    host.run();
    assert!(host.get_by_label("Name").is_focused(), "field focus");
    for colour in [Color32::WHITE, Color32::BLACK] {
        assert!(
            host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.stroke_kind == StrokeKind::Outside
                && frame.stroke.color == colour)),
            "field stroke {colour:?}"
        );
    }
}

#[test]
fn selected_items_use_their_own_ink_while_focus_and_primary_edges_remain_visible() {
    let theme = pack(Mode::LightContrast);
    let mut host = Harness::new_ui(|ui| {
        theme.scope(ui, Id::unique("tools"), |ui| {
            ui.add(Action::toggle(Id::unique("grid"), "Grid", true));
            ui.add(Action::primary(Id::unique("save"), "Save", &theme.palette));
        });
    });
    host.get_by_label("Grid").focus();
    host.run();
    let grid = host.get_by_label("Grid").rect();
    let save = host.get_by_label("Save").rect();
    let shapes = &host.output().shapes;
    assert!(
        shapes
            .iter()
            .any(|clip| matches!(&clip.shape, Shape::Rect(frame)
        if frame.rect.contains(grid.center()) && frame.fill == appearance::colour(Rgb::AUBERGINE))),
        "pack selection differs from the text selection"
    );
    assert!(
        shapes
            .iter()
            .any(|clip| has_ink(&clip.shape, "Grid", Color32::WHITE)),
        "selected label uses the pack ink"
    );
    assert!(
        shapes
            .iter()
            .any(|clip| matches!(&clip.shape, Shape::Rect(frame)
        if frame.rect.contains(save.center()) && frame.stroke.color == Color32::BLACK)),
        "primary edge comes from the pack"
    );
    for (width, tone) in [(1.0, Color32::WHITE), (2.0, Color32::BLACK)] {
        assert!(shapes.iter().any(|clip| matches!(&clip.shape, Shape::Rect(frame)
            if frame.rect.contains(grid.center()) && frame.stroke_kind == StrokeKind::Outside
                && frame.stroke.color == tone && (frame.stroke.width - width).abs() < f32::EPSILON)),
            "focus stroke {tone:?}");
    }
}
