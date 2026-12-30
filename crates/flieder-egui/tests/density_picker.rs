//! The saved preference is independent of the current device and translated label.

use egui::accesskit::{Role, Toggled};
use egui::{Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Capabilities, DensityPreference as Choice, Mode};
use flieder_egui::{Density, Motion, appearance, density_picker};

fn picker(saved: Choice, input: Capabilities) -> Harness<'static, (Choice, Capabilities, bool)> {
    Harness::builder()
        .with_pixels_per_point(1.5)
        .with_size(egui::vec2(260.0, 500.0))
        .build_ui_state(
            |ui, state: &mut (Choice, Capabilities, bool)| {
                let density = state.0.resolve(state.1, Density::Comfortable);
                let _palette =
                    appearance::brand(ui.style_mut(), Mode::DarkContrast, density, Motion::Reduced);
                if let Some(choice) = density_picker::show(
                    ui,
                    Id::unique("density"),
                    "Control size",
                    state.0,
                    state.1,
                    Density::Comfortable,
                    |choice| match (choice, state.2) {
                        (Choice::Automatic, true) => "Automatisch",
                        (Choice::Automatic, false) => "Automatic",
                        (Choice::Compact, true) => "Kompakt",
                        (Choice::Compact, false) => "Compact",
                        (Choice::Comfortable, _) => "Comfortable",
                        (Choice::Touch, _) => "Touch",
                        _ => "Other",
                    },
                ) {
                    state.0 = choice;
                }
            },
            (saved, input, false),
        )
}

#[test]
fn automatic_names_the_effective_size_and_explicit_choice_follows_the_person() {
    let mut host = picker(Choice::Automatic, Capabilities::Hybrid);
    host.get_by_role_and_label(Role::RadioGroup, "Control size");
    assert_eq!(
        host.get_by_label("Automatic · Touch")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "hybrid default"
    );
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().0, Choice::Compact, "save compact");
    let id = host.get_by_label("Compact").accesskit_node().id();
    host.state_mut().2 = true;
    host.state_mut().1 = Capabilities::Touch;
    host.run();
    let compact = host.get_by_label("Kompakt");
    assert_eq!(compact.accesskit_node().id(), id, "translated stable key");
    assert!(compact.is_focused(), "focus after reflow");
    assert!(compact.rect().height() >= 48.0, "safe touch floor");
    host.state_mut().1 = Capabilities::Hybrid;
    host.run();
    assert_eq!(
        host.state().0,
        Choice::Compact,
        "restore after device change"
    );
    assert!(
        host.get_by_label("Kompakt").rect().height() < 36.0,
        "restored layout"
    );
    host.state_mut().1 = Capabilities::Precise;
    host.run();
    host.get_by_label("Automatisch · Comfortable").click();
    host.run();
    assert_eq!(host.state().0, Choice::Automatic, "switch back");
}

#[test]
fn touch_requires_confirmation_and_preserves_a_saved_choice() {
    for input in [Capabilities::Unknown, Capabilities::Precise] {
        let mut host = picker(Choice::Touch, input);
        let touch = host.get_by_role_and_label(Role::RadioButton, "Touch");
        assert!(touch.accesskit_node().is_disabled());
        assert_eq!(touch.accesskit_node().toggled(), Some(Toggled::False));
        assert_eq!(
            host.get_by_label("Automatic · Comfortable")
                .accesskit_node()
                .toggled(),
            Some(Toggled::True)
        );
        host.key_press(Key::Tab);
        host.run();
        host.key_press(Key::ArrowLeft);
        host.run();
        assert!(host.get_by_label("Comfortable").is_focused());
        assert_eq!(host.state().0, Choice::Touch, "retain the saved size");
        host.state_mut().1 = Capabilities::Hybrid;
        host.run();
        let touch = host.get_by_label("Touch").accesskit_node();
        assert!(!touch.is_disabled());
        assert_eq!(touch.toggled(), Some(Toggled::True), "restore touch");
    }
}
