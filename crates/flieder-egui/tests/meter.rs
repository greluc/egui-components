//! Immediate bounded measurements on a fixed track.
use egui::accesskit::{Action, Role};
use egui::{Id, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::progress;

#[test]
fn a_sample_can_fall_to_zero_or_be_missing() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(460.0, 360.0))
        .with_step_dt(0.05)
        .build_ui_state(
            |ui, state: &mut (Option<f32>, &str)| {
                ui.style_mut().animation_time = 0.0;
                progress::meter(ui, Id::unique("level"), "Level", state.0, state.1);
            },
            (Some(0.0), "0"),
        );
    let first = host.get_by_role(Role::Meter);
    let id = first.accesskit_node().id();
    let track = first.rect();
    for (sample, expected, text) in [
        (Some(0.0), Some(0.0), "0"),
        (Some(0.25), Some(0.25), "25 %"),
        (Some(1.0), Some(1.0), "Full"),
        (Some(0.0), Some(0.0), "Silent"),
        (Some(-1.0), Some(0.0), "Low"),
        (Some(2.0), Some(1.0), "High"),
        (None, None, "Missing"),
        (Some(f32::NAN), None, "Missing"),
        (Some(f32::INFINITY), None, "Missing"),
    ] {
        *host.state_mut() = (sample, text);
        host.run();
        let meter = host.get_by_role_and_label(Role::Meter, "Level");
        assert_eq!(meter.accesskit_node().id(), id, "stable");
        assert_eq!(meter.rect(), track, "fixed geometry");
        let node = meter.accesskit_node().data();
        assert_eq!(node.numeric_value(), expected, "bounded sample");
        assert_eq!(node.value(), Some(text), "host readout");
        assert_eq!(
            (node.min_numeric_value(), node.max_numeric_value()),
            (Some(0.0), Some(1.0)),
            "range"
        );
        assert!(
            node.live().is_none() && !node.supports_action(Action::Focus),
            "passive"
        );
        let width = host
            .output()
            .shapes
            .iter()
            .filter_map(|s| {
                let Shape::Rect(r) = &s.shape else {
                    return None;
                };
                (r.rect.min == track.min).then_some(r.rect.width())
            })
            .next_back()
            .ok_or("missing bar");
        assert_eq!(
            width.map(|w| f64::from(w / track.width())),
            Ok(expected.unwrap_or_default()),
            "immediate fill"
        );
    }
}
