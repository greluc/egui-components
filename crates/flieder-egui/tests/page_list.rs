//! Adaptive settings pages preserve a single selector and stable panel focus.

use egui::accesskit::{Orientation, Role};
use egui::{FontId, Id, Key, TextStyle};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::metrics;
use flieder_egui::inputs::{Choice, Choices};

const OPTIONS: [Choice<'static, u8>; 4] = [
    Choice::new(0, "Allgemein"),
    Choice::new(1, "Anzeigen"),
    Choice::new(2, "Gesperrt").disabled(),
    Choice::new(3, "Tastenkürzel"),
];
const WIDE: f32 = 1440.0;
const NARROW: f32 = 320.0;
struct Pages {
    width: f32,
    scale: f32,
    selected: u8,
}

fn pages(width: f32, scale: f32) -> Harness<'static, Pages> {
    Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .build_ui_state(
            |ui, state: &mut Pages| {
                ui.set_max_width(state.width);
                let font = FontId::proportional(state.scale * f32::from(metrics::BODY));
                ui.style_mut().text_styles.insert(TextStyle::Button, font);
                let choices = Choices::new(Id::unique("pages"), "Seiten", &OPTIONS);
                if let Some(next) = choices.pages(ui, state.selected, 280.0, |ui| {
                    let _action = ui.button("Bearbeiten");
                }) {
                    state.selected = next;
                }
            },
            Pages {
                width,
                scale,
                selected: 0,
            },
        )
}

fn press(host: &mut Harness<'_, Pages>, key: Key) {
    host.key_press(key);
    host.run();
}

fn assert_vertical(host: &Harness<'_, Pages>, name: &str) {
    let list = host.get_by_role(Role::TabList);
    assert_eq!(
        list.accesskit_node().data().orientation(),
        Some(Orientation::Vertical),
        "vertical page selector"
    );
    let tab = host.get_by_role_and_label(Role::Tab, name);
    let panel = host.get_by_role_and_label(Role::TabPanel, name);
    assert_eq!(
        tab.accesskit_node().is_selected(),
        Some(true),
        "current tab"
    );
    assert_eq!(
        tab.accesskit_node().data().controls(),
        &[panel.accesskit_node().locate().0],
        "tab controls its own page"
    );
    assert!(
        tab.rect().right() < panel.rect().left(),
        "page follows the tab list"
    );
    assert!(
        host.query_by_role(Role::ComboBox).is_none(),
        "no second selector"
    );
}

#[test]
fn vertical_tabs_skip_disabled_choices_and_share_one_stop() {
    let mut host = pages(480.0, 1.0);
    press(&mut host, Key::Tab);
    for (key, selected) in [
        (Key::ArrowDown, 1),
        (Key::ArrowDown, 3),
        (Key::ArrowDown, 0),
        (Key::ArrowUp, 3),
        (Key::Home, 0),
        (Key::End, 3),
    ] {
        press(&mut host, key);
        assert_eq!(host.state().selected, selected);
    }
    assert_vertical(&host, "Tastenkürzel");
    press(&mut host, Key::Tab);
    assert!(host.get_by_label("Bearbeiten").is_focused());
}

#[test]
fn resizing_preserves_selector_and_page_focus_at_both_scales() {
    for scale in [1.0, 3.0] {
        let mut host = pages(WIDE, scale);
        press(&mut host, Key::Tab);
        press(&mut host, Key::ArrowDown);
        host.state_mut().width = NARROW;
        host.run();
        assert!(host.query_by_role(Role::TabList).is_none());
        assert!(host.query_by_role(Role::Tab).is_none());
        let field = host.get_by_role_and_label(Role::ComboBox, "Seiten");
        assert!(field.is_focused());
        assert_eq!(field.accesskit_node().value().as_deref(), Some("Anzeigen"));
        for key in [Key::Space, Key::ArrowDown, Key::Enter] {
            press(&mut host, key);
        }
        assert_eq!(host.state().selected, 3);
        host.state_mut().width = WIDE;
        host.run();
        assert_vertical(&host, "Tastenkürzel");
        assert!(
            host.get_by_role_and_label(Role::Tab, "Tastenkürzel")
                .is_focused()
        );
        press(&mut host, Key::Tab);
        for width in [NARROW, WIDE] {
            host.state_mut().width = width;
            host.run();
            assert!(host.get_by_label("Bearbeiten").is_focused());
        }
    }
}

#[test]
fn enlarging_text_cancels_an_unconfirmed_popup_on_return_to_tabs() {
    let mut host = pages(480.0, 1.0);
    press(&mut host, Key::Tab);
    host.state_mut().scale = 3.0;
    host.run();
    press(&mut host, Key::Space);
    press(&mut host, Key::ArrowDown);
    host.get_by_role(Role::ListBox);
    host.state_mut().scale = 1.0;
    host.run();
    assert!(host.query_by_role(Role::ListBox).is_none());
    assert_vertical(&host, "Allgemein");
    assert!(
        host.get_by_role_and_label(Role::Tab, "Allgemein")
            .is_focused()
    );
}
