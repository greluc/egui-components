//! Content budgets and stable menu titles in small windows.

use egui::accesskit::Role;
use egui::{FontId, Id, Key, Modifiers, Rect, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, metrics};
use flieder_egui::navigation::{Bar, Event, Item, MenuSpace};
use flieder_egui::{Density, Motion, appearance};

const GERMAN: [&str; 6] = [
    "Datei",
    "Bearbeiten",
    "Gleis",
    "Zeichnung",
    "Ansicht",
    "Hilfe",
];
const ENGLISH: [&str; 6] = ["File", "Edit", "Track", "Drawing", "View", "Help"];
const GAP: f32 = 12.0;
const TARGET: f32 = 48.0;

struct Host {
    titles: &'static [&'static str],
    mode: Mode,
    scale: f32,
    width: f32,
    fixed: f32,
    work: Rect,
    actions: Vec<Event<&'static str>>,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), host.mode, Density::Touch, Motion::Reduced);
    ui.style_mut().override_font_id =
        Some(FontId::proportional(f32::from(metrics::BODY) * host.scale));
    let commands = [
        Item::command("guide", "Guide")
            .shortcut("F1")
            .access_key(Key::G),
        Item::command("about", "About"),
        Item::command("offline", "Offline").disabled(),
    ];
    let titles: Vec<_> = host
        .titles
        .iter()
        .map(|&title| {
            let item = Item::submenu(title, title, &commands);
            if title.starts_with('H') {
                item.access_key(Key::H)
            } else {
                item
            }
        })
        .collect();
    let space = MenuSpace {
        available: egui::vec2(host.width, ui.available_height()),
        fixed_height: host.fixed,
        content_height: TARGET,
    };
    if let Some(event) =
        Bar::new(Id::unique("titles"), "Commands", &titles).responsive_menu_bar(ui, space)
    {
        host.actions.push(event);
    }
    ui.add_space(host.fixed);
    egui::ScrollArea::vertical()
        .min_scrolled_height(0.0)
        .show(ui, |ui| {
            let response = ui.add_sized(egui::vec2(180.0, TARGET), egui::Button::new("Workspace"));
            host.work = response
                .rect
                .intersect(ui.clip_rect())
                .intersect(ui.ctx().content_rect());
            ui.add_space(400.0);
        });
}

fn window(titles: &'static [&'static str], mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            draw,
            Host {
                titles,
                mode,
                scale,
                width: 252.0,
                fixed: 136.0,
                work: Rect::NOTHING,
                actions: Vec::new(),
            },
        )
}

#[test]
fn short_windows_keep_one_row_and_a_whole_workspace_target() {
    for mode in Mode::ALL {
        for scale in [1.0, 1.5, 2.0, 3.0] {
            for titles in [&GERMAN, &ENGLISH] {
                let host = window(titles, mode, scale);
                let bar = host.get_by_role_and_label(Role::MenuBar, "Commands");
                let mut previous: Option<Rect> = None;
                for title in titles {
                    let rect = bar.get_by_role_and_label(Role::MenuItem, title).rect();
                    assert!(
                        rect.width() >= TARGET && rect.height() >= TARGET,
                        "{title} hit box"
                    );
                    if let Some(last) = previous {
                        assert!((rect.top() - last.top()).abs() < 0.1, "one row at {scale}");
                        assert!(rect.left() - last.right() >= GAP, "gap before {title}");
                    }
                    previous = Some(rect);
                }
                assert!(host.state().work.height() >= TARGET, "work area at {scale}");
            }
        }
    }
}

#[test]
fn keyboard_reveals_the_opener_and_keeps_its_identity_across_resize() {
    let mut host = window(&GERMAN, Mode::Dark, 1.0);
    host.get_by_label("Workspace").focus();
    host.run();
    host.key_press(Key::F10);
    host.run();
    assert!(host.get_by_label("Datei").is_focused(), "F10");
    host.key_press(Key::ArrowLeft);
    host.run();
    let last = host.get_by_role_and_label(Role::MenuItem, "Hilfe");
    let id = last.accesskit_node().id();
    assert!(
        last.is_focused() && last.rect().right() <= 261.0,
        "last title visible"
    );
    assert_eq!(
        last.accesskit_node().data().access_key(),
        Some("H"),
        "local access key"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    assert!(
        host.get_by_label("Datei").rect().left() >= 0.0,
        "first title visible again"
    );
    host.key_press(Key::H);
    host.run();
    let opener = host.get_by_role_and_label(Role::MenuItem, "Hilfe").rect();
    let popup = host.get_by_role_and_label(Role::Menu, "Hilfe");
    let entry = popup.get_by_label("Guide");
    assert!(entry.is_focused(), "child focus");
    assert!(
        opener.right() <= 261.0 && entry.rect().x_range().intersects(opener.x_range()),
        "visible anchor {opener:?} and popup {:?}",
        entry.rect()
    );
    assert_eq!(
        entry.accesskit_node().data().keyboard_shortcut(),
        Some("F1"),
        "shortcut"
    );
    host.key_press(Key::Escape);
    host.run();
    host.set_size(egui::vec2(400.0, 650.0));
    host.run();
    let last = host.get_by_role_and_label(Role::MenuItem, "Hilfe");
    assert!(
        last.is_focused() && last.rect().top() >= host.get_by_label("Datei").rect().bottom() + GAP,
        "wrapped focus"
    );
    host.set_size(egui::vec2(400.0, 300.0));
    host.state_mut().width = 180.25;
    host.run();
    let last = host.get_by_role_and_label(Role::MenuItem, "Hilfe");
    assert_eq!(last.accesskit_node().id(), id, "identity");
    assert!(
        last.is_focused() && last.rect().right() <= 189.0,
        "narrow focus"
    );
    host.key_press(Key::Enter);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().actions,
        [Event::Activate("guide")],
        "one action"
    );
    assert!(
        host.get_by_label("Workspace").is_focused(),
        "restore workspace"
    );
    assert!(host.try_run().is_ok(), "stable between inputs");
}

#[test]
fn alt_and_pointer_can_open_the_same_menu() {
    let mut host = window(&ENGLISH, Mode::Light, 1.0);
    host.key_press(Key::AltLeft);
    host.run();
    assert!(host.get_by_label("File").is_focused(), "Alt");
    host.key_press_modifiers(Modifiers::ALT, Key::H);
    host.run();
    host.get_by_label("Guide").click();
    host.run();
    host.get_by_role_and_label(Role::MenuItem, "Help").click();
    host.run();
    assert!(
        host.get_by_label("Guide").is_focused(),
        "pointer opens Help"
    );
    host.key_press(Key::G);
    host.run();
    assert_eq!(
        host.state().actions,
        [Event::Activate("guide"); 2],
        "mouse and mnemonic"
    );
}

#[test]
fn the_window_can_exchange_a_second_row_for_workspace_height() {
    for titles @ [first_title, .., last_title] in [&GERMAN, &ENGLISH] {
        let mut host = window(titles, Mode::DarkContrast, 1.5);
        host.state_mut().width = 400.0;
        host.run();
        let first = host.get_by_label(first_title).rect();
        let last = host.get_by_label(last_title).rect();
        assert!(
            (first.top() - last.top()).abs() < 0.1,
            "one row at 400 × 300"
        );
        assert!(host.state().work.height() >= TARGET, "complete work target");
        host.state_mut().fixed = 60.0;
        host.run();
        let last = host.get_by_label(last_title).rect();
        assert!(last.top() - first.bottom() >= GAP, "room for wrapping");
        assert!(
            host.state().work.height() >= TARGET,
            "complete work target after wrapping"
        );
    }
}

#[test]
fn the_open_menu_cycles_between_titles_and_skips_disabled_commands() {
    let mut host = window(&GERMAN, Mode::Dark, 1.0);
    for key in [Key::F10, Key::ArrowUp] {
        host.key_press(key);
        host.run();
    }
    for (title, action, next) in [
        ("Datei", "About", Key::ArrowLeft),
        ("Hilfe", "Guide", Key::ArrowRight),
        ("Datei", "Guide", Key::ArrowDown),
        ("Datei", "About", Key::ArrowUp),
        ("Datei", "Guide", Key::Escape),
    ] {
        let popup = host.get_by_role_and_label(Role::Menu, title);
        assert!(
            popup.get_by_label(action).is_focused(),
            "{title} opens at {action}"
        );
        let rect = host.get_by_role_and_label(Role::MenuItem, title).rect();
        assert!(rect.left() >= 0.0 && rect.right() <= 261.0, "title in view");
        host.key_press(next);
        host.run();
    }
    assert!(host.get_by_label("Datei").is_focused(), "back on title");
    assert!(host.state().actions.is_empty(), "arrows do not submit");
}

#[test]
fn hover_switches_the_open_menu_and_tab_returns_to_the_invoker() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        let mut host = window(&ENGLISH, Mode::Light, 1.0);
        host.get_by_label("Workspace").focus();
        host.run();
        for key in [Key::F10, Key::ArrowDown] {
            host.key_press(key);
            host.run();
        }
        let edit = host.get_by_role_and_label(Role::MenuItem, "Edit").rect();
        host.event(egui::Event::PointerMoved(edit.center()));
        host.run();
        assert!(
            host.get_by_role_and_label(Role::Menu, "Edit")
                .get_by_label("Guide")
                .is_focused(),
            "switch by pointer"
        );
        host.key_press_modifiers(modifiers, Key::Tab);
        host.run();
        assert!(
            host.query_by_role(Role::Menu).is_none() && host.get_by_label("Workspace").is_focused(),
            "restored focus"
        );
    }
}

fn touch(host: &mut Harness<'_, Host>, pos: egui::Pos2, phase: egui::TouchPhase) {
    use egui::{PointerButton, TouchDeviceId, TouchId, TouchPhase};
    host.event(egui::Event::Touch {
        device_id: TouchDeviceId(1),
        id: TouchId(1),
        phase,
        pos,
        force: None,
    });
    host.event(egui::Event::PointerMoved(pos));
    if phase != TouchPhase::Move {
        host.event(egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: phase == TouchPhase::Start,
            modifiers: Modifiers::NONE,
        });
    }
    host.step();
}

#[test]
fn a_touch_drag_scrolls_titles_without_activating_a_command() {
    use egui::TouchPhase;
    let mut host = window(
        &["Datei", "Bearbeiten", "Ansicht", "Hilfe"],
        Mode::LightContrast,
        2.0,
    );
    host.state_mut().width = 190.0;
    host.run();
    let first = host.get_by_label("Datei").rect();
    for (phase, x) in [
        (TouchPhase::Start, 175.0),
        (TouchPhase::Move, 135.0),
        (TouchPhase::Move, 30.0),
        (TouchPhase::End, 30.0),
    ] {
        touch(&mut host, egui::pos2(x, first.center().y), phase);
    }
    assert!(
        host.get_by_label("Datei").rect().left() < first.left(),
        "titles scrolled"
    );
    assert!(
        host.query_by_role(Role::Menu).is_none() && host.state().actions.is_empty(),
        "drag only"
    );

    let mut tap = window(&["File", "Edit", "View", "Help"], Mode::Dark, 2.0);
    let pos = tap.get_by_label("File").rect().center();
    touch(&mut tap, pos, TouchPhase::Start);
    touch(&mut tap, pos, TouchPhase::End);
    tap.run();
    assert!(
        tap.get_by_role_and_label(Role::Menu, "File")
            .get_by_label("Guide")
            .is_focused(),
        "tap opens title"
    );
}

#[test]
fn accesskit_focus_and_an_open_menu_follow_the_title_when_the_window_shrinks() {
    let mut host = window(&GERMAN, Mode::DarkContrast, 3.0);
    host.set_size(egui::vec2(900.0, 780.0));
    host.state_mut().width = 842.0;
    host.run();
    host.get_by_role_and_label(Role::MenuItem, "Hilfe").focus();
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.set_size(egui::vec2(400.0, 300.0));
    host.state_mut().width = 222.25;
    host.run();
    let opener = host.get_by_role_and_label(Role::MenuItem, "Hilfe");
    let entry = host.get_by_role_and_label(Role::MenuItem, "Guide");
    assert!(entry.is_focused(), "open menu survived resize");
    assert!(
        opener.rect().right() <= 231.0
            && entry.rect().x_range().intersects(opener.rect().x_range()),
        "menu follows its visible title"
    );
    assert!(host.try_run().is_ok(), "no scroll loop");
    host.key_press(Key::Escape);
    host.run();
    host.get_by_label("Datei").focus();
    host.run();
    let file = host.get_by_label("Datei");
    assert!(
        file.is_focused() && file.rect().left() >= 0.0,
        "AccessKit focus reveals the first title"
    );
    assert!(host.output().shapes.iter().any(|clip| {
        matches!(&clip.shape, egui::Shape::Text(text) if text.galley.text() == "Datei" && !text.galley.elided && text.galley.rows.len() == 1)
    }), "full caption at triple text size");
}
