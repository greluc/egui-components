//! Fixed dock groups retain the active pane, focus and host styles through reflow.

#![cfg(feature = "dock")]

use egui::accesskit::Role;
use egui::{FontId, Id, Key, Shape, Ui};
use egui_dock::{DockState, NodeIndex};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance};
use flieder_egui_integrations::dock;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Pane {
    Index,
    Preview,
}

impl Pane {
    const fn title(self) -> &'static str {
        match self {
            Self::Index => "Verzeichnis der bearbeiteten Dokumente",
            Self::Preview => "Preview and configure the selected document",
        }
    }

    fn theme(self) -> ViewTheme {
        let palette = match self {
            Self::Index => Palette::new(Mode::Light, Rgb::TEAL),
            Self::Preview => Palette::new(Mode::Dark, Rgb::SKY),
        };
        ViewTheme::new(palette, Density::Touch, Motion::Reduced)
    }

    fn draw(ui: &mut Ui, pane: Self) {
        let theme = pane.theme();
        theme.scope(ui, Id::unique(("theme", pane)), |ui| {
            let name = match pane {
                Self::Index => "Search",
                Self::Preview => "Edit",
            };
            ui.add(Action::primary(
                Id::unique(("action", pane)),
                name,
                &theme.palette,
            ))
            .on_hover_text(name);
        });
    }
}

fn draw(ui: &mut Ui, state: &mut DockState<Pane>) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::DarkContrast,
        Density::Touch,
        Motion::Reduced,
    );
    ui.style_mut().override_font_id = Some(FontId::proportional(28.0));
    let result = dock::show_fixed(
        ui,
        Id::unique("dock"),
        "Panels",
        state,
        320.0,
        Pane::title,
        Pane::draw,
    );
    assert!(result.is_ok(), "valid dock state {result:?}");
}

#[test]
fn docking_survives_a_compact_task_switch_and_preserves_a_focused_editor() {
    let mut dock = DockState::new(vec![Pane::Index]);
    dock.main_surface_mut()
        .split_right(NodeIndex::root(), 0.4, vec![Pane::Preview]);
    let first = dock.find_tab(&Pane::Index);
    let second = dock.find_tab(&Pane::Preview);
    let mut host = Harness::builder()
        .with_size(egui::vec2(1800.0, 760.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(draw, dock);
    assert!(
        host.query_by_role_and_label(Role::Splitter, "Panels")
            .is_some(),
        "split handle has the localised group name"
    );
    for pane in [Pane::Index, Pane::Preview] {
        let fill = appearance::colour(pane.theme().palette.accent_fill);
        assert!(
            host.output()
                .shapes
                .iter()
                .any(|clip| matches!(&clip.shape, Shape::Rect(frame) if frame.fill == fill)),
            "independent panel theme {fill:?}"
        );
    }
    host.get_by_role_and_label(Role::Button, "Edit").focus();
    host.run();
    let editor = host.get_by_label("Edit").accesskit_node().id();
    host.set_size(egui::vec2(400.0, 300.0));
    host.run();
    let edit = host.get_by_role_and_label(Role::Button, "Edit");
    assert!(edit.is_focused(), "the active editor survives reflow");
    assert_eq!(edit.accesskit_node().id(), editor, "editor identity");
    assert!(
        host.query_by_label("Search").is_none(),
        "one task at 400 points"
    );
    let switch = host.get_by_role_and_label(Role::Button, "Panels");
    assert!(
        switch.rect().height() >= 48.0 && switch.rect().right() <= 400.0,
        "visible overflow"
    );
    switch.click();
    host.run();
    host.key_press(Key::Home);
    host.run();
    let first_choice = host.get_by_role_and_label(Role::MenuItemRadio, Pane::Index.title());
    assert!(first_choice.is_focused(), "keyboard reaches the first tab");
    host.key_press(Key::Enter);
    host.run();
    assert!(
        host.query_by_label("Edit").is_none() && host.query_by_label("Search").is_some(),
        "only selected task remains"
    );
    host.set_size(egui::vec2(1800.0, 760.0));
    host.run();
    assert!(
        host.query_by_label("Edit").is_some() && host.query_by_label("Search").is_some(),
        "the split returns"
    );
    assert_eq!(
        host.state().find_tab(&Pane::Index),
        first,
        "first dock path"
    );
    assert_eq!(
        host.state().find_tab(&Pane::Preview),
        second,
        "second dock path"
    );
    let group = host.get_by_role_and_label(Role::TabList, "Panels");
    assert!(
        group
            .get_by_role_and_label(Role::Tab, Pane::Index.title())
            .is_focused(),
        "focus returns to the selected tab"
    );
}

#[test]
fn the_splitter_has_a_full_target_separate_from_tab_and_content_controls() {
    for scale in [1.0, 1.5, 2.0] {
        for side_by_side in [true, false] {
            let mut dock = DockState::new(vec![Pane::Index]);
            if side_by_side {
                dock.main_surface_mut()
                    .split_right(NodeIndex::root(), 0.5, vec![Pane::Preview]);
            } else {
                dock.main_surface_mut()
                    .split_below(NodeIndex::root(), 0.5, vec![Pane::Preview]);
            }
            let mut host = Harness::builder()
                .with_size(egui::vec2(1024.0, 720.0))
                .with_pixels_per_point(scale)
                .build_ui_state(
                    |ui, state| {
                        let _palette = appearance::brand(
                            ui.style_mut(),
                            Mode::DarkContrast,
                            Density::Touch,
                            Motion::Reduced,
                        );
                        let result = dock::show_fixed(
                            ui,
                            Id::unique("dock"),
                            "Panels",
                            state,
                            240.0,
                            |pane| match pane {
                                Pane::Index => "List",
                                Pane::Preview => "Preview",
                            },
                            |ui, pane| {
                                let name = match pane {
                                    Pane::Index => "Search",
                                    Pane::Preview => "Edit",
                                };
                                ui.add_sized(ui.available_size(), egui::Button::new(name))
                                    .on_hover_text(name);
                            },
                        );
                        assert!(result.is_ok(), "dock {result:?}");
                    },
                    dock,
                );
            let handle = host.get_by_role_and_label(Role::Splitter, "Panels");
            let bounds = handle.rect();
            assert!(
                bounds.width() >= 48.0 && bounds.height() >= 48.0,
                "target {bounds:?} at {scale}"
            );
            for role in [Role::Tab, Role::Button] {
                for control in host.query_all_by_role(role) {
                    let other = control.rect();
                    let gap = (other.left() - bounds.right())
                        .max(bounds.left() - other.right())
                        .max((other.top() - bounds.bottom()).max(bounds.top() - other.bottom()));
                    assert!(
                        gap >= 12.0,
                        "gap {gap} between {bounds:?} and {role:?} {other:?} at {scale}"
                    );
                }
            }
            let line = host.output().shapes.iter().any(|clip| matches!(&clip.shape, Shape::Rect(frame)
                if frame.rect.center().distance(bounds.center()) <= 1.0 && frame.rect.width().min(frame.rect.height()) <= 2.0));
            assert!(line, "only the grab area grows");
            handle.focus();
            host.run();
            let arrow = if side_by_side {
                Key::ArrowRight
            } else {
                Key::ArrowDown
            };
            host.key_down_modifiers(egui::Modifiers::SHIFT, arrow);
            host.run();
            host.key_up_modifiers(egui::Modifiers::NONE, arrow);
            host.run();
            let moved = host.get_by_role_and_label(Role::Splitter, "Panels").rect();
            assert!(
                moved.center().distance(bounds.center()) > 0.0,
                "Shift and arrow keys move the splitter at {scale}, side by side {side_by_side}"
            );
        }
    }
}
