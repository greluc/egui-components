//! A task name stays stable as the host updates its localised progress.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::progress;

#[test]
fn task_name_value_text_and_percentage_are_separate() {
    for (name, text) in [
        ("Saving", "Saving · 40%"),
        ("Speichern", "Speichern · 40 %"),
    ] {
        let mut host = Harness::builder().build_ui_state(
            |ui, state: &mut (f32, &str)| {
                progress::show_task(ui, state.0, name, state.1);
            },
            (0.4, text),
        );
        let bar = host.get_by_role_and_label(Role::ProgressIndicator, name);
        let id = bar.accesskit_node().id();
        let node = bar.accesskit_node().data();
        assert_eq!(node.numeric_value(), Some(40.0), "numeric percentage");
        assert_eq!(node.value(), Some(text), "host-supplied progress text");
        assert_eq!(node.min_numeric_value(), Some(0.0), "start of the task");
        assert_eq!(node.max_numeric_value(), Some(100.0), "end of the task");
        for (fraction, value, caption) in [(0.0, 0.0, "0 %"), (2.5, 100.0, "100 %")] {
            *host.state_mut() = (fraction, caption);
            host.run();
            let current = host.get_by_role_and_label(Role::ProgressIndicator, name);
            let node = current.accesskit_node();
            assert_eq!(node.id(), id, "the task keeps its identity");
            assert_eq!(node.numeric_value(), Some(value), "bounded percentage");
            assert_eq!(node.data().value(), Some(caption), "live value text");
        }
    }
}
