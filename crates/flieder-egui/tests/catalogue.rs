//! Desktop workspace composition, responsive details and keyboard selection.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::workspace::{self, Details, Pane};
use flieder_egui::{Action, Density, Motion, ViewTheme};

#[derive(Default)]
struct Model {
    selected: bool,
    route: Details,
}

fn catalogue(ui: &mut Ui, model: &mut Model, mode: Mode) {
    ViewTheme::new(Palette::brand(mode), Density::Comfortable, Motion::Reduced)
        .apply(ui.style_mut());
    workspace::body(ui, |ui| {
        workspace::headline(ui, "Collection", "Vehicles", 140.0, |ui| {
            ui.add(Action::new(Id::unique("add"), "Add"));
        });
        let mut open = false;
        model.route.show(
            ui,
            Id::unique("catalogue"),
            "Details",
            "Back",
            |ui, pane| match pane {
                Pane::List => {
                    let card = workspace::card(
                        ui,
                        Id::unique("vehicle"),
                        "Loco",
                        model.selected,
                        egui::vec2(180.0, 130.0),
                        |_, _| {},
                    );
                    open = card.clicked();
                }
                Pane::Inspector => {
                    workspace::inspector(ui, Id::unique("inspector"), |ui| {
                        workspace::kicker(ui, "Selection");
                        workspace::title(ui, "BR 212", "Diesel");
                        workspace::section(ui, "Technical details", &[("Protocol", "DCC")]);
                    });
                }
            },
        );
        if open {
            model.selected = true;
            model.route.select(Pane::Inspector);
        }
    });
}

#[test]
fn keyboard_selection_survives_the_single_pane_route() {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size([420.0, 640.0])
            .build_ui_state(|ui, model| catalogue(ui, model, mode), Model::default());
        let target = host.get_by_role_and_label(Role::Button, "Loco");
        assert_eq!(
            target.accesskit_node().is_selected(),
            Some(false),
            "initial card"
        );
        target.focus();
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert!(host.get_by_label("Back").is_focused(), "back target");
        assert!(
            host.get_by_label("Diesel").rect().left() > 24.0,
            "inset text"
        );
        host.key_press(Key::Space);
        host.run();
        assert_eq!(
            host.get_by_label("Loco").accesskit_node().is_selected(),
            Some(true),
            "selected"
        );
    }
}

#[test]
fn wide_workspaces_centre_and_keep_the_inspector_next_to_the_task() {
    let host = Harness::builder()
        .with_size([2560.0, 1000.0])
        .build_ui_state(
            |ui, model| catalogue(ui, model, Mode::Dark),
            Model::default(),
        );
    let card = host.get_by_label("Loco").rect();
    let inspector = host.get_by_label("Selection").rect();
    assert!(
        (card.left() - 380.0).abs() < 1.0,
        "bounded content {card:?}"
    );
    assert!(
        (inspector.left() - 1749.0).abs() < 2.0,
        "aligned inspector {inspector:?}"
    );
    assert!(
        host.get_by_label("Add").rect().bottom() < card.top(),
        "separate heading"
    );
}
