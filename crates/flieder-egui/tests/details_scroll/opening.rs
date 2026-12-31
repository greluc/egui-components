use egui::accesskit::Role;
use egui::{Key, Rect, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::Density;
use flieder_egui::design::{Mode, metrics};
use flieder_egui::workspace::InspectorPlacement;

use super::Catalogue;

fn filtered(ui: &mut Ui, model: &mut Catalogue) {
    let mut panel = super::panel(ui);
    let filters = if model.translated {
        ["Suchen", "Filtern"]
    } else {
        ["Search", "Filter"]
    };
    super::show_catalogue(&mut panel, model, &filters);
}

#[test]
fn the_default_keeps_an_already_visible_command_in_place() {
    let mut host = Harness::builder()
        .with_size([640.0, 400.0])
        .build_ui_state(filtered, Catalogue::default());
    let command = host.get_by_role_and_label(Role::Button, "Details");
    let top = command.rect().top();
    command.click();
    host.run();
    let back = host.get_by_role_and_label(Role::Button, "Back");
    assert!(back.is_focused(), "back receives focus");
    assert!(
        (back.rect().top() - top).abs() <= f32::EPSILON,
        "no extra scrolling"
    );
}

#[test]
fn the_builtin_details_command_uses_the_same_placement() {
    let mut state = Catalogue::default();
    state.route.set_inspector_placement(InspectorPlacement::Top);
    let mut host = Harness::builder()
        .with_size([640.0, 400.0])
        .build_ui_state(filtered, state);
    host.get_by_role_and_label(Role::Button, "Details")
        .click_accesskit();
    host.run();
    let page = host.state().viewport.unwrap_or(Rect::NOTHING);
    let back = host.get_by_role_and_label(Role::Button, "Back");
    let inset = f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH);
    assert!(back.is_focused(), "back receives focus");
    assert!(
        (back.rect().top() - inset - page.top()).abs() <= 1.0,
        "back at the top"
    );
}

#[test]
fn opening_at_the_top_makes_room_for_content_once() {
    for mode in Mode::ALL {
        for density in [Density::Comfortable, Density::Touch] {
            for scale in [1.0, 1.5, 2.0] {
                for translated in [false, true] {
                    check_opening(mode, density, scale, translated);
                }
            }
        }
    }
}

fn check_opening(mode: Mode, density: Density, scale: f32, translated: bool) {
    let mut state = Catalogue {
        mode,
        density,
        translated,
        ..Catalogue::default()
    };
    state.route.set_inspector_placement(InspectorPlacement::Top);
    let mut host = Harness::builder()
        .with_size([640.0, 400.0])
        .with_pixels_per_point(scale)
        .build_ui_state(filtered, state);
    let (row, back) = if translated {
        ("Objekt 0", "Zurück")
    } else {
        ("Record 0", "Back")
    };
    let page = host.state().viewport.unwrap_or(Rect::NOTHING);
    let first = host.get_by_role_and_label(Role::Button, row);
    let before = first.rect();
    let id = first.accesskit_node().id();
    assert!(
        page.contains_rect(before),
        "first row starts in the viewport"
    );
    let (outer, inner) = (host.state().outer, host.state().inner);
    first.click();
    host.run();
    let command = host.get_by_role_and_label(Role::Button, back);
    let ring = command
        .rect()
        .expand(f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH));
    assert!(command.is_focused(), "back has keyboard focus");
    assert!(
        (ring.top() - page.top()).abs() <= 1.0 / scale,
        "{mode:?} {density:?} {scale} {back} focus at {ring:?} in {page:?}"
    );
    assert!(
        page.contains_rect(host.get_by_label("Preview").rect()),
        "first content visible"
    );
    let top = host.state().outer;
    super::scroll_preview(&mut host, page.center(), 96.0);
    let scrolled = host.state().outer;
    assert!(scrolled > top, "wheel scrolls past the return command");
    host.state_mut().translated = !translated;
    host.run();
    assert!(
        (host.state().outer - scrolled).abs() <= f32::EPSILON,
        "translation keeps the wheel position"
    );
    host.key_press(Key::Enter);
    host.run();
    let restored = host.get_by_role_and_label(
        Role::Button,
        if translated { "Record 0" } else { "Objekt 0" },
    );
    assert!(restored.is_focused(), "Enter returns to the opener");
    assert_eq!(restored.accesskit_node().id(), id, "original row identity");
    assert_eq!(restored.rect(), before, "original row bounds");
    assert!(
        (host.state().outer - outer).abs() * scale < 0.5
            && (host.state().inner - inner).abs() * scale < 0.5,
        "both offsets return to the same physical pixel"
    );
}
