//! Sequential live updates and non-interactive text compete for no keyboard stops.

use egui::accesskit::{Live, Role};
use egui::{Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::status::Queue;
use flieder_egui::{Action, Motion, appearance, status};

#[test]
fn simultaneous_messages_are_exposed_on_successive_frames_once() {
    let mut host = Harness::builder().build_ui_state(
        |ui, queue: &mut Queue| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            ui.add(Action::new(Id::unique("next"), "Next"));
            status::line(ui, Id::unique("line"), "Connected");
            queue.show(ui, Id::unique("updates"));
        },
        Queue::default(),
    );
    host.key_press(Key::Tab);
    host.run();
    let line = host.get_by_label("Connected");
    assert!(line.rect().height() < 30.0, "passive line");
    assert_eq!(line.accesskit_node().live(), Live::Off, "static line");
    let queue = host.state_mut();
    queue.push("Saved");
    queue.push("Uploaded");
    for message in ["Saved", "Uploaded"] {
        host.step();
        let node = host.get_by_role_and_label(Role::Status, message);
        assert_eq!(
            node.accesskit_node().live(),
            Live::Polite,
            "one polite update"
        );
        assert_eq!(
            host.query_all_by_role(Role::Status).count(),
            1,
            "one update per frame"
        );
        assert!(host.get_by_label("Next").is_focused(), "no focus theft");
    }
    let previous = host.get_by_label("Uploaded").accesskit_node().id();
    host.run();
    assert_eq!(
        host.get_by_label("Uploaded").accesskit_node().id(),
        previous,
        "idle"
    );
    host.state_mut().push("Uploaded");
    host.step();
    assert_ne!(
        host.get_by_label("Uploaded").accesskit_node().id(),
        previous,
        "distinct event with the same wording"
    );
}
