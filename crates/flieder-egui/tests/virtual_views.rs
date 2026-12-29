//! Variable reports, paired lines and explicit layout invalidation.
use egui::{Id, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::reading::{LayoutKey, Line, Lines, Mark, Report};

#[test]
fn report_seeks_without_visiting_the_prefix() {
    let mut host = Harness::builder()
        .with_size(vec2(640.0, 400.0))
        .build_ui_state(
            |ui, state: &mut (Option<usize>, usize)| {
                state.1 = 0;
                let report = Report::new(Id::unique("log"), 10_000, |index| {
                    let i = u16::try_from(index).unwrap_or(u16::MAX);
                    if i.is_multiple_of(2) {
                        f32::from(i) * 60.0
                    } else {
                        f32::from(i).mul_add(60.0, -10.0)
                    }
                });
                report.show(ui, state.0.take(), |ui, index| {
                    state.1 += 1;
                    ui.label(format!("Row {index}"));
                    ui.label("Details");
                });
            },
            (Some(9999), 0),
        );
    host.run();
    assert!(host.state().1 < 20, "only intersecting items");
    assert!(host.query_by_label("Row 9999").is_some(), "final message");
    host.state_mut().0 = Some(0);
    host.run();
    assert!(host.query_by_label("Row 0").is_some(), "first message");
}
#[test]
fn paired_lines_keep_virtual_gaps_and_markers() {
    let mut host = Harness::builder()
        .with_size(vec2(640.0, 400.0))
        .build_ui_state(
            |ui, calls: &mut usize| {
                let jump = (*calls == 0).then_some(999_999);
                *calls = 0;
                Lines::new(Id::unique("sources"), 1_000_000).paired().show(
                    ui,
                    jump,
                    |index, side| {
                        *calls += 1;
                        (side == 0).then(|| {
                            Line::new(index.to_string(), "Value").marked(Mark::Added, "Added")
                        })
                    },
                );
            },
            0,
        );
    host.run();
    assert!(*host.state() < 120, "visible pairs");
    assert!(host.query_by_label("999999").is_some(), "jump");
}
#[test]
fn measurements_change_with_the_layout() {
    let _host = Harness::builder().build_ui(|ui| {
        let key = LayoutKey::new(ui, 120.0, "en-GB", 1);
        assert_ne!(key, LayoutKey::new(ui, 130.0, "en-GB", 1), "width");
        assert_ne!(key, LayoutKey::new(ui, 120.0, "de-DE", 1), "language");
        assert_ne!(key, LayoutKey::new(ui, 120.0, "en-GB", 2), "profile");
    });
}
