//! Passive activity keeps its neighbours in place.
use egui::accesskit::{Action, Role};
use egui::{Id, Key, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::{Motion, appearance, status};

#[test]
fn active_only_and_never_a_tab_stop() {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size(egui::vec2(210.0, 360.0))
            .with_pixels_per_point(1.5)
            .build_ui_state(
                |ui, active: &mut bool| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    ui.horizontal(|ui| {
                        for index in 0..2 {
                            let marker = status::activity(ui, Id::unique(index), *active, "Active");
                            assert!(!marker.sense.senses_click(), "passive");
                        }
                        let _next = ui.button("Next");
                    });
                },
                false,
            );
        let next = host.get_by_label("Next").rect();
        host.key_press(Key::Tab);
        for active in [true, false, true, false] {
            *host.state_mut() = active;
            host.run();
            assert!(host.get_by_label("Next").is_focused(), "no tab stop");
            assert_eq!(host.get_by_label("Next").rect(), next, "no shift");
            let nodes = host.query_all_by_role_and_label(Role::Image, "Active");
            assert_eq!(
                nodes.count(),
                if active { 2 } else { 0 },
                "one per active row"
            );
            for image in host.query_all_by_role(Role::Image) {
                let node = image.accesskit_node().data();
                assert!(
                    !node.supports_action(Action::Click) && node.live().is_none(),
                    "passive image"
                );
            }
            assert_eq!(
                host.output()
                    .shapes
                    .iter()
                    .filter(|s| matches!(&s.shape, Shape::Circle(c) if (c.fill.a()>0)==active))
                    .count(),
                2,
                "outline or fill"
            );
        }
    }
}
