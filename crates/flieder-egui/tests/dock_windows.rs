//! Keyboard relocation of a host-owned panel across viewports.

#![cfg(feature = "tiles")]

use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, Ui, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_tiles::{Container, Tile, Tree, UiResponse};
use flieder_egui::collections::{Collection, Column, DataError, Selection, State};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::tiles::{self, PanelLayout};
use flieder_egui::{Density, Motion, appearance, workspace};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Pane {
    Document,
    History,
    Inspector,
}

impl Pane {
    const fn title(self) -> &'static str {
        match self {
            Self::Document => "Document",
            Self::History => "History",
            Self::Inspector => "Inspector",
        }
    }
}

struct Host {
    main: Tree<Pane>,
    tools: Tree<Pane>,
    restore: Option<Id>,
    rows: State<u8>,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::Dark,
        Density::Comfortable,
        Motion::Reduced,
    );
    let viewport = ui.ctx().viewport_id();
    let (tree, other) = if viewport == ViewportId::ROOT {
        (&mut host.main, &mut host.tools)
    } else {
        (&mut host.tools, &mut host.main)
    };
    assert_eq!(
        tree.id(),
        viewport.0.with("tree"),
        "tree owned by this viewport"
    );
    let status = ui.button("Status");
    let cycle = ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F6));
    let restore = host
        .restore
        .take_if(|target| *target == tree.id())
        .is_some();
    let id = tree.id().with("dock");
    let command = workspace::dock_area(ui, id, "Panels", |ui| {
        let focus = restore || (cycle && status.has_focus());
        if cycle && !focus {
            status.request_focus();
        }
        panels(ui, tree, focus, &mut host.rows)
    });
    if let Some(Event::Select(next)) = command {
        tree.make_active(|_, tile| matches!(tile, Tile::Pane(current) if *current == next));
        ui.ctx().request_repaint();
    }
    if ui.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::D)) {
        host.restore = move_inspector(tree, other);
        ui.ctx().request_repaint();
    }
}

fn move_inspector(source: &mut Tree<Pane>, target: &mut Tree<Pane>) -> Option<Id> {
    let inspector = source.tiles.find_pane(&Pane::Inspector)?;
    if !source.active_tiles().contains(&inspector) {
        return None;
    }
    let child = target.tiles.next_free_id();
    let Tile::Container(Container::Tabs(tabs)) = target.tiles.get_mut(target.root()?)? else {
        return None;
    };
    let moved = source.remove_recursively(inspector).pop()?;
    tabs.add_child(child);
    tabs.set_active(child);
    target.tiles.insert(child, moved);
    Some(target.id())
}

fn panels(
    ui: &mut Ui,
    tree: &mut Tree<Pane>,
    focus: bool,
    rows: &mut State<u8>,
) -> Option<Event<Pane>> {
    let tabs: Vec<_> = tree
        .root()
        .and_then(|id| tree.tiles.get_container(id))
        .into_iter()
        .flat_map(Container::children)
        .filter_map(|id| tree.tiles.get_pane(id))
        .map(|&pane| Item::tab(pane, pane.title()))
        .collect();
    let bar = Bar::new(tree.id().with("tabs"), "Views", &tabs);
    let layout = PanelLayout {
        minimum: 96.0,
        gap: ui.visuals().window_stroke.width,
        preview: ui.visuals().selection.stroke,
    };
    let mut command = None;
    {
        let mut adapter = tiles::hosted(
            layout,
            |pane: &Pane| pane.title().into(),
            |ui, _, current| {
                if focus {
                    bar.focus_item(ui, *current);
                }
                command = bar.panel_tabs(ui, *current);
                if *current == Pane::Inspector {
                    let columns = [Column::new("Item"), Column::new("Length").numeric()];
                    let id = ui.ctx().viewport_id().0.with("inspector-grid");
                    let _outcome = Collection::table(id, "Properties", &columns)
                        .cell_navigation()
                        .show(ui, rows, |key, column| match column {
                            0 => format!("Item {key}"),
                            _ => format!("{key} mm"),
                        });
                }
                UiResponse::None
            },
        );
        tree.ui(&mut adapter, ui);
    }
    command
}

fn selected_cell(host: &Harness<'_, Host>) -> impl Eq + use<> {
    let grid = host.get_by_role_and_label(Role::Grid, "Properties");
    let cell = grid.get_by_role_and_label(Role::GridCell, "42 mm");
    let node = cell.accesskit_node();
    assert_eq!(host.state().rows.current(), Some(42), "current item");
    assert!(host.state().rows.is_selected(42), "selected item");
    assert!(cell.is_focused(), "focus returns to the selected cell");
    assert_eq!(node.data().row_index(), Some(1), "second row");
    assert_eq!(node.data().column_index(), Some(1), "second column");
    assert_eq!(
        grid.accesskit_node().active_descendant().map(|n| n.id()),
        Some(node.id()),
        "active cell"
    );
    node.id()
}

#[test]
fn the_host_preserves_the_inspector_cell_between_viewports() -> Result<(), DataError> {
    let mut rows = State::new(Selection::Single);
    rows.set_rows([11, 42])?;
    let main = ViewportId::ROOT;
    let tools = ViewportId(Id::unique("tools"));
    let mut host = Harness::builder()
        .with_context_setup(|ctx| ctx.set_embed_viewports(false))
        .with_size([480.0, 260.0])
        .build_ui_state(
            draw,
            Host {
                main: Tree::new_tabs(main.0.with("tree"), vec![Pane::Document, Pane::Inspector]),
                tools: Tree::new_tabs(tools.0.with("tree"), vec![Pane::History]),
                restore: None,
                rows,
            },
        );
    host.input_mut().viewports.entry(tools).or_default().parent = Some(main);
    host.get_by_label("Status").focus();
    host.run();
    host.key_press(Key::F6);
    host.run();
    assert!(host.get_by_label("Document").is_focused(), "main region");
    host.key_press(Key::End);
    host.run();
    let original = host.get_by_label("Inspector").accesskit_node().id();
    host.get_by_role_and_label(Role::GridCell, "42 mm").click();
    host.run();
    let original_cell = selected_cell(&host);
    for (destination, remaining) in [(tools, "Document"), (main, "History")] {
        host.key_press_modifiers(Modifiers::CTRL, Key::D);
        host.run();
        assert!(host.query_by_label("Inspector").is_none(), "moved out");
        assert!(
            host.query_by_role(Role::Grid).is_none(),
            "grid moved with inspector"
        );
        assert_eq!(
            host.get_by_label(remaining).accesskit_node().is_selected(),
            Some(true),
            "source active tab"
        );
        host.input_mut().viewport_id = destination;
        host.set_size(egui::vec2(480.0, 260.0));
        host.run();
        let moved = host.get_by_label("Inspector").accesskit_node().id();
        assert_eq!(
            moved == original,
            destination == main,
            "viewport-local identity"
        );
        for width in [160.0, 480.0] {
            host.set_size(egui::vec2(width, 260.0));
            host.run();
            let dock = host.get_by_role_and_label(Role::Group, "Panels");
            let tab = dock.get_by_role_and_label(Role::Tab, "Inspector");
            assert!(tab.is_focused(), "focus in {destination:?} at {width}");
            assert_eq!(
                tab.accesskit_node().is_selected(),
                Some(true),
                "destination active tab"
            );
            assert_eq!(tab.accesskit_node().id(), moved, "stable across resize");
            assert!(
                dock.rect().contains_rect(tab.rect()),
                "revealed after resize"
            );
        }
        host.key_press(Key::Tab);
        host.run();
        assert_eq!(
            selected_cell(&host) == original_cell,
            destination == main,
            "viewport-local cell identity"
        );
        host.key_press(Key::F6);
        host.run();
        assert!(host.get_by_label("Status").is_focused(), "back to status");
        host.key_press(Key::F6);
        host.run();
        assert!(host.get_by_label("Inspector").is_focused(), "active panel");
    }
    Ok(())
}
