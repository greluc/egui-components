//! Reading and editing profiles with independent keyboard targets.
use egui::accesskit::Role;
use egui::{Id, Key, Shape, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette};
use flieder_egui::inputs::{Annotation, Proposition, Suggestions};
use flieder_egui::reading::{Line, Lines};
use flieder_egui::{Density, Motion, appearance};

#[derive(Clone, Copy)]
struct Labels {
    lane: &'static str,
    editor: &'static str,
    detail: &'static str,
    error: &'static str,
}

const LABELS: [Labels; 2] = [
    Labels {
        lane: "Vorher",
        editor: "Suche",
        detail: "Farbe",
        error: "Schreibweise prüfen",
    },
    Labels {
        lane: "Before",
        editor: "Search",
        detail: "Colour",
        error: "Check spelling",
    },
];

#[test]
fn keyboard_and_markings_across_profiles() {
    for mode in Mode::ALL {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for size in [egui::vec2(640.0, 400.0), egui::vec2(1280.0, 800.0)] {
                for scale in [1.0, 1.5, 2.0] {
                    for labels in LABELS {
                        verify(mode, density, size, scale, labels);
                    }
                }
            }
        }
    }
}

fn verify(mode: Mode, density: Density, size: Vec2, scale: f32, labels: Labels) {
    let source = "0123456789".repeat(34);
    let lines = Lines::new(Id::unique("log"), 2);
    let palette = Palette::brand(mode);
    let mut host = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_context_setup(appearance::install)
        .build_ui_state(
            |ui, text: &mut String| {
                appearance::complete(ui.style_mut(), &palette, density, Motion::Reduced);
                let marks = [
                    Annotation::highlight(0, "Ä"),
                    Annotation::error(1, "ß", labels.error),
                ];
                let editor = Suggestions::new(Id::unique("editor"), labels.editor)
                    .max_height(90.0)
                    .annotations(&marks);
                let result = editor.show_response(
                    ui,
                    text,
                    &[Proposition::new(1, "A").detail(labels.detail)],
                    labels.detail,
                );
                assert!(
                    result.response.rect.height() <= 90.1,
                    "editor limit at {size:?}, {density:?}, {scale}"
                );
                lines.show_named(
                    ui,
                    None,
                    &[labels.lane],
                    |_, _| Some(Line::new("0", &source)),
                    |_, _, _| {},
                );
            },
            String::from("Äß"),
        );
    host.get_by_role_and_label(Role::ScrollView, labels.lane)
        .focus();
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    assert!(
        lines
            .column(&host.ctx, 0)
            .is_some_and(|lane| lane.offset > 0.0),
        "lane moves at {size:?}, {scale}, {density:?}"
    );
    let lane = host
        .get_by_role_and_label(Role::ScrollView, labels.lane)
        .rect();
    assert!(
        host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.stroke.color==appearance::colour(palette.accent)
                && lane.contains_rect(frame.rect)
                && clip.clip_rect.contains_rect(frame.rect)
        )),
        "visible focus at {size:?}, {mode:?}, {density:?}, {scale}"
    );
    let editor = host.get_by_role_and_label(Role::MultilineTextInput, labels.editor);
    assert!(editor.rect().height() <= 90.1, "accessibility bounds");
    assert!(
        host.query_by_label(labels.error).is_some(),
        "translated message remains visible"
    );
}
