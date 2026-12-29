//! Shared geometry and activation checks across profiles.
use egui::{Id, Key, accesskit::Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::{Action, Density, Motion, appearance, design::Mode, feedback::Bounded};

#[test]
fn desktop_targets_follow_the_profile() {
    for mode in [
        Mode::Light,
        Mode::Dark,
        Mode::LightContrast,
        Mode::DarkContrast,
    ] {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for (width, scale) in [(640.0, 1.5), (640.0, 2.0), (1280.0, 1.0)] {
                let mut host = Harness::builder()
                    .with_size(vec2(width, width * 0.625))
                    .with_pixels_per_point(scale)
                    .build_ui_state(
                        move |ui, clicks: &mut usize| {
                            let _palette =
                                appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
                            let label = "View the complete description";
                            let link = Action::link(Id::unique("details"), label);
                            let width = link.width(ui);
                            let shown = ui.add(link);
                            *clicks += usize::from(shown.clicked());
                            let sample = ui.add_enabled(
                                false,
                                Action::link(Id::unique("passive"), label)
                                    .accessible_name("Example"),
                            );
                            assert!(
                                (shown.rect.width() - width).abs() < 1.1,
                                "measured {width}, drawn {:?}",
                                shown.rect
                            );
                            assert_eq!(sample.rect.size(), shown.rect.size(), "sample bounds");
                            Bounded::new(
                                "Überprüfung der Darstellung und der vollständigen Beschriftung",
                                "Complete name",
                            )
                            .show(ui, 120.0);
                        },
                        0,
                    );
                host.run();
                assert!(host.query_by_label("Complete name").is_some(), "full name");
                let link = host.get_by_role_and_label(Role::Link, "View the complete description");
                assert!(
                    link.rect().height() >= density.target() - 0.7,
                    "minimum height"
                );
                host.get_by_label("Example").click();
                host.run();
                assert_eq!(*host.state(), 0, "passive");
                host.get_by_label("View the complete description").click();
                host.run();
                assert_eq!(*host.state(), 1, "pointer");
                host.get_by_label("View the complete description").focus();
                host.run();
                host.key_press(Key::Enter);
                host.run();
                assert_eq!(*host.state(), 2, "keyboard");
                host.get_by_label("View the complete description")
                    .click_accesskit();
                host.run();
                assert_eq!(*host.state(), 3, "independent activation");
            }
        }
    }
}
