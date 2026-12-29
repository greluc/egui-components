//! Bounded labels, typed feedback and retained details.
use egui::{Id, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::feedback::{
    Badge, Bounded, Fact, Phase, Property, ResultState, Strip, Summary, SummaryEvent, Surface, Tone,
};
#[test]
fn short_display_keeps_the_accessible_text() {
    let mut host = Harness::builder()
        .with_size(vec2(260.0, 400.0))
        .build_ui_state(
            |ui, action: &mut bool| {
                let val = Bounded::new("βeta…", "βeta full").highlighted().end();
                val.show(ui, 80.0);
                Badge::new("First", Tone::Warning).show(ui, 50.0);
                Badge::new("Second", Tone::Normal).show(ui, 50.0);
                Strip::new(
                    "A very long file name that must yield space",
                    "Selected",
                    "Error",
                )
                .show(ui);
                *action |= Surface::new(Id::unique("source"), Phase::Ready, "Drop", "Choose")
                    .action("Browse")
                    .show(ui);
            },
            false,
        );
    assert!(host.query_by_label("βeta full").is_some(), "full name");
    host.get_by_label("Browse").click_accesskit();
    host.run();
    assert!(*host.state(), "alternative");
}
#[test]
fn property_and_summary_actions_are_explicit() {
    let mut host = Harness::builder().build_ui_state(
        |ui, clicked: &mut Option<SummaryEvent>| {
            let facts = [
                Fact::new("Length", "23").unit("mm"),
                Fact::new("Count", "0").detail(Id::unique("count"), "Inspect"),
            ];
            let _event = Property::new(Id::unique("prop"), "Path", Some("Example"), "Empty")
                .copy("Copy", "Sample")
                .show(ui);
            if let Some(action) = Summary::new(
                Id::unique("summary"),
                ResultState::Partial,
                "Incomplete",
            )
            .show(ui, &facts, Some("View"), |ui| {
                ui.label("Details");
            }) {
                *clicked = Some(action);
            }
        },
        None,
    );
    host.get_by_label("View").click();
    host.run();
    assert_eq!(*host.state(), Some(SummaryEvent::Action), "view");
    host.get_by_label("Inspect").click_accesskit();
    host.run();
    assert_eq!(
        *host.state(),
        Some(SummaryEvent::Detail(Id::unique("count"))),
        "detail"
    );
}
