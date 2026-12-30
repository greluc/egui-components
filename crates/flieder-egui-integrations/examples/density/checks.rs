//! Native example behaviour under host-supplied fonts and display scales.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use flieder_egui::design::Capabilities;

use crate::queue::Queue;

#[test]
fn narrow_controls_fit_the_visible_width_at_double_scale() {
    let host = Harness::builder()
        .with_size(egui::vec2(320.0, 1200.0))
        .with_pixels_per_point(2.0)
        .with_context_setup(crate::native::install)
        .build_ui_state(
            |ui, queue: &mut Queue| {
                queue.apply(ui.style_mut());
                egui::Frame::new()
                    .inner_margin(16)
                    .show(ui, |ui| queue.show(ui));
            },
            Queue::default(),
        );
    assert!(host.get_by_label("Touch").accesskit_node().is_disabled());
    host.get_by_label("Automatic · Comfortable");
    for (role, label) in [
        (Role::RadioButton, "Touch"),
        (Role::TextInput, "Search"),
        (Role::Button, "Copy CSV"),
        (Role::RadioButton, "Archived (1)"),
        (Role::RadioButton, "3"),
        (Role::RadioButton, "Priority"),
    ] {
        let target = host.get_by_role_and_label(role, label).rect();
        assert!(
            target.right() <= 320.0,
            "{label} must reflow within 320 points, got {target:?}"
        );
    }
}

#[test]
fn the_hybrid_queue_switches_sizes_without_losing_filter_state() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(840.0, 760.0))
        .with_pixels_per_point(1.5)
        .with_context_setup(crate::native::install)
        .build_ui_state(
            |ui, queue: &mut Queue| {
                queue.apply(ui.style_mut());
                queue.show(ui);
            },
            Queue::default(),
        );
    host.state_mut().size.devices = Capabilities::Hybrid;
    host.run();
    host.get_by_label("Ready (2)").click();
    host.run();
    for (choice, width) in [("Compact", 42.0), ("Comfortable", 54.0), ("Touch", 72.0)] {
        host.get_by_role_and_label(Role::RadioButton, choice)
            .click();
        host.run();
        assert_eq!(
            host.get_by_role_and_label(Role::RadioButton, "2")
                .rect()
                .size()
                * 1.5,
            egui::Vec2::splat(width),
            "{choice}"
        );
        assert_eq!(
            host.get_by_label("Ready (2)")
                .accesskit_node()
                .is_selected(),
            Some(true),
            "retained selection"
        );
        let first = host.get_by_label("Open brief").rect();
        let second = host.get_by_label("Open guide").rect();
        assert!(
            !first.intersects(second),
            "independent row actions at {choice}"
        );
    }
    host.get_by_label("Open guide").click();
    host.run();
    host.get_by_label("Close guide");
    let field = host.get_by_role_and_label(Role::TextInput, "Search");
    field.click();
    host.run();
    host.get_by_role_and_label(Role::TextInput, "Search")
        .type_text("brief");
    host.run();
    host.get_by_label("Open brief");
    assert!(
        host.query_by_label("Close guide").is_none(),
        "search limits the results"
    );
}
