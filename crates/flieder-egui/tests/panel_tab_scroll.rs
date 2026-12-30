//! Wheel scrolling and keyboard focus in a vertically scrolling panel workspace.

use egui::accesskit::Role;
use egui::{
    Button, Id, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, ScrollArea, TouchPhase, Ui,
    UiBuilder,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::{Density, Motion, appearance};

const CONTENT_HEIGHT: f32 = 645.0;
const RESULT_TOP: f32 = 540.0;
const TITLES: [[&str; 2]; 2] = [["Übersicht", "Ergebnisse"], ["Overview", "Results"]];
const WIDE_TITLES: [[&str; 2]; 2] = [
    [
        "Übersicht über die aktuell ausgewählten Dokumente",
        "Suchergebnisse für alle gespeicherten Dokumente",
    ],
    [
        "Overview of the documents currently selected",
        "Search results for all documents in this collection",
    ],
];

struct Workspace {
    titles: [&'static str; 2],
    selected: usize,
    tab_top: f32,
    viewport: Rect,
    result: Rect,
}

fn draw(ui: &mut Ui, state: &mut Workspace) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::Dark,
        Density::Comfortable,
        Motion::Reduced,
    );
    let bounds = Rect::from_min_size(egui::pos2(40.0, 187.0), egui::vec2(560.0, 173.0));
    let mut panel = ui.new_child(UiBuilder::new().max_rect(bounds));
    let mut area = ScrollArea::vertical().auto_shrink([false, false]);
    if state.viewport == Rect::NOTHING {
        area = area.vertical_scroll_offset(324.0);
    }
    let output = area.show(&mut panel, |ui| {
        ui.set_min_height(CONTENT_HEIGHT);
        let top = ui.cursor().top();
        ui.add_space(state.tab_top);
        let tabs = [Item::tab(0, state.titles[0]), Item::tab(1, state.titles[1])];
        let bar = Bar::new(Id::unique("views"), "Views", &tabs);
        if let Some(Event::Select(key)) = bar.panel_tabs(ui, state.selected) {
            state.selected = key;
        }
        ui.add_space(top + RESULT_TOP - ui.cursor().top());
        state.result = ui.add_sized([240.0, 36.0], Button::new("01")).rect;
    });
    state.viewport = output.inner_rect;
}

fn focused_workspace(scale: f32, titles: [&'static str; 2]) -> Harness<'static, Workspace> {
    let mut host = Harness::builder()
        .with_size([640.0, 400.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            draw,
            Workspace {
                titles,
                selected: 0,
                tab_top: 386.0,
                viewport: Rect::NOTHING,
                result: Rect::NOTHING,
            },
        );
    host.get_by_role_and_label(Role::Tab, titles[0]).click();
    host.run();
    check_tab(&host, 0, true);
    host
}

fn check_tab(host: &Harness<'_, Workspace>, index: usize, visible: bool) {
    let state = host.state();
    let [first, second] = state.titles;
    let title = if index == 0 { first } else { second };
    let tab = host.get_by_role_and_label(Role::Tab, title);
    assert_eq!(state.selected, index, "active panel");
    assert_eq!(tab.accesskit_node().is_selected(), Some(true), "{title}");
    assert!(tab.is_focused(), "focus on {title}");
    if visible {
        let tolerance = egui::vec2(0.5 / host.output().pixels_per_point, 0.0);
        assert!(
            state.viewport.expand2(tolerance).contains_rect(tab.rect()),
            "{title} at {:?} outside {:?}",
            tab.rect(),
            state.viewport
        );
    } else {
        assert!(
            state.viewport.intersect(tab.rect()).height() <= 0.0,
            "{title} scrolled back to {:?} in {:?}, result at {:?}",
            tab.rect(),
            state.viewport,
            state.result
        );
    }
}

fn wheel(host: &mut Harness<'_, Workspace>, delta: f32) {
    host.event(egui::Event::PointerMoved(host.state().viewport.center()));
    host.event(egui::Event::MouseWheel {
        source: MouseWheelSource::Unknown,
        unit: MouseWheelUnit::Point,
        delta: egui::vec2(0.0, delta),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    host.run();
    let result = host.state().result;
    host.run();
    assert_eq!(host.state().result, result, "wheel position stays put");
}

#[test]
fn wheel_scrolling_holds_until_the_user_moves_focus_to_another_panel() {
    for titles in TITLES {
        for scale in [1.0, 1.5] {
            check_wheel(focused_workspace(scale, titles));
        }
    }
}

#[test]
fn arrow_keys_reveal_the_next_tab_in_both_scroll_areas() {
    for titles in WIDE_TITLES {
        for scale in [1.0, 1.5] {
            let host = focused_workspace(scale, titles);
            let strip = host.get_by_role(Role::TabList);
            assert!(
                strip
                    .accesskit_node()
                    .data()
                    .scroll_x_max()
                    .is_some_and(|x| x > 0.0),
                "titles overflow horizontally"
            );
            check_wheel(host);
        }
    }
}

fn check_wheel(mut host: Harness<'_, Workspace>) {
    wheel(&mut host, -CONTENT_HEIGHT);
    check_tab(&host, 0, false);
    assert!(
        host.state().viewport.contains_rect(host.state().result),
        "first result in view"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    check_tab(&host, 1, true);

    wheel(&mut host, CONTENT_HEIGHT);
    check_tab(&host, 1, false);
    assert!(
        host.state().result.top() > host.state().viewport.bottom(),
        "scrolled above results"
    );
    host.key_press(Key::ArrowLeft);
    host.run();
    check_tab(&host, 0, true);
}

#[test]
fn moving_the_tab_strip_within_the_content_reveals_its_focused_tab() {
    for titles in TITLES.into_iter().chain(WIDE_TITLES) {
        for scale in [1.0, 1.5] {
            let mut host = focused_workspace(scale, titles);
            host.state_mut().tab_top = 150.0;
            host.run();
            check_tab(&host, 0, true);
        }
    }
}
