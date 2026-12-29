//! Drag identity, regional focus and visibility in host-rendered tile trees.

#![cfg(feature = "tiles")]

use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, PointerButton, Rect, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_tiles::{Tile, Tree, UiResponse};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::tiles::{self, PanelLayout};
use flieder_egui::{Density, Motion, appearance};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Pane {
    Objects,
    Plan,
    Settings,
}

impl Pane {
    const fn title(self) -> &'static str {
        match self {
            Self::Objects => "Objekte",
            Self::Plan => "Gleisplan",
            Self::Settings => "Einstellungen",
        }
    }
}

struct Window {
    tree: Tree<Pane>,
    width: f32,
    bounds: Rect,
    dragged: Vec<Pane>,
}

fn draw(ui: &mut Ui, window: &mut Window) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::DarkContrast,
        Density::Touch,
        Motion::Reduced,
    );
    let status = ui.button("Status");
    let cycle = ui.input_mut(|input| {
        input.consume_key(Modifiers::SHIFT, Key::F6) || input.consume_key(Modifiers::NONE, Key::F6)
    });
    let panels = [Pane::Objects, Pane::Plan, Pane::Settings];
    let entries = panels.map(|pane| Item::tab(pane, pane.title()));
    let ids = panels.map(|pane| {
        (
            pane,
            window
                .tree
                .tiles
                .find_pane(&pane)
                .map(|id| id.egui_id(window.tree.id())),
        )
    });
    let mut selected = None;
    let layout = PanelLayout {
        minimum: 96.0,
        gap: 1.0,
        preview: ui.visuals().selection.stroke,
    };
    {
        let mut adapter = tiles::hosted(
            layout,
            |pane: &Pane| pane.title().into(),
            |ui, _, pane| {
                let bar = Bar::new(Id::unique("panels"), "Ansichten", &entries);
                if cycle {
                    if status.has_focus() {
                        bar.focus_item(ui, *pane);
                    } else {
                        status.request_focus();
                    }
                }
                ui.set_width(window.width);
                window.bounds = ui.available_rect_before_wrap();
                match bar.panel_tabs(ui, *pane) {
                    Some(Event::Select(key)) => selected = Some(key),
                    Some(Event::Drag(key)) => {
                        window.dragged.push(key);
                        if let Some((_, Some(id))) = ids.iter().find(|(owner, _)| *owner == key) {
                            ui.set_dragged_id(*id);
                        }
                    }
                    _ => {}
                }
                UiResponse::None
            },
        );
        window.tree.ui(&mut adapter, ui);
    }
    if let Some(key) = selected {
        window
            .tree
            .make_active(|_, tile| matches!(tile, Tile::Pane(current) if *current == key));
        ui.ctx().request_repaint();
    }
}

fn window(scale: f32) -> Harness<'static, Window> {
    Harness::builder()
        .with_size(egui::vec2(540.0, 340.0))
        .with_pixels_per_point(scale)
        .build_ui_state(
            draw,
            Window {
                tree: Tree::new_tabs(
                    Id::unique("host"),
                    vec![Pane::Objects, Pane::Plan, Pane::Settings],
                ),
                width: 440.0,
                bounds: Rect::NOTHING,
                dragged: Vec::new(),
            },
        )
}

#[test]
fn the_host_cycles_regions_and_the_bar_reveals_its_focused_panel_after_resize() {
    for scale in [1.25, 1.5, 1.75, 2.0] {
        let mut host = window(scale);
        host.get_by_label("Status").focus();
        host.run();
        host.key_press(Key::F6);
        host.run();
        assert!(
            host.get_by_label("Objekte").is_focused(),
            "window routes F6"
        );
        host.key_press(Key::End);
        host.run();
        let original = host.get_by_label("Einstellungen").accesskit_node().id();
        for width in [191.25, 190.5, 189.75, 144.75, 214.5, 440.0] {
            host.state_mut().width = width;
            host.run();
            let last = host.get_by_role_and_label(Role::Tab, "Einstellungen");
            assert!(last.is_focused(), "focused panel at {width} / {scale}");
            assert_eq!(last.accesskit_node().id(), original, "stable panel id");
            assert_eq!(
                last.accesskit_node().is_selected(),
                Some(true),
                "active panel"
            );
            let bounds = host.state().bounds;
            let rect = last.rect();
            assert!(
                bounds.expand(0.5 / scale).contains_rect(rect),
                "panel {rect:?} in {bounds:?} at {scale}"
            );
            assert!(host.try_run().is_ok(), "stable position");
        }
        host.key_press_modifiers(Modifiers::SHIFT, Key::F6);
        host.run();
        assert!(host.get_by_label("Status").is_focused(), "back to status");
    }
}

#[test]
fn the_host_can_start_dragging_an_inactive_panel_by_its_own_tile_id() {
    let mut host = window(1.5);
    let point = host.get_by_label("Gleisplan").rect().center();
    host.event(egui::Event::PointerMoved(point));
    host.event(egui::Event::PointerButton {
        pos: point,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    host.run();
    host.event(egui::Event::PointerMoved(point + egui::vec2(0.0, 36.0)));
    host.run();
    assert_eq!(host.state().dragged, [Pane::Plan], "one drag request");
    let tree = &host.state().tree;
    let expected = tree.tiles.find_pane(&Pane::Plan);
    assert!(
        expected.is_some() && tree.dragged_id(&host.ctx) == expected,
        "host maps key to tile"
    );
    assert_eq!(
        host.get_by_label("Objekte").accesskit_node().is_selected(),
        Some(true),
        "drag alone does not select"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.state().tree.dragged_id(&host.ctx).is_none(),
        "cancelled drag"
    );
}
