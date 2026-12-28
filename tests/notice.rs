//! Verify announcements and geometry through the public widget API.

use egui::accesskit::{Live, Role};
use egui::{Color32, CornerRadius, Id, Margin, Rect, TextStyle};
use egui_components::{Notice, NoticeStyle, Severity};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const STYLE: NoticeStyle = NoticeStyle {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    padding: Margin::same(8),
    radius: CornerRadius::same(4),
};

#[test]
fn announcement_priority_survives_identical_colours() {
    let harness = Harness::new_ui(|ui| {
        ui.add(Notice::new("Pending", Severity::Warning, STYLE));
        ui.add(Notice::new("Failed", Severity::Error, STYLE));
    });
    for (text, role, live) in [
        ("Pending", Role::Status, Live::Polite),
        ("Failed", Role::Alert, Live::Assertive),
    ] {
        let item = harness.get_by_label(text);
        assert_eq!(item.accesskit_node().role(), role, "role for {text}");
        assert_eq!(item.accesskit_node().live(), live, "priority for {text}");
    }
}

#[test]
fn long_notices_wrap_inside_the_available_width() {
    let mut bounds = Rect::NOTHING;
    let mut available = Rect::NOTHING;
    let mut row_height = 0.0;
    {
        let _harness = Harness::builder()
            .with_size(egui::vec2(220.0, 360.0))
            .with_pixels_per_point(1.5)
            .build_ui(|ui| {
                row_height = ui.text_style_height(&TextStyle::Body);
                available = ui.available_rect_before_wrap();
                bounds = ui
                    .add(Notice::new(
                        "A long message that needs more than one line on a small display.",
                        Severity::Warning,
                        STYLE,
                    ))
                    .rect;
            });
    }
    assert!(
        available.expand(1.0).contains_rect(bounds),
        "fit {bounds:?} within {available:?}"
    );
    assert!(
        bounds.height() > row_height + STYLE.padding.sum().y,
        "wrap the notice over multiple rows"
    );
}

#[test]
fn the_remaining_announcement_keeps_its_identity_when_the_first_clears() {
    let mut harness = Harness::builder().build_ui_state(
        |ui, first: &mut bool| {
            if *first {
                ui.add(
                    Notice::new("Warning", Severity::Warning, STYLE).with_id(Id::unique("first")),
                );
            }
            ui.add(Notice::new("Failure", Severity::Error, STYLE).with_id(Id::unique("second")));
        },
        true,
    );
    let id = harness.get_by_label("Failure").accesskit_node().id();
    *harness.state_mut() = false;
    harness.run();
    assert_eq!(
        harness.get_by_label("Failure").accesskit_node().id(),
        id,
        "retain the second live node"
    );
}
