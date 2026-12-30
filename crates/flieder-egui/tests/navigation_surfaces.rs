//! Visible hierarchy of the application menu, workspace and panel tabs.

use egui::{Id, Key, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Item, MenuSpace};
use flieder_egui::{Density, Motion, appearance};

fn draw(ui: &mut Ui) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    let menu = [Item::command(1, "Öffnen")];
    let entries = [Item::submenu(2, "Datei", &menu)];
    let space = MenuSpace {
        available: ui.available_size(),
        fixed_height: 96.0,
        content_height: 48.0,
    };
    let _event = Bar::new(Id::unique("menu"), "Menü", &entries).responsive_menu_bar(ui, space);
    let first = Item::tab(3, "Planen");
    #[cfg(feature = "icons")]
    let first = first.icon(flieder_egui::icons::Icon::Settings);
    let workspace = [first, Item::tab(4, "Bauen")];
    let _event = Bar::new(Id::unique("work"), "Bereich", &workspace).tabs(ui, 3);
    let panels = [Item::tab(5, "Gleisplan"), Item::tab(6, "Ebenen")];
    let _response =
        Bar::new(Id::unique("local"), "Panel", &panels)
            .panel_tabs_with(ui, 5, 48.0, |ui| ui.button("…"));
}

#[test]
fn the_menu_has_no_idle_button_frames_and_opens_with_its_own_cue() {
    let mut host = Harness::new_ui(draw);
    let title = host.get_by_label("Datei").rect();
    let filled = |app: &Harness<'_, ()>| {
        app.output().shapes.iter().any(|clip| {
        matches!(&clip.shape, Shape::Rect(frame) if frame.rect == title && frame.fill.a() > 0)
    })
    };
    assert!(!filled(&host), "idle menu titles are unframed");
    host.key_press(Key::F10);
    host.run();
    assert!(
        host.get_by_label("Datei").is_focused(),
        "focus enters the bar"
    );
    host.key_press(Key::ArrowDown);
    host.run();
    assert!(
        filled(&host),
        "open title is still marked after focus enters menu"
    );
    assert!(host.get_by_label("Öffnen").is_focused(), "focus in menu");
}

#[test]
fn unillustrated_tabs_centre_the_title_without_reserving_an_icon_slot() {
    for mode in Mode::ALL {
        let host = Harness::builder()
            .with_pixels_per_point(1.5)
            .with_size([960.0, 160.0])
            .build_ui(|ui| {
                let _palette =
                    appearance::brand(ui.style_mut(), mode, Density::Comfortable, Motion::Reduced);
                let items = [
                    Item::tab(1, "Inventar"),
                    Item::tab(2, "Übersetzungen vergleichen").disabled(),
                ];
                let _event = Bar::new(Id::unique("titles"), "Bereiche", &items).tabs(ui, 1);
            });
        for label in ["Inventar", "Übersetzungen vergleichen"] {
            let tab = host.get_by_role_and_label(egui::accesskit::Role::Tab, label);
            let centre = tab.rect().center().x;
            assert!(
                host.output().shapes.iter().any(|clip| {
                    matches!(&clip.shape, Shape::Text(text)
                        if text.galley.text() == label
                            && (text.pos.x + text.galley.rect.center().x - centre).abs() <= 1.0)
                }),
                "centre {label} on the entire target in {mode:?}"
            );
        }
    }
}

#[test]
fn the_complete_workspace_width_includes_symbols_and_gaps() {
    for density in [Density::Compact, Density::Comfortable, Density::Touch] {
        let host = Harness::builder()
            .with_size([1080.0, 360.0])
            .build_ui_state(
                |ui, width: &mut f32| {
                    let _palette =
                        appearance::brand(ui.style_mut(), Mode::Dark, density, Motion::Reduced);
                    let first = Item::tab(1, "Planning");
                    #[cfg(feature = "icons")]
                    let first = first.icon(flieder_egui::icons::Icon::Search);
                    let items = [first, Item::tab(2, "Inventory"), Item::tab(3, "Operations")];
                    let bar = Bar::new(Id::unique("measured"), "Workspaces", &items);
                    *width = bar.tabs_width(ui, 2);
                    let _event = bar.tabs(ui, 2);
                },
                0.0,
            );
        let measured = host.state();
        let painted = host.get_by_label("Operations").rect().right()
            - host.get_by_label("Planning").rect().left();
        assert!(
            (measured - painted).abs() <= 1.0,
            "required {measured}, allocated {painted}"
        );
    }
}

#[test]
fn workspace_and_panel_marks_survive_focus() {
    let mut host = Harness::new_ui(draw);
    for (name, width, height) in [("Planen", 3.0_f32, 36.0), ("Gleisplan", 3.0, 32.0)] {
        host.get_by_label(name).focus();
        host.run();
        let tab = host.get_by_label(name);
        assert!(tab.is_focused(), "focus on {name}");
        let rect = tab.rect();
        assert!(rect.height() >= 48.0, "full touch target on {name}");
        let mut face = rect;
        face.min.y = rect.bottom() - height;
        assert_eq!(
            host.output().shapes.iter().any(|clip| {
                matches!(&clip.shape, Shape::Rect(frame) if frame.rect == face && frame.fill.a() > 0)
            }),
            name == "Gleisplan", "only local tabs have a filled face on {name}"
        );
        let palette = flieder_egui::design::Palette::default().workspace();
        let marker = if name == "Planen" {
            palette.nav_marker
        } else {
            palette.marker
        };
        let bottom = host.output().shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::LineSegment {points: [start, end], stroke}
                if (stroke.width - width).abs() < 0.1
                && width.mul_add(-0.5, face.bottom() - start.y).abs() < 0.5
                && stroke.color == appearance::colour(marker)
                && end.x - start.x > rect.width() * 0.5)
        });
        assert!(bottom, "visible bottom mark on {name}");
        #[cfg(feature = "icons")]
        if name == "Planen" {
            assert!(host.output().shapes.iter().any(|clip| {
                matches!(&clip.shape, Shape::Rect(frame) if frame.brush.is_some() && face.contains_rect(frame.rect))
            }), "tab icon alongside the title");
        }
    }
}

#[test]
fn the_space_above_each_caption_selects_the_tab() {
    use egui::{Modifiers, PointerButton};
    use egui_kittest::kittest::NodeT;
    use flieder_egui::navigation::Event;

    for density in [Density::Compact, Density::Comfortable, Density::Touch] {
        let mut host = Harness::builder()
            .with_pixels_per_point(1.25)
            .build_ui_state(
                |ui, selected: &mut (u8, u8)| {
                    let _palette =
                        appearance::brand(ui.style_mut(), Mode::Dark, density, Motion::Reduced);
                    let tasks = [Item::tab(1, "Planen"), Item::tab(2, "Bauen")];
                    let panels = [Item::tab(1, "Liste"), Item::tab(2, "Material")];
                    let workspace = Bar::new(Id::unique("tasks"), "Bereich", &tasks);
                    let panel = Bar::new(Id::unique("panel"), "Details", &panels);
                    if let Some(Event::Select(key)) = workspace.tabs(ui, selected.0) {
                        selected.0 = key;
                    }
                    if let Some(Event::Select(key)) = panel.panel_tabs(ui, selected.1) {
                        selected.1 = key;
                    }
                },
                (1, 1),
            );
        for name in ["Bauen", "Material"] {
            let rect = host.get_by_label(name).rect();
            assert!(rect.height() >= density.target(), "full hit area on {name}");
            let pos = rect.center_top() + egui::vec2(0.0, 1.0);
            host.event(egui::Event::PointerMoved(pos));
            for pressed in [true, false] {
                host.event(egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                host.run();
            }
            assert_eq!(
                host.get_by_label(name).accesskit_node().is_selected(),
                Some(true),
                "upper margin selects {name} at {density:?}"
            );
        }
    }
}

#[test]
fn tab_surfaces_grow_for_large_labels_and_personal_minima() {
    use flieder_egui::design::{ActionMetrics, ControlRole, Profile};
    use flieder_egui::{ControlLayout, ViewTheme};

    let profile = Profile::default().with_toolbar_metrics(ActionMetrics::new(42, 8, 4));
    for mode in Mode::ALL {
        let view = ViewTheme::from_profile(profile, mode, Motion::Reduced);
        for size in [14.0, 21.0, 28.0, 42.0] {
            let _host = Harness::new_ui(|ui| {
                view.scope(ui, Id::unique("profile"), |ui| {
                    ui.style_mut().override_font_id = Some(egui::FontId::proportional(size));
                    for role in [ControlRole::WorkspaceTab, ControlRole::PanelTab] {
                        let layout = ControlLayout::new(ui, role);
                        let target = egui::Rect::from_min_size(ui.cursor().min, layout.minimum);
                        let face = layout.surface(target);
                        let line = ui.fonts_mut(|fonts| fonts.row_height(&layout.font));
                        assert!(
                            face.height() >= 42.0
                                && face.height() + 0.1 >= line + 8.0
                                && target.contains_rect(face),
                            "personal height and padding at {size} for {role:?}"
                        );
                    }
                });
            });
        }
    }
}

#[cfg(feature = "tiles")]
#[test]
fn the_fixed_tile_tree_uses_the_local_tab_marker() {
    use egui_kittest::kittest::NodeT;
    use egui_tiles::Tree;
    use flieder_egui::tiles;
    let host = Harness::builder()
        .with_context_setup(|ctx| {
            ctx.all_styles_mut(|style| {
                let _palette =
                    appearance::brand(style, Mode::Dark, Density::Touch, Motion::Reduced);
            });
        })
        .build_ui(|ui| {
            let mut tree = Tree::new_tabs(Id::unique("areas"), vec!["Liste", "Details"]);
            let mut adapter = tiles::behaviour(
                |title: &&str| (*title).into(),
                |ui, _, title| {
                    ui.label(*title);
                },
            );
            tree.ui(&mut adapter, ui);
        });
    let tab = host.get_by_role_and_label(egui::accesskit::Role::Tab, "Liste");
    assert_eq!(
        tab.accesskit_node().is_selected(),
        Some(true),
        "selected local tab"
    );
    let rect = tab.rect();
    assert!(
        rect.height() >= 48.0,
        "tree respects the context touch target"
    );
    let edge = host.output().shapes.iter().find_map(|clip| {
        if let Shape::LineSegment {
            points: [start, end],
            stroke,
        } = &clip.shape
            && (stroke.width - 3.0).abs() < 0.1
            && stroke.color == appearance::colour(flieder_egui::design::Palette::default().accent)
            && rect.contains(*start)
            && rect.contains(*end)
        {
            return Some(stroke.width.mul_add(0.5, start.y - rect.bottom()));
        }
        None
    });
    assert!(
        edge.is_some_and(|offset| offset.abs() < 0.5),
        "panel bottom offset {edge:?} within {rect:?}"
    );
}

#[cfg(feature = "dock")]
#[test]
fn the_fixed_dock_preserves_selection_and_focus() {
    let mut style = egui::Style::default();
    let _palette = appearance::brand(&mut style, Mode::Dark, Density::Touch, Motion::Reduced);
    let dock = flieder_egui::dock::style(&style);
    assert!(
        !dock.tab.hline_below_active_tab_name,
        "unbroken active panel"
    );
    assert_eq!(
        dock.tab.focused.bg_fill, style.visuals.widgets.active.weak_bg_fill,
        "active panel colour"
    );
    assert_eq!(
        dock.tab.inactive.text_color,
        style.visuals.weak_text_color(),
        "secondary title"
    );
    assert_ne!(
        dock.tab.active_with_kb_focus.outline_color, dock.tab.active.bg_fill,
        "focus and selection"
    );
}

#[test]
fn changing_workspace_reveals_its_tab_without_moving_focus_out_of_the_editor() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            |ui, key: &mut u8| {
                let _palette =
                    appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
                let workspaces = [
                    Item::tab(1, "Planen"),
                    Item::tab(2, "Simulieren"),
                    Item::tab(3, "Bauen"),
                    Item::tab(4, "Verwalten"),
                    Item::tab(5, "Betreiben"),
                ];
                let _event = Bar::new(Id::unique("spaces"), "Bereiche", &workspaces).tabs(ui, *key);
                ui.button("Bearbeiten").on_hover_text("Bearbeiten");
            },
            1,
        );
    host.get_by_label("Bearbeiten").focus();
    host.run();
    *host.state_mut() = 5;
    host.run();
    assert!(
        host.get_by_label("Bearbeiten").is_focused(),
        "host control retains focus"
    );
    let last = host.get_by_label("Betreiben");
    assert!(last.rect().right() <= 400.0, "new selection revealed");
}

#[test]
fn the_hover_outline_survives_identical_system_fills() {
    let edge = egui::Color32::from_rgb(0x12, 0xCD, 0x34);
    let mut host = Harness::new_ui(|ui| {
        let _palette = appearance::brand(
            ui.style_mut(),
            Mode::DarkContrast,
            Density::Touch,
            Motion::Reduced,
        );
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.hovered.bg_fill = widgets.noninteractive.weak_bg_fill;
        widgets.hovered.bg_stroke.color = edge;
        let entries = [Item::command(1, "Datei")];
        let _event = Bar::new(Id::unique("menu"), "Menü", &entries).menu_bar(ui);
        let tabs = [Item::tab(2, "Plan"), Item::tab(3, "Bau")];
        let _event = Bar::new(Id::unique("work"), "Bereich", &tabs).tabs(ui, 2);
    });
    for name in ["Datei", "Plan", "Bau"] {
        host.get_by_label(name).hover();
        host.run();
        assert_eq!(
            host.output()
                .shapes
                .iter()
                .filter(|clip| {
                    matches!(&clip.shape, Shape::Rect(frame) if frame.stroke.color == edge)
                })
                .count(),
            1,
            "system edge on {name}"
        );
    }
}
#[test]
fn the_panel_action_stays_at_the_end_even_with_short_titles() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui(draw);
    host.run();
    let trailing = host.get_by_label("…");
    assert!(
        trailing.rect().left() > 700.0,
        "panel menu at trailing edge"
    );
    host.set_size(egui::vec2(181.0, 400.0));
    host.run();
    assert!(
        host.get_by_label("…").rect().right() <= 181.0,
        "panel menu remains reachable"
    );
}
