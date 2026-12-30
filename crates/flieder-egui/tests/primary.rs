//! Command paint is independent of the host's default action.

use egui::accesskit::Role;
use egui::{Id, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette};
use flieder_egui::segmented::PreviewState;
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance, inputs, workspace};

#[test]
fn standard_actions_can_be_the_default_without_recolouring_or_dispatch() {
    let host = Harness::new_ui(|ui| {
        let response = ui.add(Action::new(Id::unique("save"), "Save").default_button());
        assert!(!response.clicked(), "no implicit dispatch");
        ui.add(Action::primary(
            Id::unique("more"),
            "More",
            &Palette::default(),
        ));
    });
    host.get_by_role_and_label(Role::DefaultButton, "Save");
    host.get_by_role_and_label(Role::Button, "More");
}

#[test]
fn painted_primary_surfaces_have_separate_focus_and_availability() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let layers = palette.workspace();
        for (sample, fill, edge) in [
            (PreviewState::Rest, palette.accent_fill, layers.primary_edge),
            (
                PreviewState::Hovered,
                layers.primary_hover,
                layers.primary_hover_edge,
            ),
            (
                PreviewState::Pressed,
                layers.primary_pressed,
                layers.primary_hover_edge,
            ),
            (
                PreviewState::Focused,
                palette.accent_fill,
                layers.primary_edge,
            ),
            (PreviewState::Disabled, palette.control, palette.border),
        ] {
            let host = Harness::new_ui(|ui| {
                ViewTheme::new(palette, Density::Touch, Motion::Reduced).apply(ui.style_mut());
                assert_eq!(
                    workspace::colours(ui),
                    layers.map(appearance::colour),
                    "unscoped {mode:?}"
                );
                inputs::preview(ui, sample, |ui| {
                    ui.add(Action::primary(Id::unique("export"), "Export", &palette));
                });
            });
            assert!(
                host.output()
                    .shapes
                    .iter()
                    .any(|entry| matches!(&entry.shape,
                Shape::Rect(frame) if frame.fill == appearance::colour(fill)
                    && frame.stroke.color == appearance::colour(edge))),
                "surface and edge {sample:?} {mode:?}"
            );
        }
    }
}
