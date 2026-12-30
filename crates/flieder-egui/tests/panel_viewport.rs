//! Keyboard focus in one clipped touch pane.

use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, TouchPhase, Ui, UiBuilder};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{self, Bar, Event, Item};
use flieder_egui::{Action, Density, Motion, appearance, workspace};

const PANE: &str = "Inspector";
const MENU: &str = "Panel actions";
const LAST: &str = "Appearance";
const CONTENT: &str = "Properties";
const INSIDE: &str = "Inside";

struct Host {
    mode: Mode,
    clip: Rect,
    selected: u8,
}

fn contents(ui: &mut Ui, host: &mut Host) {
    let tabs = [
        Item::tab(1, "Object"),
        Item::tab(2, "Dimensions"),
        Item::tab(3, "Position"),
        Item::tab(4, LAST),
    ];
    let bar = Bar::new(Id::unique("views"), "Views", &tabs);
    let menu = Action::flat(Id::unique("menu"), "…").accessible_name(MENU);
    let (event, _) = bar.panel_tabs_with(ui, host.selected, menu.width(ui), |ui| ui.add(menu));
    if let Some(Event::Select(selected)) = event {
        host.selected = selected;
    }
    navigation::tab_panel(ui, Id::unique("task"), CONTENT, |ui| {
        ui.add(Action::new(Id::unique("inside"), INSIDE));
    });
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), host.mode, Density::Touch, Motion::Reduced);
    ui.shrink_clip_rect(host.clip);
    workspace::panel_viewport(ui, Id::unique("pane"), PANE, |ui| {
        contents(ui, host);
    });
}

fn check_focus(host: &Harness<'_, Host>, title: &str, scale: f32) {
    let group = host.get_by_role_and_label(Role::Group, PANE);
    assert_eq!(group.rect(), host.state().clip, "only the visible pane");
    assert!(
        group.accesskit_node().data().clips_children(),
        "clipped children"
    );
    let target = group.get_by_label(title);
    assert!(target.is_focused(), "focus on {title}");
    let tolerance = 0.5 / scale;
    assert!(
        group.rect().expand(tolerance).contains_rect(target.rect()),
        "{title} at {:?} exceeds {:?} at {scale}",
        target.rect(),
        group.rect()
    );
    assert!(
        target.rect().width() >= Density::Touch.target()
            && target.rect().height() >= Density::Touch.target(),
        "full touch target for {title}"
    );
    if title == LAST {
        let strip = group.get_by_role(Role::TabList);
        assert!(
            strip.rect().expand(tolerance).contains_rect(target.rect()),
            "whole active tab"
        );
    }
    if title == INSIDE {
        let task = group.get_by_role_and_label(Role::TabPanel, CONTENT);
        assert!(
            group.rect().expand(tolerance).contains_rect(task.rect()),
            "panel uses visible bounds"
        );
        assert!(
            task.rect().expand(tolerance).contains_rect(target.rect()),
            "whole first control inside panel"
        );
    }
}

fn pane(mode: Mode, width: f32, scale: f32) -> Harness<'static, Host> {
    let clip = Rect::from_min_size(egui::pos2(32.0, 24.0), egui::vec2(width, 96.0));
    Harness::builder()
        .with_size([420.0, 360.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            draw,
            Host {
                mode,
                clip,
                selected: 4,
            },
        )
}

#[test]
fn tab_and_reverse_tab_reveal_every_stop_in_a_short_touch_pane() {
    for mode in Mode::ALL {
        for scale in [1.5, 2.0] {
            for width in [95.0, 96.0, 107.0, 108.0] {
                let mut host = pane(mode, width, scale);
                assert_eq!(
                    host.get_all_by_role(Role::Tab).count(),
                    4,
                    "four local tabs"
                );
                for (modifiers, title) in [
                    (Modifiers::NONE, LAST),
                    (Modifiers::NONE, MENU),
                    (Modifiers::NONE, INSIDE),
                    (Modifiers::SHIFT, MENU),
                    (Modifiers::SHIFT, LAST),
                ] {
                    host.key_press_modifiers(modifiers, Key::Tab);
                    host.run();
                    check_focus(&host, title, scale);
                }
            }
        }
    }
}

#[test]
fn scrolling_remains_manual_until_a_focus_or_layout_change() {
    for scale in [1.5, 2.0] {
        let mut host = pane(Mode::Light, 96.0, scale);
        host.get_by_label(INSIDE).focus();
        host.run();
        check_focus(&host, INSIDE, scale);
        let clip = host.state().clip;
        host.event(egui::Event::PointerMoved(clip.center()));
        host.event(egui::Event::MouseWheel {
            source: MouseWheelSource::Unknown,
            unit: MouseWheelUnit::Point,
            delta: egui::vec2(0.0, clip.height()),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
        });
        host.run();
        host.run();
        assert!(
            host.get_by_label(INSIDE).is_focused(),
            "scroll retains focus"
        );
        assert!(
            !clip.intersects(host.get_by_label(INSIDE).rect()),
            "unforced scroll"
        );
        assert!(
            clip.contains_rect(host.get_by_label(LAST).rect()),
            "titles visible again"
        );
        host.state_mut().clip.set_width(108.0);
        host.run();
        check_focus(&host, INSIDE, scale);
    }
}

#[test]
fn only_the_focused_pane_scrolls() {
    let mut host = Harness::builder().with_size([320.0, 220.0]).build_ui(|ui| {
        let _palette =
            appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
        for (name, left) in [("First", 12.0), ("Second", 128.0)] {
            let id = Id::unique(name);
            let area = Rect::from_min_size(egui::pos2(left, 12.0), egui::vec2(96.0, 96.0));
            let mut tile = ui.new_child(UiBuilder::new().max_rect(area));
            workspace::panel_viewport(&mut tile, id, name, |ui| {
                for (key, title) in ["Top", "Middle", "End"].into_iter().enumerate() {
                    ui.add(Action::new(id.with(key), title));
                }
            });
        }
    });
    let second_top = host.get_by_label("Second").get_by_label("Top").rect();
    host.get_by_label("First").get_by_label("End").focus();
    host.run();
    let first = host.get_by_label("First");
    let end = first.get_by_label("End").rect();
    assert!(
        first.rect().contains_rect(end),
        "first pane reveals focused end"
    );
    assert_eq!(
        host.get_by_label("Second").get_by_label("Top").rect(),
        second_top,
        "second pane stays at the start"
    );
    host.get_by_label("Second").get_by_label("End").focus();
    host.run();
    assert_eq!(
        host.get_by_label("First").get_by_label("End").rect(),
        end,
        "first pane keeps its offset"
    );
    let second = host.get_by_label("Second");
    assert!(
        second
            .rect()
            .contains_rect(second.get_by_label("End").rect()),
        "second pane reveals its own end"
    );
}
