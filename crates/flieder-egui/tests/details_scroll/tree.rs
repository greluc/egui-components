use egui::accesskit::Role;
use egui::{Id, Key, ScrollArea, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{Collection, Column, DataError, Request, Selection, State};
use flieder_egui::design::Mode;
use flieder_egui::workspace::{Details, InspectorPlacement, Pane};
use flieder_egui::{Action, Density, Motion, appearance};

const SCALES: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

struct Library {
    mode: Mode,
    density: Density,
    route: Details,
    rows: State<&'static str>,
    selected: Option<&'static str>,
    height: f32,
    table: bool,
}

fn library(ui: &mut Ui, model: &mut Library) {
    let _palette = appearance::brand(ui.style_mut(), model.mode, model.density, Motion::Reduced);
    let mut panel = super::panel(ui);
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(&mut panel, |ui| {
            let size = egui::vec2(ui.available_width(), model.height);
            ui.allocate_ui(size, |ui| {
                ui.set_min_size(size);
                for label in ["Filter", "Search"] {
                    ui.add(Action::new(Id::unique(label), label));
                }
                ui.label("Available objects");
                details(ui, model);
            });
        });
}

fn details(ui: &mut Ui, model: &mut Library) {
    let mut open = None;
    model.route.show(
        ui,
        Id::unique("details"),
        "Show details",
        "Back",
        |ui, pane| match pane {
            Pane::List => {
                let id = Id::unique("objects");
                let columns = [Column::new("Name"), Column::new("Type")];
                let collection = if model.table {
                    Collection::table(id, "Objects", &columns).cell_navigation()
                } else {
                    Collection::tree(id, "Objects")
                };
                let outcome = collection.with_menu().show_external(
                    ui,
                    &mut model.rows,
                    |key| Some(key) == model.selected,
                    |key, column| if column == 0 { key } else { "Vessel" },
                );
                open = outcome.opened;
                for request in outcome.requests {
                    if let Request::Choose(key) = request {
                        open = Some(key);
                    }
                }
            }
            Pane::Inspector => {
                ui.label("Preview");
            }
        },
    );
    if let Some(key) = open {
        model.selected = Some(key);
        model.route.select(Pane::Inspector);
        ui.ctx().request_repaint();
    }
}

fn window(scale: f32, names: &[&'static str]) -> Result<Harness<'static, Library>, DataError> {
    let mut route = Details::default();
    route.set_inspector_placement(InspectorPlacement::Top);
    let mut rows = State::new(Selection::Single);
    rows.set_tree(names.iter().map(|name| (*name, 0)))?;
    Ok(Harness::builder()
        .with_size([640.0, 400.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            library,
            Library {
                mode: Mode::Dark,
                density: Density::Comfortable,
                route,
                rows,
                selected: None,
                height: 498.0,
                table: false,
            },
        ))
}

fn back(host: &mut Harness<'_, Library>) {
    let command = host.get_by_label("Back");
    assert!(command.is_focused(), "back receives focus");
    let top = command.rect().top();
    super::scroll_preview(host, super::viewport().center(), host.state().height);
    assert!(
        host.get_by_label("Back").rect().top() < top,
        "wheel moves the preview"
    );
    host.key_press(Key::Enter);
    host.run();
}

#[derive(Clone, Copy)]
enum Open {
    Click,
    AccessibleClick,
    Enter,
    EnterAndReload(&'static [&'static str]),
}

fn visit(host: &mut Harness<'_, Library>, open: Open, height: f32) -> Result<(), DataError> {
    let row = host.get_by_role_and_label(Role::TreeItem, "Ship");
    let id = row.accesskit_node().id();
    let initial_height = host.state().height;
    let before = row.rect();
    assert!(
        super::viewport().contains_rect(before),
        "opening row visible at {before:?}"
    );
    match open {
        Open::Click => row.click(),
        Open::AccessibleClick => row.click_accesskit(),
        Open::Enter | Open::EnterAndReload(_) => host.key_press(Key::Enter),
    }
    host.run();
    host.state_mut().height = height;
    if let Open::EnterAndReload(names) = open {
        host.state_mut()
            .rows
            .set_tree(names.iter().map(|name| (*name, 0)))?;
    }
    host.run();
    back(host);
    let tree = host.get_by_role(Role::Tree);
    let row = host.get_by_role_and_label(Role::TreeItem, "Ship");
    assert!(
        tree.accesskit_node().is_focused_in_tree(),
        "keyboard focus on the tree"
    );
    assert_eq!(
        tree.accesskit_node()
            .active_descendant()
            .map(|node| node.id()),
        Some(id),
        "same active row"
    );
    assert_eq!(row.accesskit_node().id(), id, "original row");
    assert_eq!(
        row.accesskit_node().is_selected(),
        Some(true),
        "selection retained"
    );
    assert_eq!(
        host.state().rows.current(),
        Some("Ship"),
        "keyboard cursor retained"
    );
    let scale = host.ctx.pixels_per_point();
    let after = row.rect();
    assert!(
        super::viewport().contains_rect(after),
        "entire row visible at {after:?}"
    );
    assert!(
        (before.top() - after.top()).abs() * scale <= 1.0,
        "{:?} {:?} {initial_height} to {height} at {scale}: {} to {} points ({} physical pixels)",
        host.state().mode,
        host.state().density,
        before.top(),
        after.top(),
        (before.top() - after.top()).abs() * scale
    );
    Ok(())
}

#[test]
fn return_to_tree() -> Result<(), DataError> {
    for scale in SCALES {
        for open in [Open::Click, Open::AccessibleClick] {
            let mut host = window(scale, &["Ship"])?;
            visit(&mut host, open, 498.0)?;
            host.state_mut().rows.set_tree([("Ship", 0), ("Boat", 0)])?;
            host.key_press(Key::ArrowDown);
            host.run();
            assert_eq!(
                host.state().rows.current(),
                Some("Boat"),
                "first Down moves the cursor"
            );
        }
    }
    Ok(())
}

#[test]
fn return_to_last_row() -> Result<(), DataError> {
    for scale in SCALES {
        for height in [498.0, 663.0] {
            let names = &["One", "Two", "Three", "Four", "Five", "Ship"];
            let mut host = window(scale, names)?;
            host.state_mut().height = height;
            host.run();
            host.get_by_role(Role::Tree).focus();
            host.key_press(Key::End);
            host.run();
            visit(&mut host, Open::EnterAndReload(names), 663.0)?;
            host.key_press(Key::ArrowUp);
            host.run();
            assert_eq!(
                host.state().rows.current(),
                Some("Five"),
                "first Up moves the cursor"
            );
        }
    }
    Ok(())
}

#[test]
fn a_missing_row_returns_to_the_details_command() -> Result<(), DataError> {
    let mut host = window(1.0, &["Ship", "Boat"])?;
    host.get_by_label("Ship").click();
    host.run();
    host.state_mut().rows.set_tree([("Boat", 0)])?;
    back(&mut host);
    let command = host.get_by_label("Show details");
    assert!(command.is_focused(), "a different row cannot inherit focus");
    assert!(
        super::viewport().contains_rect(command.rect()),
        "fallback is visible"
    );
    Ok(())
}

#[test]
fn a_click_on_a_cell_restores_the_grid_and_column() -> Result<(), DataError> {
    let mut host = window(1.0, &["Ship"])?;
    host.state_mut().table = true;
    host.run();
    let cell = host.get_by_role_and_label(Role::GridCell, "Vessel");
    let id = cell.accesskit_node().id();
    cell.click();
    host.run();
    back(&mut host);
    let grid = host.get_by_role(Role::Grid);
    assert!(
        grid.accesskit_node().is_focused_in_tree(),
        "keyboard focus on the grid"
    );
    assert_eq!(
        grid.accesskit_node()
            .active_descendant()
            .map(|node| node.id()),
        Some(id),
        "same active cell"
    );
    Ok(())
}

#[test]
fn a_virtual_tree_keeps_the_active_row_in_place_on_resize() -> Result<(), DataError> {
    for mode in Mode::ALL {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for scale in SCALES {
                check_resize(mode, density, scale)?;
            }
        }
    }
    Ok(())
}

fn check_resize(mode: Mode, density: Density, scale: f32) -> Result<(), DataError> {
    for (before, after) in [(498.0, 663.0), (663.0, 498.0), (498.0, 498.0)] {
        let mut host = window(
            scale,
            &[
                "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
                "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen", "Ship",
            ],
        )?;
        host.state_mut().mode = mode;
        host.state_mut().density = density;
        host.state_mut().height = before;
        host.run();
        host.get_by_role(Role::Tree).focus();
        host.key_press(Key::End);
        host.run();
        visit(&mut host, Open::Enter, after)?;
    }
    Ok(())
}
