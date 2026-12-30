//! Viewport geometry and assistive scrolling of the public workspace bar.

use egui::accesskit::{Action, Role};
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::{Density, Motion, appearance};

const WIDTH: f32 = 240.0;

fn tabs(ui: &mut Ui, selected: &mut u8, mode: Mode) {
    let _palette = appearance::brand(ui.style_mut(), mode, Density::Comfortable, Motion::Reduced);
    let entries = [
        Item::tab(1, "Projects"),
        Item::tab(2, "Inventory"),
        Item::tab(3, "Workshop"),
        Item::tab(4, "Operations"),
        Item::tab(5, "Settings"),
    ];
    let bar = Bar::new(Id::unique("tabs"), "Views", &entries);
    if let Some(Event::Select(next)) = bar.tabs(ui, *selected) {
        *selected = next;
    }
}

#[test]
fn the_tab_list_clips_full_targets_and_tracks_keyboard_reveal() -> Result<(), &'static str> {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_pixels_per_point(1.5)
            .with_size([960.0, 160.0])
            .build_ui_state(
                |ui, selected| {
                    ui.set_width(WIDTH);
                    tabs(ui, selected, mode);
                },
                1,
            );
        let group = host.get_by_role_and_label(Role::TabList, "Views");
        let node = group.accesskit_node();
        node.data().bounds().ok_or("missing tab viewport")?;
        assert!(node.clips_children(), "the viewport clips its children");
        let viewport = group.rect();
        assert!((viewport.width() - WIDTH).abs() < 1.0, "available width");
        let first = group.get_by_role_and_label(Role::Tab, "Projects");
        let last = group.get_by_role_and_label(Role::Tab, "Settings").rect();
        assert!(viewport.contains_rect(first.rect()), "first tab in view");
        assert!(!viewport.intersects(last), "last tab starts off screen");
        assert_eq!(node.scroll_x_min(), Some(0.0), "left limit");
        assert_eq!(node.scroll_x(), Some(0.0), "initial offset");
        let limit = node.scroll_x_max().ok_or("missing horizontal extent")?;
        assert!(limit > 0.0, "more titles to the right");
        first.focus();
        host.run();
        host.key_press(Key::End);
        host.run();
        let group = host.get_by_role_and_label(Role::TabList, "Views");
        let focused = group.get_by_role_and_label(Role::Tab, "Settings");
        assert!(focused.is_focused(), "End focuses the last tab");
        assert_eq!(*host.state(), 5, "selection follows focus");
        assert_eq!(group.rect(), viewport, "viewport remains fixed");
        assert_eq!(focused.rect().size(), last.size(), "stable full target");
        assert!(viewport.contains_rect(focused.rect()), "target revealed");
        assert_eq!(
            group.accesskit_node().scroll_x(),
            Some(limit),
            "right limit"
        );
        host.key_press(Key::Home);
        host.run();
        let group = host.get_by_role_and_label(Role::TabList, "Views");
        assert_eq!(
            group.accesskit_node().scroll_x(),
            Some(0.0),
            "back at start"
        );
        assert_eq!(*host.state(), 1, "Home selects the first tab");
    }
    Ok(())
}

#[test]
fn assistive_scrolling_keeps_selection_and_loses_actions_when_the_row_fits() {
    let mut host = Harness::builder()
        .with_size([WIDTH, 160.0])
        .build_ui_state(|ui, selected| tabs(ui, selected, Mode::Dark), 1);
    let group = host.get_by_role(Role::TabList);
    let node = group.accesskit_node().data();
    assert!(node.supports_action(Action::ScrollRight), "can page right");
    assert!(!node.supports_action(Action::ScrollLeft), "at the start");
    assert!(
        node.child_supports_action(Action::ScrollIntoView),
        "tab reveal"
    );
    group.scroll_right();
    host.step();
    let group = host.get_by_role(Role::TabList);
    let first = group.get_by_role_and_label(Role::Tab, "Projects");
    let shift = group.rect().left() - first.rect().left();
    assert_eq!(
        group.accesskit_node().scroll_x(),
        Some(f64::from(shift)),
        "published position matches the rendered frame"
    );
    host.run();
    let group = host.get_by_role(Role::TabList);
    let node = group.accesskit_node().data();
    assert!(node.scroll_x().is_some_and(|x| x > 0.0), "viewport moved");
    assert!(node.supports_action(Action::ScrollLeft), "can page left");
    assert_eq!(*host.state(), 1, "scrolling leaves selection unchanged");
    group.scroll_left();
    host.run();
    let group = host.get_by_role(Role::TabList);
    assert_eq!(group.accesskit_node().scroll_x(), Some(0.0), "page left");
    group
        .get_by_role_and_label(Role::Tab, "Settings")
        .scroll_to_me();
    host.run();
    let group = host.get_by_role(Role::TabList);
    let last = group.get_by_role_and_label(Role::Tab, "Settings");
    assert!(group.rect().contains_rect(last.rect()), "scroll into view");
    assert_eq!(*host.state(), 1, "reveal leaves selection unchanged");
    host.set_size(egui::vec2(960.0, 160.0));
    host.run();
    let group = host.get_by_role(Role::TabList);
    let node = group.accesskit_node().data();
    assert!(!node.supports_action(Action::ScrollLeft), "no left action");
    assert!(
        !node.supports_action(Action::ScrollRight),
        "no right action"
    );
    assert!(node.scroll_x().is_none(), "no stale position");
    let last = group.get_by_role_and_label(Role::Tab, "Settings");
    assert!(group.rect().contains_rect(last.rect()), "full row visible");
}

#[test]
fn a_disabled_tab_list_respects_the_outer_clip_and_offers_no_scroll_actions() {
    let host = Harness::new_ui(|ui| {
        ui.set_width(WIDTH);
        let mut clip = ui.clip_rect();
        clip.max.x = ui.max_rect().right() - 24.0;
        ui.set_clip_rect(clip);
        ui.disable();
        tabs(ui, &mut 1, Mode::Light);
    });
    let group = host.get_by_role(Role::TabList);
    let node = group.accesskit_node().data();
    assert!(node.is_disabled(), "disabled list");
    assert!(
        group.rect().width() < WIDTH,
        "outer clip limits the viewport"
    );
    assert!(!node.supports_action(Action::ScrollRight), "disabled list");
    assert!(
        !node.child_supports_action(Action::ScrollIntoView),
        "disabled items"
    );
}
