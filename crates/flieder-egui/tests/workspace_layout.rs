//! The narrow details route keeps the same controls and restores the list on return.

use egui::accesskit::Role;
use egui::{Id, Key, TextEdit, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette};
use flieder_egui::workspace::{self, Details, Pane};
use flieder_egui::{Action, Density, Motion, ViewTheme};

#[derive(Default)]
struct Model {
    details: Details,
    draft: String,
}

fn workspace(ui: &mut Ui, model: &mut Model) {
    let palette = Palette::brand(Mode::Dark);
    ViewTheme::new(palette, Density::Touch, Motion::Reduced).apply(ui.style_mut());
    workspace::header(ui, "Project", "Scale", "Simulation", 126.0, |ui| {
        ui.add(Action::new(Id::unique("guard"), "Stop"));
    });
    model
        .details
        .show(ui, Id::unique("records"), "Details", "Back", |ui, pane| {
            workspace::panel(
                ui,
                Id::unique(pane),
                |ui| {
                    ui.label(if pane == Pane::List {
                        "Objects"
                    } else {
                        "Inspector"
                    });
                },
                |ui| {
                    if pane == Pane::List {
                        ui.add(TextEdit::singleline(&mut model.draft).hint_text("Search"));
                    } else {
                        workspace::title(ui, "BR 212", "Multiple selection");
                        workspace::section(ui, "Address", &[("Protocol", "DCC")]);
                    }
                },
            );
        });
}

#[test]
fn keyboard_return_and_resize_retain_details_and_search() {
    let mut host = Harness::builder()
        .with_size([800.0, 600.0])
        .build_ui_state(workspace, Model::default());
    assert!(
        host.get_by_label("Stop").rect().left() > 610.0,
        "reserved at the end of the row"
    );
    host.get_by_role(Role::TextInput).focus();
    host.run();
    host.get_by_role(Role::TextInput).type_text("212");
    host.run();
    host.get_by_label("Details").focus();
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert!(host.get_by_label("Back").is_focused(), "back target");
    host.get_by_label("DCC");
    host.set_size(egui::vec2(1280.0, 900.0)).run();
    host.get_by_label("DCC");
    host.get_by_role(Role::TextInput);
    host.set_size(egui::vec2(800.0, 600.0)).run();
    host.get_by_label("Back").click_accesskit();
    host.run();
    assert!(
        host.get_by_label("Details").is_focused(),
        "stable return target"
    );
    assert_eq!(host.state().draft, "212", "host draft");
}

#[test]
fn the_selected_panel_tab_meets_its_content() {
    use flieder_egui::navigation::{Bar, Item};

    let host = Harness::builder().with_size([800.0, 600.0]).build_ui(|ui| {
        ViewTheme::new(Palette::default(), Density::Touch, Motion::Reduced).apply(ui.style_mut());
        let id = Id::unique("tools");
        workspace::panel(
            ui,
            id,
            |ui| {
                let tabs = [Item::tab(1, "Panel"), Item::tab(2, "History")];
                let bar = Bar::new(id.with("tabs"), "Inspect", &tabs);
                let _output = bar.panel_tabs_with(ui, 1, 48.0, |ui| ui.button("…"));
            },
            |ui| {
                ui.add(Action::new(id.with("first"), "First"));
            },
        );
    });
    let tab = host.get_by_role_and_label(Role::Tab, "Panel").rect();
    let first = host.get_by_label("First").rect();
    assert!(
        (first.top() - tab.bottom()).abs() < 0.6,
        "{tab:?} and {first:?}"
    );
}

#[test]
fn plan_exposes_a_named_image_and_a_visible_alternative() {
    for mode in Mode::ALL {
        let host = Harness::builder()
            .with_size([400.0, 300.0])
            .with_pixels_per_point(2.0)
            .build_ui(|ui| {
                ViewTheme::new(Palette::brand(mode), Density::Touch, Motion::Reduced)
                    .apply(ui.style_mut());
                workspace::diagram(ui, Id::unique("diagram"), 120.0, "Plan", |_, _| {});
                workspace::diagram_caption(ui, "2 tracks");
            });
        let plot = host.get_by_role_and_label(Role::Image, "Plan").rect();
        let caption = host.get_by_label("2 tracks").rect();
        assert!(
            (caption.left() - plot.left() - 12.0).abs() < 0.5
                && caption.right() <= plot.right() - 12.0
                && caption.top() >= plot.bottom(),
            "text alternative {caption:?} inset below {plot:?} in {mode:?}"
        );
    }
}
