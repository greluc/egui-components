//! The visible surface, hit target and accessible bounds share a measured layout.

use egui::{Id, Shape, TextStyle};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::Mode;
use flieder_egui::{Action, Density, Field, Motion, appearance};

#[test]
fn search_and_action_follow_the_label_size_and_preserve_enlarged_text() {
    let mut query = String::new();
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut (Density, f32)| {
            let _palette = appearance::brand(ui.style_mut(), Mode::Dark, state.0, Motion::Reduced);
            ui.style_mut()
                .text_styles
                .insert(TextStyle::Button, egui::FontId::proportional(state.1));
            ui.add(Field::search(ui, Id::unique("query"), "Search", &mut query));
            ui.add(Action::new(Id::unique("save"), "Save"));
        },
        (Density::Touch, 14.0),
    );
    for (density, original, label, floor) in [
        (Density::Touch, 14.0, 16.0, 48.0),
        (Density::Compact, 14.0, 13.0, 32.0),
        (Density::Comfortable, 28.0, 28.0, 36.0),
        (Density::Comfortable, 14.0, 14.0, 36.0),
    ] {
        *host.state_mut() = (density, original);
        host.run();
        let save = host.get_by_label("Save").rect();
        let search = host
            .get_by_role_and_label(egui::accesskit::Role::TextInput, "Search")
            .rect();
        assert!(
            search.height() >= floor && save.height() >= floor,
            "search and command min at {density:?}"
        );
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == "Save"
               && text.galley.job.sections.iter().any(|section| (section.format.font_id.size - label).abs() < f32::EPSILON)
        )), "button label {label} at {density:?}");
    }
}

#[test]
fn action_and_toolbar_keep_their_own_proportions_when_density_changes() {
    let mut host = Harness::builder().build_ui_state(
        |ui, density: &mut Density| {
            let _palette = appearance::brand(ui.style_mut(), Mode::Dark, *density, Motion::Reduced);
            ui.add(Action::new(Id::unique("save"), "Save"));
            ui.add(Action::toolbar(Id::unique("edit"), "Edit"));
        },
        Density::Compact,
    );
    for (density, large, small, target, gap) in [
        (Density::Compact, 32.0, 28.0, 28.0, 6.0),
        (Density::Comfortable, 36.0, 32.0, 36.0, 8.0),
        (Density::Touch, 48.0, 48.0, 48.0, 12.0),
        (Density::Compact, 32.0, 28.0, 28.0, 6.0),
    ] {
        *host.state_mut() = density;
        host.run();
        let save = host.get_by_label("Save").rect();
        let edit = host.get_by_label("Edit").rect();
        assert_eq!(
            [save.height(), edit.height()],
            [large, target],
            "layout at {density:?}"
        );
        assert!(
            edit.top() - save.bottom() >= gap,
            "separate targets at {density:?}"
        );
        for (rect, height) in [(save, large), (edit, small)] {
            assert!(
                host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                    Shape::Rect(frame) if frame.rect.contains(rect.center())
                    && (frame.rect.height() - height).abs() < f32::EPSILON
                )),
                "painted height {height} inside {rect:?}"
            );
        }
    }
}
