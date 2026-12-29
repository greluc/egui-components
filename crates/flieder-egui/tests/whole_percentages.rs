//! Whole percentages in named progress indicators.
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::progress;

#[test]
fn whole_percentages_match_their_accessible_value() {
    let mut harness = Harness::builder().build_ui_state(
        |ui, value: &mut u8| {
            let fraction = f32::from(*value) / 100.0;
            progress::show_task(ui, fraction, "Printing", &format!("{value} %"));
        },
        0,
    );
    let mut differences = Vec::new();
    for percent in 0..=100 {
        *harness.state_mut() = percent;
        harness.run();
        let bar = harness.get_by_role_and_label(Role::ProgressIndicator, "Printing");
        let node = bar.accesskit_node().data();
        assert_eq!(node.value(), Some(format!("{percent} %").as_str()));
        if node.numeric_value() != Some(f64::from(percent)) {
            differences.push((percent, node.numeric_value()));
        }
    }
    assert!(
        differences.is_empty(),
        "{} mismatches {differences:?}",
        differences.len()
    );
}

#[test]
fn fractional_progress_survives_relabelling() {
    for named in [true, false] {
        let mut host = Harness::builder().build_ui_state(
            |ui, state: &mut (f32, &str)| {
                if named {
                    progress::show_task(ui, state.0, "Task", state.1);
                } else {
                    progress::show(ui, state.0, state.1);
                }
            },
            (0.57, "57 %"),
        );
        let id = host
            .get_by_role(Role::ProgressIndicator)
            .accesskit_node()
            .id();
        for (value, label) in [
            (0.57, "57%"),
            (0.57, "Drucken"),
            (0.5749, "Printing"),
            (0.575, "Half"),
            (0.5751, "More"),
            (-2.0, "Minimum"),
            (2.0, "Maximum"),
        ] {
            *host.state_mut() = (value, label);
            host.run();
            let bar = host.get_by_role(Role::ProgressIndicator);
            let node = bar.accesskit_node().data();
            assert_eq!(bar.accesskit_node().id(), id, "stable");
            let expected = if value.eq(&0.57) {
                57.0
            } else {
                f64::from(value.clamp(0.0, 1.0)) * 100.0
            };
            assert_eq!(node.numeric_value(), Some(expected), "fractional value");
            assert_eq!(
                (node.min_numeric_value(), node.max_numeric_value()),
                (Some(0.0), Some(100.0)),
                "range"
            );
            if named {
                assert_eq!(node.value(), Some(label), "unmodified text");
            }
        }
    }
}
