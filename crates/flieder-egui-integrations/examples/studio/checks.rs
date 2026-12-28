//! Public controls used together in the native reference host.

use egui::accesskit::{Invalid, Role, Toggled};
use egui::{Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::{Density, Motion, appearance};

use crate::controls::Controls;
use crate::workspace::{View, Workspace};

#[test]
fn docked_and_tiled_data_are_available_without_dragging() {
    for view in [View::Dock, View::Tiles] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(320.0, 620.0))
            .build_ui_state(
                |ui, work: &mut Workspace| {
                    let _palette = appearance::brand(
                        ui.style_mut(),
                        Mode::DarkContrast,
                        Density::Touch,
                        Motion::Reduced,
                    );
                    let result = work.show(ui, view);
                    assert!(
                        result.is_ok(),
                        "{view:?} failed to show the report: {result:?}"
                    );
                },
                Workspace::new(),
            );
        for _ in 0..2 {
            host.key_press(Key::Tab);
            host.run();
        }
        let button = host.get_by_role_and_label(Role::Button, "Show values");
        assert!(button.is_focused(), "{view:?} keyboard action");
        host.key_press(Key::Enter);
        host.run();
        assert!(
            host.query_by_label("Completed reviews").is_some(),
            "{view:?} values"
        );
        host.get_by_role_and_label(Role::Button, "Show trend")
            .click();
        host.run();
        assert!(host.query_by_role(Role::Image).is_some(), "{view:?} trend");
    }
}

#[test]
fn keyboard_and_pointer_switch_views_in_a_narrow_window() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(320.0, 480.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            |ui, view: &mut View| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::DarkContrast,
                    Density::Touch,
                    Motion::Reduced,
                );
                view.choose(ui);
            },
            View::Overview,
        );
    for _ in 0..2 {
        host.key_press(Key::Tab);
        host.run();
    }
    assert!(host.get_by_label("All weeks").is_focused(), "tab order");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(*host.state(), View::Archive, "keyboard navigation");
    let controls = host.get_by_role_and_label(Role::Button, "Controls");
    assert!(controls.rect().right() <= 320.0, "wrapped view chooser");
    controls.click();
    host.run();
    assert_eq!(*host.state(), View::Controls, "pointer navigation");
    let selected = host.get_by_label("Controls");
    assert_eq!(
        selected.accesskit_node().toggled(),
        Some(Toggled::True),
        "selection"
    );
}

#[test]
fn german_controls_keep_the_draft_across_reflow() -> Result<(), flieder_egui::i18n::Error> {
    let palette = Palette::brand(Mode::LightContrast);
    let mut host = Harness::builder()
        .with_size(egui::vec2(320.0, 680.0))
        .with_context_setup(appearance::install)
        .build_ui_state(
            |ui: &mut Ui, form: &mut Controls| {
                appearance::apply(ui.style_mut(), &palette);
                appearance::layout(ui.style_mut(), Density::Touch, Motion::Reduced);
                form.show(ui, &palette);
            },
            Controls::try_new()?,
        );
    host.get_by_label("Deutsch").click();
    host.run();
    let disabled = host.get_by_label("Übernehmen");
    assert!(disabled.accesskit_node().is_disabled(), "no blank byline");
    let field = host.get_by_role_and_label(Role::TextInput, "Dein Name");
    field.click();
    host.run();
    host.get_by_role_and_label(Role::TextInput, "Dein Name")
        .type_text(" ");
    host.run();
    let input = host.get_by_role_and_label(Role::TextInput, "Dein Name");
    assert_eq!(
        input.accesskit_node().data().invalid(),
        Some(Invalid::True),
        "whitespace"
    );
    input.type_text("Ada");
    host.run();
    host.set_size(egui::vec2(1240.0, 600.0));
    host.run();
    host.get_by_label("Übernehmen").click();
    host.run();
    let message = host.get_by_role_and_label(Role::Status, "Name übernommen.");
    assert!(
        message.rect().left() > host.get_by_label("Übernehmen").rect().right(),
        "status in second pane"
    );
    assert!(host.query_by_label("Ada").is_some(), "trimmed preview");
    Ok(())
}
