//! Wrapping a radio group keeps one keyboard stop and the original reading order.

use egui::accesskit::{Role, Toggled};
use egui::{FontId, Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Choice, Choices};
use flieder_egui::{Action, Motion, appearance};

const TOOLS: [(usize, &str); 4] = [
    (0, "Select"),
    (1, "Ruler"),
    (2, "Protractor"),
    (3, "Distance"),
];

fn tools(ui: &mut Ui, current: &mut usize) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    let choices = TOOLS.map(|(key, name)| Choice::new(key, name));
    let group = Choices::new(Id::unique("tools"), "Tool", &choices);
    if let Some(selected) = group.radio_wrapped(ui, *current) {
        *current = selected;
    }
    ui.add(Action::new(Id::unique("apply"), "Apply"));
}

#[test]
fn choices_use_the_width_of_their_content_and_wrap_as_a_group() {
    for (width, single_row) in [(800.0, true), (180.0, false)] {
        let host = Harness::builder()
            .with_size(egui::vec2(width, 550.0))
            .build_ui_state(tools, 1);
        let rects =
            TOOLS.map(|(_, label)| host.get_by_role_and_label(Role::RadioButton, label).rect());
        let [first, _, _, last] = rects;
        if single_row {
            assert!(first.right() < last.left(), "short choices share a row");
            assert!(first.y_range().intersects(last.y_range()), "one line");
        } else {
            assert!(last.top() > first.bottom(), "narrow group wraps");
        }
        for [before, after] in rects.array_windows() {
            let gap = (after.left() - before.right()).max(after.top() - before.bottom());
            assert!(
                gap >= Density::Touch.gap(),
                "targets have {gap} points between them"
            );
        }
        for rect in rects {
            assert!(
                rect.left() >= 0.0 && rect.right() <= width,
                "inside the page"
            );
            assert!(
                rect.width().min(rect.height()) >= Density::Touch.target(),
                "touch target"
            );
        }
    }
}

#[test]
fn long_disabled_choices_keep_their_full_label_at_three_times_body_size() {
    let caption = "Winkelmessung für den vollständigen Entwurf";
    for mode in Mode::ALL {
        let host = Harness::builder()
            .with_size(egui::vec2(320.0, 980.0))
            .build_ui(|ui| {
                let _palette =
                    appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                ui.style_mut().override_font_id = Some(FontId::proportional(42.0));
                let options = [
                    Choice::new(1, caption).disabled(),
                    Choice::new(2, "Auswahl"),
                ];
                let group = Choices::new(Id::unique("tools"), "Werkzeug", &options);
                assert_eq!(group.radio_wrapped(ui, 2), None, "no synthetic change");
            });
        let long = host.get_by_role_and_label(Role::RadioButton, caption);
        assert!(long.accesskit_node().is_disabled(), "disabled");
        assert!(long.rect().right() <= 320.0, "caption fits the view");
        let next = host.get_by_role_and_label(Role::RadioButton, "Auswahl");
        assert!(
            long.rect().height() > next.rect().height(),
            "wraps inside the option"
        );
        assert!(!long.rect().intersects(next.rect()), "separate targets");
    }
}

#[test]
fn arrows_cross_rows_and_tab_exits_once() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(180.0, 540.0))
        .build_ui_state(tools, 1);
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_label("Ruler").is_focused(),
        "entry at selection"
    );
    for (key, chosen) in [
        (Key::ArrowDown, "Protractor"),
        (Key::ArrowRight, "Distance"),
        (Key::ArrowDown, "Select"),
        (Key::ArrowLeft, "Distance"),
        (Key::ArrowUp, "Protractor"),
    ] {
        host.key_press(key);
        host.run();
        let current = host.get_by_role_and_label(Role::RadioButton, chosen);
        assert!(current.is_focused(), "{key:?} focuses {chosen}");
        assert_eq!(
            current.accesskit_node().toggled(),
            Some(Toggled::True),
            "{chosen}"
        );
    }
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label("Apply").is_focused(), "one group stop");
    host.get_by_label("Ruler").click();
    host.run();
    assert_eq!(*host.state(), 1, "pointer selects the labelled target");
}
