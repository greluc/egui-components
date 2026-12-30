//! Geometry of an unscrolled work surface in a host window.

use egui::accesskit::Role;
use egui::{FontId, Id, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::protected_surface::Button;
use flieder_egui::{Density, Motion, appearance, protected_surface, workspace};

#[test]
fn dock_uses_every_remaining_point_without_a_second_scroll_area() {
    for size in [[400.0, 300.0], [3440.0, 1440.0]] {
        let mut host = Harness::builder().with_size(size).build_ui_state(
            |ui, area| {
                ui.label("Commands");
                *area = ui.available_rect_before_wrap();
                let result = workspace::dock_area(ui, Id::unique("dock"), "Tools", |ui| {
                    assert_eq!(ui.available_rect_before_wrap(), *area, "host allocation");
                    assert_eq!(ui.clip_rect(), *area, "no painting outside the dock");
                    ui.label("Inspector");
                    ui.add_space(area.height() * 2.0);
                    42
                });
                assert_eq!(result, 42, "host result");
                assert_eq!(ui.min_rect().bottom(), area.bottom(), "no parent overflow");
            },
            Rect::NOTHING,
        );
        host.run();
        let group = host.get_by_role_and_label(Role::Group, "Tools");
        assert_eq!(group.rect(), *host.state(), "entire visible dock");
        assert!(
            group.accesskit_node().data().clips_children(),
            "clipped children"
        );
        assert!(
            group.query_by_label("Inspector").is_some(),
            "pane is grouped"
        );
        assert!(
            host.query_by_role(Role::ScrollView).is_none(),
            "no outer scroll"
        );
    }
}

#[test]
fn docked_strip_guards_the_minimum_at_actual_double_zoom() {
    let mut host = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
        |ui, error| {
            let mode = Mode::LightContrast;
            let _palette =
                appearance::brand(ui.style_mut(), mode, Density::Compact, Motion::Reduced);
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            let strip = Id::unique("dock-guard");
            let result = protected_surface::show_docked(
                ui,
                strip,
                48.0,
                layout,
                |commands| {
                    commands.button(
                        strip.with(1),
                        egui::vec2(80.0, 48.0),
                        "Power",
                        None,
                        |_, _| {},
                    )?;
                    commands.button(
                        strip.with(2),
                        egui::vec2(80.0, 47.0),
                        "Stop",
                        None,
                        |_, _| {},
                    )
                },
                |ui| {
                    workspace::dock_area(ui, strip.with("layout"), "Dock", |ui| {
                        ui.label("Content");
                    });
                },
            );
            *error = result.err();
        },
        None,
    );
    host.ctx.set_zoom_factor(2.0);
    host.run();
    assert_eq!(*host.state(), Some(protected_surface::Error::InvalidSize));
    assert!(
        host.query_by_label("Stop").is_none(),
        "undersized target rejected"
    );
    assert_eq!(
        host.get_by_label("Power").rect().height().to_bits(),
        48.0_f32.to_bits()
    );
    let dock = host.get_by_role_and_label(Role::Group, "Dock");
    assert!(
        dock.rect().top() > host.get_by_label("Power").rect().bottom(),
        "separate areas"
    );
    assert_eq!(host.ctx.zoom_factor().to_bits(), 2.0_f32.to_bits());
}

#[test]
fn docked_commands_stay_separate_at_large_type_and_high_pixel_density() {
    for mode in Mode::ALL {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for size in [[400.0, 300.0], [3440.0, 1440.0]] {
                let mut host = Harness::builder()
                    .with_size(size)
                    .with_pixels_per_point(2.0)
                    .build_ui_state(
                        |ui, error| {
                            let _palette =
                                appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
                            ui.style_mut().override_font_id = Some(FontId::proportional(27.0));
                            let id = Id::unique("guard");
                            let ink = ui.visuals().text_color();
                            let result = protected_surface::docked_pair(
                                ui,
                                id,
                                [
                                    Button::new(id.with(1), "Power off"),
                                    Button::new(id.with(2), "Emergency stop"),
                                ],
                                |painter, response, text| {
                                    let position = response.rect.center() - text.size() * 0.5;
                                    painter.galley(position, text, ink);
                                },
                                |ui| {
                                    workspace::dock_area(ui, id.with("work"), "Layout", |ui| {
                                        ui.label("Document");
                                    });
                                },
                            );
                            *error = result.err();
                        },
                        None,
                    );
                host.run();
                assert_eq!(*host.state(), None, "visible frame");
                let dock = host.get_by_role_and_label(Role::Group, "Layout").rect();
                assert!(
                    host.query_by_role(Role::ScrollView).is_none(),
                    "dock scrolls twice"
                );
                assert!(dock.width() >= size[0] - 16.0, "width {dock:?}");
                let first = host.get_by_label("Power off").rect();
                let second = host.get_by_label("Emergency stop").rect();
                assert!(!first.intersects(second), "commands overlap");
                for control in [first, second] {
                    assert!(
                        control.width() >= 48.0 && control.height() >= 48.0,
                        "{density:?}"
                    );
                    assert!(control.bottom() < dock.top(), "must stay outside the dock");
                }
            }
        }
    }
}
