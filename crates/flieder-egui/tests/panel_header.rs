//! Shared panel surfaces under scrollable tabs, gaps and menu controls.

use egui::accesskit::Role;
use egui::{Color32, Id, Key, Modifiers, PointerButton, Rect, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Item};
use flieder_egui::{Action, Density, Motion, appearance, workspace};

const MENU: &str = "Panel actions";
const SHORT: &[&str] = &["Plan"];
const LONG: &[&str] = &["Station overview", "Layout and connections", "Catalogue"];

struct Header {
    bounds: Rect,
    fill: Color32,
    divider: Color32,
}

fn header(
    mode: Mode,
    density: Density,
    width: f32,
    titles: &'static [&'static str],
) -> Harness<'static, Header> {
    Harness::builder()
        .with_size([520.0, 360.0])
        .with_pixels_per_point(1.5)
        .build_ui_state(
            move |ui, state: &mut Header| {
                let _palette = appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
                ui.set_width(width);
                state.fill = ui.visuals().window_fill;
                state.divider = workspace::colours(ui).divider;
                let items: Vec<_> = titles
                    .iter()
                    .enumerate()
                    .map(|(index, &name)| Item::tab(index, name))
                    .collect();
                let bar = Bar::new(Id::unique("views"), "Views", &items);
                let menu = Action::flat(Id::unique("more"), "…").accessible_name(MENU);
                state.bounds = ui
                    .vertical(|ui| {
                        let _outcome = bar.panel_tabs_with(ui, 0, menu.width(ui), |ui| {
                            let button = ui.add(menu);
                            let request = button.clicked().then_some(button.rect.left_bottom());
                            let actions = [Item::command(1, "Move")];
                            Bar::new(Id::unique("actions"), MENU, &actions)
                                .context_menu_at(ui, &button, request)
                        });
                    })
                    .response
                    .rect;
            },
            Header {
                bounds: Rect::NOTHING,
                fill: Color32::TRANSPARENT,
                divider: Color32::TRANSPARENT,
            },
        )
}

fn check_surface(host: &Harness<'_, Header>) {
    let state = host.state();
    let rect = state.bounds;
    let shapes = &host.output().shapes;
    let fill = shapes.iter().position(|clip| matches!(&clip.shape,
        Shape::Rect(frame) if frame.fill == state.fill && frame.rect.intersect(clip.clip_rect) == rect
    ));
    let label = shapes.iter().position(|clip| {
        matches!(&clip.shape,
            Shape::Text(text) if text.galley.text() == "…"
        )
    });
    assert!(
        matches!((fill, label), (Some(a), Some(b)) if a < b),
        "panel fill under the entire header {rect:?} and menu"
    );
    let mut rules = shapes.iter().filter_map(|clip| {
        let Shape::LineSegment { points, stroke } = &clip.shape else {
            return None;
        };
        (stroke.color == state.divider && (points[0].y - points[1].y).abs() < f32::EPSILON)
            .then_some(*points)
    });
    let edge = rect.translate(egui::vec2(0.0, -0.5));
    assert_eq!(
        rules.next(),
        Some([edge.left_bottom(), edge.right_bottom()]),
        "one full-width bottom rule"
    );
    assert!(rules.next().is_none(), "no rule between the rows");
}

#[test]
fn the_whole_header_shares_one_background_and_lower_edge() {
    for mode in Mode::ALL {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for (width, titles) in [(460.0, SHORT), (160.0, LONG), (108.0, LONG), (96.0, LONG)] {
                let host = header(mode, density, width, titles);
                check_surface(&host);
                let group = host.get_by_role(Role::TabList);
                let menu = host.get_by_role_and_label(Role::Button, MENU);
                assert!(
                    host.state().bounds.contains_rect(menu.rect()),
                    "menu inside header"
                );
                assert!(
                    !group.rect().intersect(menu.rect()).is_positive(),
                    "distinct targets"
                );
                assert_eq!(
                    group.get_all_by_role(Role::Tab).count(),
                    titles.len(),
                    "all titles exposed"
                );
            }
        }
    }
}

#[test]
fn the_menu_remains_focusable_and_opens_above_the_header_surface() {
    for width in [96.0, 108.0] {
        let mut host = header(Mode::Dark, Density::Touch, width, LONG);
        let button = host.get_by_label(MENU);
        let bounds = button.rect();
        let id = button.accesskit_node().id();
        button.focus();
        host.run();
        assert!(host.get_by_label(MENU).is_focused(), "focus reaches menu");
        check_surface(&host);
        host.key_press(Key::Enter);
        host.run();
        assert!(host.get_by_label("Move").is_focused(), "open menu");
        host.key_press(Key::Escape);
        host.run();
        let button = host.get_by_label(MENU);
        assert_eq!(button.rect(), bounds, "menu target stays fixed");
        assert_eq!(button.accesskit_node().id(), id, "stable identity");
        assert!(button.is_focused(), "focus returns to menu");
    }
}

fn menu_feedback(host: &Harness<'_, Header>) -> bool {
    let menu = host.get_by_role_and_label(Role::Button, MENU).rect();
    let strip = host.get_by_role(Role::TabList).rect();
    host.output().shapes.iter().any(|clip| {
        matches!(&clip.shape, Shape::Rect(frame)
            if frame.fill.a() > 0 && clip.clip_rect.contains(menu.center())
            && frame.rect.contains(menu.center())
            && !frame.rect.contains(strip.center()))
    })
}

#[test]
fn the_flat_menu_only_paints_its_own_fill_during_interaction() {
    for (density, width) in [(Density::Comfortable, 320.0), (Density::Touch, 96.0)] {
        let mut host = header(Mode::Dark, density, width, LONG);
        assert!(!menu_feedback(&host), "no idle menu box");
        let menu = host.get_by_label(MENU);
        let pos = menu.rect().center();
        menu.hover();
        host.run();
        check_surface(&host);
        assert!(menu_feedback(&host), "hover feedback");
        for pressed in [true, false] {
            host.event(egui::Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            host.step();
            if pressed {
                check_surface(&host);
                assert!(menu_feedback(&host), "press feedback");
            }
        }
        host.run();
        assert!(host.get_by_label("Move").is_focused(), "click opens menu");
    }
}
