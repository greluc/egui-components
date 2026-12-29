//! Counter precision and named task states.
use egui::{
    Id,
    accesskit::{Live, Role},
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use flieder_egui::progress::{self, Count, Task};

#[test]
fn integer_counts_never_finish_early() -> Result<(), &'static str> {
    assert!(Count::new(1, 0).is_none(), "unknown total");
    for done in 0..=100 {
        let count = Count::new(done, 100).ok_or("positive")?;
        assert_eq!(u64::from(count.percent()), done, "exact step");
    }
    for (done, total, expected) in [
        (575, 1000, 57),
        (9999, 10000, 99),
        (u64::MAX - 1, u64::MAX, 99),
        (u64::MAX, 1, 100),
    ] {
        let count = Count::new(done, total).ok_or("positive")?;
        assert_eq!(count.percent(), expected, "integer display");
        assert_eq!(count.fraction() < 1.0, done < total, "fill");
    }
    Ok(())
}
#[test]
fn task_transitions_keep_the_name() -> Result<(), &'static str> {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut Task| {
            progress::task(ui, Id::unique("job"), "Import", *state);
        },
        Task::Waiting("Waiting"),
    );
    for step in [
        Task::Waiting("Waiting"),
        Task::Cancelling("Stopping"),
        Task::Failed("Failed"),
    ] {
        *host.state_mut() = step;
        host.run();
        let node = host.get_by_role_and_label(Role::Status, "Import");
        assert_eq!(
            node.accesskit_node().data().live(),
            Some(Live::Polite),
            "one polite status"
        );
        assert_eq!(
            node.accesskit_node().data().numeric_value(),
            None,
            "no invented value"
        );
    }
    let count = Count::new(575, 1000).ok_or("positive")?;
    *host.state_mut() = Task::Running(count, "57 %");
    host.run();
    let bar = host.get_by_role_and_label(Role::ProgressIndicator, "Import");
    assert_eq!(
        bar.accesskit_node().data().numeric_value(),
        Some(57.0),
        "same whole value"
    );
    assert!(
        (count.fraction() - 0.575).abs() < f32::EPSILON,
        "full precision"
    );
    Ok(())
}
