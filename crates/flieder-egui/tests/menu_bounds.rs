//! The named menu exposes the visible popup independently of its scroll content.
use egui::{Id, Rect, accesskit::Role, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use flieder_egui::{
    Density,
    collections::MenuPlace,
    navigation::{Bar, ContextMenuOutcome, Item},
};

#[test]
fn context_bounds_follow_the_anchor_and_window() {
    for place in [
        MenuPlace::Pointer(pos2(80.0, 80.0)),
        MenuPlace::Keyboard(Rect::from_min_size(pos2(50.0, 50.0), vec2(80.0, 30.0))),
        MenuPlace::Pointer(pos2(999.0, 999.0)),
    ] {
        let mut request = Some(place);
        let mut host = Harness::builder()
            .with_size(vec2(1000.0, 1000.0))
            .build_ui(move |ui| {
                let opener = ui.button("Selection");
                let items = [
                    Item::command(1, "Unavailable")
                        .disabled_with_tooltip("Choose a destination first."),
                    Item::command(2, "Next"),
                ];
                let bar = Bar::new(Id::unique("actions"), "Actions", &items)
                    .focus_disabled()
                    .without_pointer_preselection();
                assert_eq!(
                    bar.context_menu_for(ui, &opener, request.take()),
                    ContextMenuOutcome::Open,
                    "menu open"
                );
            });
        host.run();
        let menu = host.get_by_role_and_label(Role::Menu, "Actions");
        let rect = menu.rect();
        assert!(
            rect.is_positive()
                && Rect::from_min_size(egui::Pos2::ZERO, vec2(1000.0, 1000.0))
                    .expand(1.0)
                    .contains_rect(rect),
            "visible {rect:?}"
        );
        assert!(
            rect.distance_to_pos(place.anchor()) < 16.0,
            "near {place:?} {rect:?}"
        );
        for label in ["Unavailable", "Next"] {
            let item = menu.get_by_role_and_label(Role::MenuItem, label);
            assert!(rect.contains_rect(item.rect()), "{label}");
            if matches!(place, MenuPlace::Pointer(_)) {
                assert!(!item.is_focused(), "no preselection");
            }
        }
    }
}

fn anchored(width: f32, height: f32, items: usize) -> Harness<'static> {
    let mut request = Some(MenuPlace::Pointer(pos2(120.0, 60.0)));
    Harness::builder()
        .with_size(vec2(width, height))
        .build_ui(move |ui| {
            ui.spacing_mut().menu_width = 396.0;
            let opener = ui.button("Selection");
            let entries: Vec<_> = (0..items).map(|key| Item::command(key, "Entry")).collect();
            let bar = Bar::new(Id::unique("actions"), "Actions", &entries);
            assert_eq!(
                bar.context_menu_for(ui, &opener, request.take()),
                ContextMenuOutcome::Open,
                "menu open"
            );
        })
}
#[test]
fn narrow_windows_keep_the_start_near_the_pointer() {
    let mut host = anchored(480.0, 360.0, 3);
    host.run();
    let rect = host.get_by_role(Role::Menu).rect();
    assert!(
        rect.left_top().distance(pos2(120.0, 60.0)) < 16.0,
        "start {rect:?}"
    );
}
#[test]
fn the_viewport_limits_scroll_height() {
    for (height, whole) in [(1000.0, true), (400.0, false)] {
        let mut host = anchored(1000.0, height, 16);
        host.run();
        let menu = host.get_by_role(Role::Menu);
        let rect = menu.rect();
        let visible = menu
            .get_all_by_role(Role::MenuItem)
            .all(|item| rect.contains_rect(item.rect()));
        assert_eq!(visible, whole, "{height} {rect:?}");
    }
}

#[test]
fn title_activation_reports_expansion_and_menu_bounds() {
    let mut host = Harness::builder().build_ui(|ui| {
        let commands = [
            Item::command(1, "Save").disabled_with_tooltip("Choose a destination first."),
            Item::command(2, "Next"),
        ];
        let titles = [Item::submenu(0, "File", &commands)];
        assert_eq!(
            Bar::new(Id::unique("bar"), "Commands", &titles)
                .focus_disabled()
                .without_pointer_preselection()
                .menu_bar(ui),
            None,
            "no dispatch"
        );
    });
    for expanded in [true, false] {
        host.get_by_role_and_label(Role::MenuItem, "File")
            .click_accesskit();
        host.run();
        assert_eq!(
            host.get_by_role_and_label(Role::MenuItem, "File")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(expanded),
            "expanded"
        );
        assert_eq!(
            host.query_by_role(Role::Menu).is_some(),
            expanded,
            "visibility"
        );
        if expanded {
            let bounds = host.get_by_role(Role::Menu).rect();
            assert!(
                bounds.contains_rect(host.get_by_label("Next").rect()),
                "neighbour"
            );
        }
    }
}

#[test]
fn short_commands_do_not_inherit_the_popup_width() {
    for size in [Density::Compact, Density::Comfortable, Density::Touch] {
        let mut request = Some(MenuPlace::Pointer(pos2(40.0, 40.0)));
        let mut host = Harness::builder()
            .with_size(vec2(800.0, 600.0))
            .build_ui(move |ui| {
                ui.spacing_mut().interact_size = egui::Vec2::splat(size.target());
                ui.spacing_mut().menu_width = 400.0;
                let opener = ui.button("Selection");
                let entries = [Item::command(1, "Copy"), Item::command(2, "Paste")];
                let bar = Bar::new(Id::unique("actions"), "Actions", &entries);
                let _event = bar.context_menu_for(ui, &opener, request.take());
            });
        host.run();
        let menu = host.get_by_role(Role::Menu);
        let copy = menu.get_by_label("Copy").rect();
        let paste = menu.get_by_label("Paste").rect();
        assert!(
            menu.rect().width() < 160.0,
            "content width {:?}",
            menu.rect()
        );
        assert!(
            copy.height() >= size.target() && copy.width() >= size.target(),
            "hit area {copy:?}"
        );
        assert!(
            (0.0..=4.0).contains(&(paste.top() - copy.bottom())),
            "spacing {copy:?} {paste:?}"
        );
    }
}

fn overflowing_menu(preselect: bool, scale: f32) -> Harness<'static, Vec<u8>> {
    let mut at = Some(MenuPlace::Pointer(pos2(319.0, 239.0)));
    let mut host = Harness::builder()
        .with_max_steps(12)
        .with_pixels_per_point(scale)
        .with_size(vec2(320.0, 240.0))
        .build_ui_state(
            move |ui, chosen: &mut Vec<u8>| {
                let opener = ui.button("Selection");
                let entries: Vec<_> = (0..30)
                    .map(|key| {
                        Item::command(
                            key,
                            match key {
                                0 => "First",
                                29 => "Last",
                                _ => "Other",
                            },
                        )
                    })
                    .collect();
                let bar = Bar::new(Id::unique("actions"), "Actions", &entries);
                let bar = if preselect {
                    bar
                } else {
                    bar.without_pointer_preselection()
                };
                if let ContextMenuOutcome::Chosen(flieder_egui::navigation::Event::Activate(
                    command,
                )) = bar.context_menu_for(ui, &opener, at.take())
                {
                    chosen.push(command);
                }
            },
            Vec::new(),
        );
    host.run();
    host
}

#[test]
fn scrolling_at_the_window_edge_reaches_the_last_command() {
    for (keyboard, preselect, scale) in [
        (false, false, 1.0),
        (false, true, 1.0),
        (true, false, 1.0),
        (true, true, 1.0),
        (false, true, 1.5),
        (true, true, 1.5),
    ] {
        let mut host = overflowing_menu(preselect, scale);
        let bounds = host.get_by_role(Role::Menu).rect();
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 240.0));
        assert!(screen.contains_rect(bounds), "menu off screen {bounds:?}");
        assert!(
            bounds.contains_rect(host.get_by_label("First").rect()),
            "first command"
        );
        assert!(
            !bounds.intersects(host.get_by_label("Last").rect()),
            "overflow"
        );
        if keyboard {
            host.key_press(egui::Key::ArrowDown);
            host.run();
            host.key_press(egui::Key::End);
        } else {
            host.event(egui::Event::PointerMoved(bounds.center()));
            host.run();
            host.event(egui::Event::MouseWheel {
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -2000.0),
                modifiers: egui::Modifiers::NONE,
            });
        }
        host.run();
        assert_eq!(
            host.get_by_role(Role::Menu).rect(),
            bounds,
            "stationary frame"
        );
        let last = host.get_by_label("Last");
        assert!(
            bounds.contains_rect(last.rect()),
            "last {:?} within {bounds:?} keyboard={keyboard}",
            last.rect()
        );
        if keyboard {
            assert!(last.is_focused(), "last focused");
            host.key_press(egui::Key::Enter);
        } else {
            last.click();
        }
        host.run();
        assert_eq!(host.state(), &[29], "exactly one activation");
    }
}

#[test]
fn the_scroll_area_can_shrink_to_one_command() {
    let mut host = anchored(240.0, 64.0, 10);
    host.run();
    let menu = host.get_by_role(Role::Menu).rect();
    let first = host.get_all_by_role(Role::MenuItem).next();
    assert!(
        first.is_some_and(|item| menu.contains_rect(item.rect())),
        "first item in {menu:?}"
    );
    host.key_press(egui::Key::End);
    host.run();
    let last = host.get_all_by_role(Role::MenuItem).last();
    assert!(
        last.is_some_and(|item| menu.contains_rect(item.rect())),
        "last item in {menu:?}"
    );
}
