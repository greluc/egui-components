//! Public contracts for fixed and host-managed panel groups.

#![cfg(feature = "tiles")]

use egui::accesskit::Role;
use egui::{Color32, HighlightState, Id, Key, Stroke, Ui, WidgetText};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_tiles::{Behavior, Container, Tile, Tiles, Tree, UiResponse};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::tiles::{self, PanelLayout};
use flieder_egui::{Density, Motion, appearance};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Pane {
    List,
    Preview,
}

impl Pane {
    const fn title(self) -> &'static str {
        match self {
            Self::List => "Liste",
            Self::Preview => "Vorschau",
        }
    }

    fn show(self, ui: &mut Ui) -> Option<Event<Self>> {
        let items = [Self::List, Self::Preview].map(|key| Item::tab(key, key.title()));
        let event = Bar::new(Id::unique("views"), "Ansichten", &items).tabs(ui, self);
        ui.label(match self {
            Self::List => "Zeilen",
            Self::Preview => "Details",
        });
        event
    }
}

fn layout(ui: &Ui) -> PanelLayout {
    PanelLayout {
        minimum: 96.0,
        gap: ui.visuals().window_stroke.width,
        preview: ui.visuals().selection.stroke,
    }
}

fn panels(ui: &mut Ui, tree: &mut Tree<Pane>) {
    let mut event = None;
    {
        let mut panes = tiles::hosted(
            layout(ui),
            |pane: &Pane| pane.title().into(),
            |ui, _, pane| {
                event = pane.show(ui);
                UiResponse::None
            },
        );
        tree.ui(&mut panes, ui);
    }
    if let Some(Event::Select(next)) = event {
        tree.make_active(|_, tile| matches!(tile, Tile::Pane(p) if *p == next));
        ui.ctx().request_repaint();
    }
}

#[test]
fn the_host_owns_the_tab_order_and_selection() {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size(egui::vec2(320.0, 420.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(
                |ui, tree| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    panels(ui, tree);
                },
                Tree::new_tabs(Id::unique("layout"), vec![Pane::List, Pane::Preview]),
            );
        host.get_by_role_and_label(Role::Tab, "Liste").focus();
        host.run();
        host.key_press(Key::ArrowRight);
        host.run();
        let tab = host.get_by_role_and_label(Role::Tab, "Vorschau");
        assert!(tab.is_focused(), "host tab retains keyboard focus");
        assert_eq!(
            tab.accesskit_node().is_selected(),
            Some(true),
            "selection follows focus"
        );
        assert!(
            host.query_by_label("Details").is_some(),
            "selected pane is visible"
        );
        assert!(
            host.query_by_label("Zeilen").is_none(),
            "inactive pane stays hidden"
        );
    }
}

#[test]
fn the_host_can_delegate_resizing_to_the_tree_in_an_ultrawide_dock() {
    let mut tree = Tree::new_horizontal(Id::unique("split"), vec![Pane::Preview, Pane::List]);
    let mut host = Harness::builder()
        .with_size([3440.0, 960.0])
        .build_ui_state(
            |ui, panes: &mut [egui::Rect; 2]| {
                flieder_egui::workspace::dock_area(ui, Id::unique("place"), "Tools", |ui| {
                    let mut behaviour = tiles::resizable(
                        layout(ui),
                        |pane: &Pane| pane.title().into(),
                        |ui, _, pane| {
                            let [preview, list] = panes;
                            let slot = match pane {
                                Pane::Preview => preview,
                                Pane::List => list,
                            };
                            *slot = ui.available_rect_before_wrap();
                            ui.label(pane.title());
                            UiResponse::None
                        },
                    );
                    tree.ui(&mut behaviour, ui);
                });
            },
            [egui::Rect::NOTHING; 2],
        );
    host.run();
    let dock = host.get_by_role_and_label(Role::Group, "Tools").rect();
    let [left, right] = *host.state();
    assert_eq!(left.min, dock.min, "inspector may be on the left");
    assert_eq!(right.max, dock.max, "full available extent");
    let start = dock.center();
    host.event(egui::Event::PointerMoved(start));
    host.event(egui::Event::PointerButton {
        pos: start,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    host.run();
    let end = start - egui::vec2(160.0, 0.0);
    host.event(egui::Event::PointerMoved(end));
    host.run();
    host.event(egui::Event::PointerButton {
        pos: end,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    host.run();
    let [smaller, larger] = *host.state();
    assert!(
        smaller.width() < left.width() && larger.width() > right.width(),
        "split moved"
    );
    assert_eq!(larger.max, dock.max, "split preserves available extent");
}

#[test]
fn a_split_keeps_both_single_tab_groups_and_one_separator() {
    let mut tree = Tree::new_horizontal(Id::unique("split"), vec![Pane::List, Pane::Preview]);
    let _frame = Harness::new_ui(|ui| {
        let style = layout(ui);
        let mut panes = tiles::hosted(
            style,
            |pane: &Pane| pane.title().into(),
            |ui, _, pane| {
                ui.label(pane.title());
                UiResponse::None
            },
        );
        assert!(!panes.cycle_tabs_with_keyboard(), "host handles cycling");
        assert_eq!(
            panes.min_size().to_bits(),
            style.minimum.to_bits(),
            "host panel minimum"
        );
        assert_eq!(
            panes.gap_width(ui.style()).to_bits(),
            style.gap.to_bits(),
            "single shared gap"
        );
        assert_eq!(
            panes.tab_bar_height(ui.style()).to_bits(),
            0.0_f32.to_bits(),
            "no reserved tab strip"
        );
        assert_eq!(
            panes.resize_stroke(ui, Id::unique("line"), HighlightState::Hovered),
            Stroke::NONE,
            "only the host paints the separator"
        );
        tree.ui(&mut panes, ui);
        let mut groups = 0;
        for (&id, tile) in tree.tiles.iter() {
            if let Tile::Container(Container::Tabs(tabs)) = tile {
                groups += 1;
                assert!(!panes.is_tab_bar_visible(id, tabs), "host draws the header");
            }
            assert!(
                !panes.is_container_resizable(&tree.tiles, id),
                "host resizes panels"
            );
        }
        assert_eq!(groups, 2, "each panel keeps its own tab group");
    });
}

#[test]
fn hosted_drag_preserves_the_pane_id_and_only_outlines_local_targets() {
    let _frame = Harness::new_ui(|ui| {
        let mut tiles = Tiles::default();
        let id = tiles.insert_pane(Pane::Preview);
        let mut active = Pane::Preview;
        let mut style = layout(ui);
        for preview in [style.preview, Stroke::NONE] {
            style.preview = preview;
            let mut panes = tiles::hosted(
                style,
                |pane: &Pane| pane.title().into(),
                |_, dragged, pane| {
                    assert_eq!(dragged, id, "tree preserves drag identity");
                    assert_eq!(*pane, Pane::Preview, "host receives dragged pane");
                    UiResponse::DragStarted
                },
            );
            assert!(
                panes.is_tile_draggable(&tiles, id),
                "host can initiate drag"
            );
            assert_eq!(
                panes.pane_ui(ui, id, &mut active),
                UiResponse::DragStarted,
                "forward drag"
            );
            assert_eq!(
                panes.drag_preview_stroke(ui.visuals()),
                preview,
                "target outline"
            );
            assert_eq!(
                panes.drag_preview_color(ui.visuals()),
                Color32::TRANSPARENT,
                "clear target"
            );
            assert_eq!(
                panes.dragged_overlay_color(ui.visuals()),
                Color32::TRANSPARENT,
                "clear source"
            );
        }
    });
}

#[test]
fn fixed_panes_use_the_active_control_height_and_keep_native_cycling() {
    let _frame = Harness::new_ui(|ui| {
        let mut tree = Tree::new_tabs(Id::unique("fixed"), vec![Pane::List, Pane::Preview]);
        let mut panes = tiles::behaviour(
            |pane: &Pane| WidgetText::from(pane.title()),
            |ui, _, pane| {
                ui.label(pane.title());
            },
        );
        tree.ui(&mut panes, ui);
        assert!(
            panes.cycle_tabs_with_keyboard(),
            "keyboard cycling stays available"
        );
        assert_eq!(
            panes.tab_bar_height(ui.style()).to_bits(),
            ui.spacing().interact_size.y.to_bits(),
            "target size"
        );
        for tile in tree.active_tiles() {
            assert!(!panes.is_tile_draggable(&tree.tiles, tile), "fixed panes");
            assert!(
                !panes.is_container_resizable(&tree.tiles, tile),
                "fixed grid"
            );
        }
    });
}
