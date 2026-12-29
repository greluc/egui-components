use egui::accesskit::Role;
use egui::{FontId, Id, Key, Pos2, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, metrics};
use flieder_egui::navigation::{Bar, ContextMenuOutcome, Item, MenuSpace};
use flieder_egui::{Density, Motion, appearance};

use super::SCREEN;

const HELP: &str = "Explain";
const CLOSE: &str = "Close explanation";
const LONG: &str = "This item belongs to a newer document. Open the original and make a copy before editing the document again.";

#[derive(Clone, Copy, Debug)]
enum Menu {
    Title,
    Context(Pos2),
}

fn open(menu: Menu, mode: Mode, label: &'static str, text: &'static str) -> Harness<'static> {
    let mut request = match menu {
        Menu::Title => None,
        Menu::Context(pos) => Some(pos),
    };
    let mut host = super::large_window().build_ui(move |ui| {
        let _palette = appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
        ui.style_mut().override_font_id =
            Some(FontId::proportional(3.0 * f32::from(metrics::BODY)));
        let commands = [
            Item::command(1, "A").disabled_with_tooltip("Nothing has changed."),
            Item::command(2, label).disabled_with_tooltip(text),
            Item::command(3, "B"),
        ];
        let titles = [Item::submenu(0, "File", &commands)];
        let items = match menu {
            Menu::Title => titles.as_slice(),
            Menu::Context(_) => commands.as_slice(),
        };
        let bar = Bar::new(Id::unique("actions"), "Actions", items)
            .focus_disabled()
            .without_pointer_preselection()
            .reason_actions(HELP, CLOSE);
        match menu {
            Menu::Title => {
                let space = MenuSpace {
                    available: ui.available_size(),
                    fixed_height: 0.0,
                    content_height: 48.0,
                };
                assert_eq!(bar.responsive_menu_bar(ui, space), None, "no dispatch");
            }
            Menu::Context(_) => {
                let opener = ui.button("Workspace");
                assert_eq!(
                    bar.context_menu_outcome_at(ui, &opener, request.take()),
                    ContextMenuOutcome::Open,
                    "no dispatch or dismissal"
                );
            }
        }
    });
    if matches!(menu, Menu::Title) {
        host.key_press(Key::F10);
        host.run();
    }
    for _ in 0..2 {
        host.key_press(Key::ArrowDown);
        host.run();
    }
    host
}

fn assert_page(host: &Harness<'_>, name: &str, text: &str) {
    let page = host.get_by_role_and_label(Role::ScrollView, name);
    assert!(page.is_focused(), "read immediately");
    assert_eq!(
        page.accesskit_node().data().scroll_y(),
        Some(0.0),
        "start at the top"
    );
    assert_eq!(
        page.get_by_value(text).value().as_deref(),
        Some(text),
        "all lines"
    );
    let close = host.get_by_role_and_label(Role::Button, CLOSE);
    assert!(
        SCREEN.contains_rect(close.rect()),
        "close target {:?}",
        close.rect()
    );
    assert!(
        !page.rect().intersects(close.rect()),
        "separate from scrolling"
    );
}

fn assert_end(host: &Harness<'_>, text: &str) {
    assert!(
        host.output().shapes.iter().any(|clip| {
            let Shape::Text(shape) = &clip.shape else {
                return false;
            };
            let galley = &shape.galley;
            galley.text() == text
                && !galley.elided
                && galley
                    .job
                    .sections
                    .first()
                    .is_some_and(|s| s.format.font_id.size >= 3.0 * f32::from(metrics::BODY))
                && galley.rows.last().is_some_and(|line| {
                    let row = line.rect().translate(shape.pos.to_vec2());
                    clip.clip_rect
                        .intersect(SCREEN)
                        .expand(0.5)
                        .contains_rect(row)
                })
        }),
        "last line visible at full size"
    );
}

fn assert_visible_menu(host: &Harness<'_>, item: egui::Rect) {
    let bounds = host.get_by_role(Role::Menu).rect();
    assert!(
        bounds.is_positive() && SCREEN.expand(1.0).contains_rect(bounds) && bounds.intersects(item),
        "menu {bounds:?} owner {item:?}"
    );
    assert!(
        host.output().shapes.iter().any(|clip| {
            let Shape::Rect(frame) = &clip.shape else {
                return false;
            };
            let painted = frame.rect.intersect(clip.clip_rect).intersect(SCREEN);
            painted.expand(1.0).contains_rect(bounds) && bounds.expand(1.0).contains_rect(painted)
        }),
        "menu matches painted frame {bounds:?}"
    );
}
fn exercise(menu: Menu, mode: Mode, label: &'static str, text: &'static str) {
    let mut host = open(menu, mode, label, text);
    let command = host.get_by_role_and_label(Role::MenuItem, label);
    assert_visible_menu(&host, command.rect());
    let owner = command.accesskit_node().id();
    assert!(command.is_focused(), "focused command for {menu:?}");
    assert_eq!(
        command.accesskit_node().description().as_deref(),
        Some(text),
        "closed description"
    );
    for escape in [true, false] {
        let help = host.get_by_role_and_label(Role::Button, HELP);
        assert!(
            SCREEN.contains_rect(help.rect()),
            "help at {:?}",
            help.rect()
        );
        if escape {
            help.click_accesskit();
        } else {
            help.click();
        }
        host.run();
        assert_page(&host, label, text);
        host.key_press(Key::End);
        host.run();
        assert_end(&host, text);
        if escape {
            host.key_press(Key::Escape);
        } else {
            host.get_by_role_and_label(Role::Button, CLOSE).click();
        }
        host.run();
        let restored = host.get_by_role_and_label(Role::MenuItem, label);
        assert_visible_menu(&host, restored.rect());
        assert!(restored.is_focused(), "owner regains focus");
        assert_eq!(restored.accesskit_node().id(), owner, "stable owner");
        assert!(
            host.output().shapes.iter().any(|clip| {
                matches!(&clip.shape, Shape::Text(shape) if shape.galley.text() == label
                    && clip.clip_rect.intersect(SCREEN).contains_rect(restored.rect()))
            }),
            "visible owner for {menu:?} at {:?}",
            restored.rect()
        );
        assert_eq!(
            restored.accesskit_node().description().as_deref(),
            Some(text),
            "description retained"
        );
        host.key_press(Key::ArrowDown);
        host.run();
        assert!(host.get_by_label("B").is_focused(), "resume navigation");
        host.key_press(Key::ArrowUp);
        host.run();
    }
}

#[test]
fn both_menu_kinds_return_to_the_same_disabled_command() {
    for mode in Mode::ALL {
        for menu in [
            Menu::Title,
            Menu::Context(egui::pos2(200.0, 115.0)),
            Menu::Context(SCREEN.right_bottom()),
        ] {
            exercise(menu, mode, "Save another copy", LONG);
        }
    }
}

fn touch(host: &mut Harness<'_>, start: Pos2, end: Pos2) {
    use egui::{Event, Modifiers, PointerButton, TouchDeviceId, TouchId, TouchPhase};

    for (phase, pos) in [
        (TouchPhase::Start, start),
        (TouchPhase::Move, start.lerp(end, 0.5)),
        (TouchPhase::Move, end),
        (TouchPhase::End, end),
    ] {
        if phase == TouchPhase::Move && start == end {
            continue;
        }
        host.event(Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        });
        host.event(Event::PointerMoved(pos));
        if phase != TouchPhase::Move {
            host.event(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: phase == TouchPhase::Start,
                modifiers: Modifiers::NONE,
            });
        }
        if phase == TouchPhase::End {
            host.event(Event::PointerGone);
        }
        host.step();
    }
}

#[test]
fn touch_scrolls_only_the_explanation_and_keeps_close_in_reach() {
    for menu in [Menu::Title, Menu::Context(SCREEN.right_bottom())] {
        let mut host = open(menu, Mode::DarkContrast, "Save", LONG);
        let help = host.get_by_role_and_label(Role::Button, HELP).rect();
        assert!(SCREEN.contains_rect(help), "help {help:?}");
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape, Shape::Text(t) if t.galley.text() == "?" && clip.clip_rect.contains(help.center()))), "touchable {help:?}");
        assert!(
            help.width() >= 48.0 && help.height() >= 48.0,
            "touch target"
        );
        touch(&mut host, help.center(), help.center());
        host.run();
        assert!(
            host.query_by_value(LONG).is_some(),
            "tap on {help:?} in {menu:?} opens help"
        );
        assert_page(&host, "Save", LONG);
        let close = host.get_by_label(CLOSE).rect();
        let page = host
            .get_by_role_and_label(Role::ScrollView, "Save")
            .rect()
            .shrink(12.0);
        touch(&mut host, page.center_bottom(), page.center_top());
        host.run();
        let reading = host.get_by_role_and_label(Role::ScrollView, "Save");
        assert!(
            reading
                .accesskit_node()
                .data()
                .scroll_y()
                .is_some_and(|y| y > 0.0),
            "drag scrolls"
        );
        assert_eq!(host.get_by_label(CLOSE).rect(), close, "fixed close");
        touch(&mut host, close.center(), close.center());
        host.run();
        assert!(host.get_by_label("Save").is_focused(), "back to command");
    }
}

#[test]
fn deliberate_keyboard_opening_and_accessible_scrolling() {
    let mut host = open(Menu::Title, Mode::Light, "Save", LONG);
    for key in [Key::Enter, Key::Space] {
        host.key_press(key);
        host.run();
        assert!(host.get_by_label("Save").is_focused(), "blocked command");
    }
    host.key_press(Key::F1);
    host.run();
    assert_page(&host, "Save", LONG);
    host.get_by_role_and_label(Role::ScrollView, "Save")
        .scroll_down();
    host.run();
    let page = host.get_by_role_and_label(Role::ScrollView, "Save");
    assert!(
        page.accesskit_node()
            .data()
            .scroll_y()
            .is_some_and(|y| y > 0.0),
        "assistive scroll"
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label(CLOSE).is_focused(), "Tab to close");
    host.key_press(Key::Enter);
    host.run();
    assert!(host.get_by_label("Save").is_focused(), "keyboard return");
}
