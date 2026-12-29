//! Independent targets and desktop commands.
use egui::{
    Id, Key,
    accesskit::{Role, Toggled},
};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::{
    Action,
    navigation::Pagination,
    selection::{Row, RowEvent},
};
#[test]
fn four_targets_do_not_bubble() {
    let mut host = Harness::builder().build_ui_state(
        |ui, events: &mut Vec<RowEvent>| {
            let row = Row::new(Id::unique("object"), "Select")
                .branch("Expand", false)
                .mark("Include", Toggled::Mixed)
                .action("Remove");
            if let Some(e) = row.show(ui, false) {
                events.push(e);
            }
        },
        Vec::new(),
    );
    for (label, event) in [
        ("Remove", RowEvent::Action),
        ("Select", RowEvent::Select),
        ("Expand", RowEvent::Expand(true)),
        ("Include", RowEvent::Mark(true)),
    ] {
        host.get_by_label(label).click_accesskit();
        host.run();
        assert_eq!(host.state(), &[event], "separate activation");
        host.state_mut().clear();
        host.get_by_label(label).focus();
        host.run();
        host.key_press(Key::Space);
        host.run();
        assert_eq!(host.state(), &[event], "separate keyboard");
        host.state_mut().clear();
    }
    host.get_by_label("Remove").click();
    host.run();
    assert_eq!(host.state(), &[RowEvent::Action], "independent click");
}
#[test]
fn stable_measurement_and_pagination() -> Result<(), &'static str> {
    let mut host = Harness::builder().build_ui_state(
        |ui, next: &mut Option<u64>| {
            let cmd = Action::quiet_destructive(Id::unique("erase"), "Remove");
            let width = cmd.width(ui);
            let shown = ui.add_enabled(false, cmd);
            assert!(
                (shown.rect.width() - width).abs() < 1.1,
                "measured {width}, drawn {:?}",
                shown.rect
            );
            let pages = Pagination::new(Id::unique("pages"), ["First", "Previous", "Next", "Last"]);
            if let Some(n) = pages.show(ui, 2, u64::MAX, "Third") {
                *next = Some(n);
            }
            assert!(
                Pagination::new(Id::unique("empty"), ["First", "Previous", "Next", "Last"])
                    .show(ui, 5, 0, "Empty")
                    .is_none(),
                "empty"
            );
        },
        None,
    );
    host.get_all_by_role_and_label(Role::Button, "Last")
        .next()
        .ok_or("last")?
        .click();
    host.run();
    assert_eq!(*host.state(), Some(u64::MAX - 1), "last page");
    Ok(())
}
