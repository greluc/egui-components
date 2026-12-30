//! Priority, identity and command routing across toolbar reflow.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item, Priority};
use flieder_egui::responsive::Toolbar;
use flieder_egui::{Density, Motion, appearance};

struct Host {
    width: f32,
    mode: Mode,
    events: Vec<Event<u8>>,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), host.mode, Density::Touch, Motion::Reduced);
    ui.set_width(host.width);
    let commands = [
        Item::command(1, "Importieren").shortcut("Ctrl+I"),
        Item::command(2, "Neu").priority(Priority::Primary),
        Item::command(3, "Entfernen").priority(Priority::Destructive),
        Item::command(4, "Export").priority(Priority::Occasional),
        Item::command(5, "Veröffentlichen").disabled_with_tooltip("Schreibgeschützt"),
    ];
    let mut bar = Toolbar::new(ui, Id::unique("strip"));
    let items = Bar::new(Id::unique("commands"), "Dateien", &commands)
        .focus_disabled()
        .reason_actions("Erklärung", "Schließen");
    if let Some(event) = bar.commands(items, "Weitere Befehle") {
        host.events.push(event);
    }
    let layout = bar.finish();
    assert!(
        layout.bounds.width() <= host.width + 0.5,
        "commands fit the bar"
    );
    assert_eq!(layout.rows, 1, "commands occupy one row");
    assert!(
        layout.bounds.height() <= 49.0,
        "single touch row {:?}",
        layout.bounds
    );
}

fn app(mode: Mode) -> Harness<'static, Host> {
    Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            draw,
            Host {
                width: 720.0,
                mode,
                events: Vec::new(),
            },
        )
}

#[test]
fn promotion_and_demotion_preserve_shortcut_focus_and_identity() {
    for mode in Mode::ALL {
        let mut host = app(mode);
        let import = host.get_by_role_and_label(Role::Button, "Importieren");
        let id = import.accesskit_node().id();
        import.focus();
        host.run();
        host.state_mut().width = 148.0;
        host.run();
        let more = host.get_by_role_and_label(Role::Button, "Weitere Befehle");
        assert!(more.is_focused(), "focus follows the demoted command");
        assert!(more.rect().width() >= 48.0, "touch target");
        let add = host.get_by_role_and_label(Role::Button, "Neu");
        assert!(
            more.rect().left() - add.rect().right() >= 12.0,
            "touch clearance"
        );
        host.key_press(Key::Enter);
        host.run();
        let item = host.get_by_role_and_label(Role::MenuItem, "Importieren");
        assert_eq!(item.accesskit_node().id(), id, "command identity");
        assert!(item.is_focused(), "original command in the popup");
        assert_eq!(
            item.accesskit_node().data().keyboard_shortcut(),
            Some("Ctrl+I"),
            "shortcut"
        );
        host.state_mut().width = 720.0;
        host.run();
        assert!(
            host.get_by_label("Importieren").is_focused(),
            "same command on promotion"
        );
        assert!(host.state().events.is_empty(), "reflow has no side effects");
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().events,
            [Event::Activate(1)],
            "single activation"
        );
    }
}

#[test]
fn the_actions_menu_preserves_confirmation_and_disabled_reasons() {
    let mut host = app(Mode::Dark);
    assert!(
        host.query_by_label("Entfernen").is_none(),
        "destructive action is tucked away"
    );
    host.key_press(Key::F6);
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    host.key_press(Key::Home);
    host.run();
    assert!(
        host.get_by_label("Importieren").is_focused(),
        "first toolbar command"
    );
    host.key_press(Key::End);
    host.run();
    assert!(
        host.get_by_label("Weitere Befehle").is_focused(),
        "end of toolbar"
    );
    host.key_press(Key::ArrowDown);
    host.run();
    let menu = host.get_by_role_and_label(Role::Menu, "Weitere Befehle");
    let disabled = menu.get_by_label("Veröffentlichen");
    assert_eq!(
        disabled.accesskit_node().data().description(),
        Some("Schreibgeschützt"),
        "reason"
    );
    assert!(
        menu.get_by_label("Export").rect().height() >= 48.0,
        "touch target"
    );
    menu.get_by_label("Entfernen").click();
    host.run();
    assert_eq!(
        host.state().events,
        [Event::RequestConfirmation(3)],
        "request only"
    );
    assert!(
        host.get_by_label("Weitere Befehle").is_focused(),
        "focus returned to opener"
    );
}
#[test]
fn the_trigger_hands_focus_to_the_expanded_commands_after_escape() {
    let mut host = Harness::new_ui_state(
        |ui, width| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            ui.set_width(*width);
            let entries = [Item::command(1, "Import"), Item::command(2, "Export")];
            let mut toolbar = Toolbar::new(ui, Id::unique("tools"));
            let _event = toolbar.commands(
                Bar::new(Id::unique("actions"), "Files", &entries),
                "Actions",
            );
            let _layout = toolbar.finish();
        },
        52.0_f32,
    );
    host.get_by_label("Actions").click_accesskit();
    host.run();
    host.key_press(Key::End);
    host.run();
    assert!(host.get_by_label("Export").is_focused(), "last menu entry");
    host.key_press(Key::Escape);
    host.run();
    assert!(host.get_by_label("Actions").is_focused(), "back on opener");
    *host.state_mut() = 520.0;
    host.run();
    assert!(
        host.get_by_label("Export").is_focused(),
        "opener gone, last command restored"
    );
}

#[test]
fn one_primary_action_and_a_search_group_share_the_row() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui(|ui| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            let entries = [
                Item::command(1, "New").priority(Priority::Primary),
                Item::command(2, "Import").priority(Priority::Primary),
                Item::command(3, "Remove").priority(Priority::Destructive),
            ];
            let mut toolbar = Toolbar::new(ui, Id::unique("tools"));
            toolbar.group(Id::unique("search"), 300.0, |ui| {
                let mut query = String::new();
                let _event = flieder_egui::Field::search_with_results(
                    ui,
                    Id::unique("query"),
                    "Search",
                    &mut query,
                    "Clear",
                    "10 items",
                );
            });
            let _event = toolbar.commands(
                Bar::new(Id::unique("actions"), "Files", &entries),
                "Actions",
            );
            let layout = toolbar.finish();
            assert_eq!(layout.rows, 1, "search stays on the same row");
        });
    host.run();
    let first = host.get_by_label("New").rect();
    let second = host.get_by_label("Import").rect();
    assert!(
        host.get_by_role(Role::SearchInput).rect().right() + 12.0 <= first.left(),
        "separate groups"
    );
    let primary = appearance::colour(flieder_egui::design::Palette::brand(Mode::Dark).accent_fill);
    let primary_at = |rect: egui::Rect| {
        host.output().shapes.iter().any(|entry| {
        matches!(&entry.shape,egui::Shape::Rect(frame) if frame.rect == rect && frame.fill == primary)
    })
    };
    assert!(
        primary_at(first) && !primary_at(second),
        "only the first primary uses the accent"
    );
    assert!(
        host.get_by_label("Actions").rect().right() > 770.0,
        "actions at trailing edge"
    );
}

#[test]
fn keyboard_help_stays_scrollable_on_a_disabled_overflow_command() {
    let reason = "The object is locked until the editor saves the current selection.\n".repeat(18);
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            |ui, fired: &mut Vec<Event<u8>>| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::DarkContrast,
                    Density::Touch,
                    Motion::Reduced,
                );
                ui.style_mut().override_font_id = Some(egui::FontId::proportional(
                    3.0 * f32::from(flieder_egui::design::metrics::BODY),
                ));
                let items = [Item::command(1, "Undo").disabled_with_tooltip(&reason)];
                let entries = Bar::new(Id::unique("actions"), "Editor", &items)
                    .focus_disabled()
                    .reason_actions("Details", "Close");
                let mut toolbar = Toolbar::new(ui, Id::unique("tools"));
                if let Some(event) = toolbar.commands(entries, "Actions") {
                    fired.push(event);
                }
                let _layout = toolbar.finish();
            },
            Vec::new(),
        );
    host.get_by_label("Actions").click_accesskit();
    host.run();
    assert!(
        host.get_by_label("Undo").is_focused(),
        "locked command is discoverable"
    );
    host.key_press(Key::Enter);
    host.run();
    assert!(host.state().is_empty(), "disabled command cannot fire");
    host.key_press(Key::F1);
    host.run();
    host.key_press(Key::End);
    host.run();
    let page = host.get_by_role_and_label(Role::ScrollView, "Undo");
    let scroll = page.accesskit_node().data();
    assert!(
        scroll.scroll_y_max().is_some_and(|y| y > 0.0),
        "independent help scrolling"
    );
    assert_eq!(
        scroll.scroll_y(),
        scroll.scroll_y_max(),
        "last line visible"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_label("Undo").is_focused(),
        "focus returned to disabled entry"
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.query_by_role(Role::Menu).is_none(),
        "tab closes the menu"
    );
    assert!(
        host.get_by_label("Actions").is_focused(),
        "focus returned to trigger"
    );
}

#[test]
fn the_host_profile_supplies_primary_colours_and_toolbar_dimensions() {
    use flieder_egui::ViewTheme;
    use flieder_egui::design::{ActionMetrics, Profile, Rgb};

    let profile = Profile::new(Rgb::SKY, Density::Comfortable)
        .with_toolbar_metrics(ActionMetrics::new(54, 24, 8));
    let theme = ViewTheme::from_profile(profile, Mode::Dark, Motion::Reduced);
    let host = Harness::new_ui(|ui| {
        theme.scope(ui, Id::unique("profile"), |ui| {
            let commands = [Item::command(1, "Save configuration").priority(Priority::Primary)];
            let mut toolbar = Toolbar::new(ui, Id::unique("panel"));
            let _event = toolbar.commands(
                Bar::new(Id::unique("commands"), "Settings", &commands),
                "Actions",
            );
            let _layout = toolbar.finish();
        });
    });
    let target = host.get_by_label("Save configuration").rect();
    assert!(target.height() >= 54.0, "host minimum height");
    assert!(
        host.output().shapes.iter().any(|entry| {
            matches!(&entry.shape,egui::Shape::Rect(frame)
            if frame.rect == target && frame.fill == appearance::colour(theme.palette.accent_fill))
        }),
        "personal primary colour"
    );
    assert!(host.output().shapes.iter().any(|entry| {
        matches!(&entry.shape, egui::Shape::Text(text)
            if text.galley.text() == "Save configuration" && target.width() >= text.galley.size().x + 48.0)
    }), "host padding on both sides");
}

#[cfg(feature = "icons")]
#[test]
fn the_toolbar_pairs_icons_with_titles_and_keeps_selection_before_the_trailing_group() {
    use egui::Shape;
    use flieder_egui::design::Palette;
    use flieder_egui::icons::Icon;

    let host = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui(|ui| {
            let _palette =
                appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
            let entries = [
                Item::check(1, "Select", true).icon(Icon::Select),
                Item::command(2, "Track").icon(Icon::Add),
                Item::command(3, "Export")
                    .priority(Priority::Primary)
                    .icon(Icon::Export)
                    .group_start(),
            ];
            let mut toolbar = Toolbar::new(ui, Id::unique("tools"));
            let _event = toolbar.commands(
                Bar::new(Id::unique("commands"), "Tools", &entries),
                "Actions",
            );
            let _layout = toolbar.finish();
        });
    let selected = host.get_by_label("Select");
    assert_eq!(
        selected.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "selection"
    );
    assert!(
        selected.rect().left() < 32.0,
        "selection tool on the leading edge"
    );
    let last = host.get_by_label("Export");
    assert!(last.rect().right() > 770.0, "separate trailing group");
    let shapes = &host.output().shapes;
    let palette = Palette::brand(Mode::Dark);
    for (item, colour) in [(selected, palette.selection), (last, palette.accent_fill)] {
        let rect = item.rect();
        assert!(shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Rect(frame) if frame.rect == rect && frame.fill == appearance::colour(colour))
        }), "surface");
        assert!(shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Rect(frame) if frame.brush.is_some() && rect.contains_rect(frame.rect))
        }), "visible icon");
        assert!(shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Text(text) if rect.contains(text.pos) && !text.galley.text().is_empty())
        }), "visible title");
    }
}

#[test]
fn primary_checks_and_radios_indicate_selection_visually_and_in_accesskit() {
    use egui::Shape;
    use flieder_egui::design::metrics;

    for selected in [false, true] {
        for item in [
            Item::check(1, "Snap", selected),
            Item::radio(2, "Move", selected),
        ] {
            let item = item.priority(Priority::Primary);
            let host = Harness::new_ui(|ui| {
                let _palette =
                    appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
                let items = [item];
                let mut toolbar = Toolbar::new(ui, Id::unique("tools"));
                let _event =
                    toolbar.commands(Bar::new(Id::unique("bar"), "Tools", &items), "Actions");
                let _layout = toolbar.finish();
            });
            let button = host.get_by_role(Role::Button);
            assert_eq!(
                button.accesskit_node().toggled(),
                Some(selected.into()),
                "accessible state of {item:?}"
            );
            let rect = button.rect();
            let marked = host.output().shapes.iter().any(|entry| {
                matches!(&entry.shape, Shape::LineSegment {points: [start, end], stroke}
                    if rect.contains(*start) && rect.contains(*end)
                        && start.y > rect.center().y
                        && stroke.width >= f32::from(metrics::SELECTION_WIDTH))
            });
            assert_eq!(marked, selected, "visible selection of {item:?}");
        }
    }
}

#[test]
fn personal_primary_toolbar_actions_keep_their_ink_and_show_hover_and_press() {
    use egui::{Modifiers, PointerButton, Shape};
    use flieder_egui::ViewTheme;
    use flieder_egui::design::{Palette, Rgb};

    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::TEAL);
        let theme = ViewTheme::new(palette, Density::Touch, Motion::Reduced);
        let mut host = Harness::new_ui(|ui| {
            theme.scope(ui, Id::unique("profile"), |ui| {
                let items = [Item::command(1, "Save").priority(Priority::Primary)];
                let mut toolbar = Toolbar::new(ui, Id::unique("tools"));
                let _event =
                    toolbar.commands(Bar::new(Id::unique("bar"), "Tools", &items), "Actions");
                let _layout = toolbar.finish();
            });
        });
        let target = host.get_by_label("Save").rect();
        let ink = appearance::colour(palette.on_accent);
        let check = |host: &Harness<'_, ()>, width: Option<f32>| {
            let shapes = &host.output().shapes;
            assert!(shapes.iter().any(|entry| matches!(&entry.shape,
                Shape::Rect(frame) if frame.rect == target && frame.fill == appearance::colour(palette.accent_fill)
            )), "personal surface {mode:?}");
            let inset = shapes.iter().find_map(|entry| {
                let Shape::Rect(frame) = &entry.shape else {
                    return None;
                };
                (frame.rect == target.shrink(2.0) && frame.stroke.color == ink)
                    .then_some(frame.stroke.width)
            });
            assert_eq!(inset, width, "personal feedback {mode:?}");
        };
        check(&host, None);
        host.get_by_label("Save").hover();
        host.run();
        check(&host, Some(1.0));
        host.event(egui::Event::PointerButton {
            pos: target.center(),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        host.run();
        check(&host, Some(2.0));
    }
}
