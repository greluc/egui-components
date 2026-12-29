//! Cell focus and host-supplied accessible names on virtual tables.

use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{
    Collection, Column, DataError, Direction, Request, Selection, Sort, State,
};

struct Desk {
    rows: State<u32>,
    requests: Vec<Request<u32>>,
    calls: usize,
    columns: usize,
    sort: Option<Sort>,
}

fn draw(ui: &mut Ui, desk: &mut Desk) {
    let columns = [
        Column::new("Name").sortable("Name up", "Name down"),
        Column::new("Length")
            .numeric()
            .sortable("Length up", "Length down"),
        Column::new("Finish"),
    ];
    desk.calls = 0;
    let result = Collection::table(
        Id::unique("tracks"),
        "Tracks",
        columns.get(..desk.columns).unwrap_or(&columns),
    )
    .cell_navigation()
    .with_row_name(&|parts| parts.join(" · "))
    .max_height(240.0)
    .show_external(
        ui,
        &mut desk.rows,
        |key| matches!(key, 2 | 99_999),
        |key, column| {
            desk.calls += 1;
            match column {
                0 if key == 2 => String::new(),
                0 => format!("Track {key}"),
                1 => format!("{} mm", key * 10),
                _ => format!("Type {key}"),
            }
        },
    );
    desk.requests.extend(result.requests);
    if result.sort.is_some() {
        desk.sort = result.sort;
    }
}

fn table(count: u32) -> Result<Harness<'static, Desk>, DataError> {
    let mut rows = State::new(Selection::Multiple);
    rows.set_rows(0..count)?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(
            draw,
            Desk {
                rows,
                requests: Vec::new(),
                calls: 0,
                columns: 2,
                sort: None,
            },
        );
    press(&mut host, Key::Tab);
    Ok(host)
}

fn press(host: &mut Harness<'_, Desk>, key: Key) {
    host.key_press(key);
    host.run();
}

fn current(host: &Harness<'_, Desk>, label: &str, column: usize, row: usize, count: usize) {
    let grid = host.get_by_role(Role::Grid);
    let cell = host.get_by_role_and_label(Role::GridCell, label);
    let node = cell.accesskit_node();
    assert!(
        grid.accesskit_node().is_focused_in_tree(),
        "single tab stop"
    );
    assert!(cell.is_focused(), "{label}");
    assert_eq!(
        grid.accesskit_node().active_descendant().map(|n| n.id()),
        Some(node.id()),
        "one active cell"
    );
    assert_eq!(node.data().column_index(), Some(column), "logical column");
    assert_eq!(node.data().row_index(), Some(row), "projected row");
    assert_eq!(
        node.data().position_in_set(),
        Some(row),
        "zero-based cell position"
    );
    assert_eq!(node.data().size_of_set(), Some(count), "all projected rows");
    assert_eq!(
        node.parent().and_then(|n| n.data().position_in_set()),
        Some(row),
        "matching parent position"
    );
    assert_eq!(
        node.parent().and_then(|n| n.data().size_of_set()),
        Some(count),
        "matching parent count"
    );
    assert_eq!(
        grid.accesskit_node().data().row_count(),
        Some(count),
        "whole grid"
    );
}

#[test]
fn arrows_move_between_cells_without_changing_external_selection() -> Result<(), DataError> {
    let mut host = table(3)?;
    current(&host, "Track 0", 0, 0, 3);
    press(&mut host, Key::ArrowDown);
    press(&mut host, Key::ArrowRight);
    current(&host, "10 mm", 1, 1, 3);
    press(&mut host, Key::ArrowRight);
    assert_eq!(
        host.state().requests,
        [Request::Focus(1)],
        "horizontal movement sends no request"
    );
    press(&mut host, Key::End);
    current(&host, "20 mm", 1, 2, 3);
    assert_eq!(
        host.get_by_role_and_label(Role::GridCell, "20 mm")
            .accesskit_node()
            .is_selected(),
        Some(true),
        "host selection survives movement"
    );
    press(&mut host, Key::Home);
    current(&host, "0 mm", 1, 0, 3);
    press(&mut host, Key::ArrowUp);
    assert!(
        host.get_by_role_and_label(Role::ColumnHeader, "Length")
            .is_focused(),
        "same column in the header"
    );
    press(&mut host, Key::Enter);
    assert_eq!(
        host.state().sort,
        Some(Sort {
            column: 1,
            direction: Direction::Ascending
        }),
        "sort the active column"
    );
    press(&mut host, Key::ArrowDown);
    current(&host, "0 mm", 1, 0, 3);
    press(&mut host, Key::ArrowLeft);
    current(&host, "Track 0", 0, 0, 3);
    assert!(
        host.state()
            .requests
            .iter()
            .all(|r| matches!(r, Request::Focus(_))),
        "no selection changes"
    );
    Ok(())
}

#[test]
fn a_row_name_contains_all_populated_cells_even_when_the_first_is_empty() -> Result<(), DataError> {
    let mut host = table(3)?;
    let row = host.get_by_role_and_label(Role::Row, "20 mm");
    assert_eq!(
        row.query_all_by_role(Role::GridCell).count(),
        2,
        "blank cell retained"
    );
    host.state_mut().columns = 3;
    host.run();
    host.get_by_role_and_label(Role::Row, "20 mm · Type 2");
    host.get_by_role_and_label(Role::Row, "Track 0 · 0 mm · Type 0");
    assert_eq!(host.state().calls, 9, "one lookup per cell");
    Ok(())
}

#[test]
fn cell_identity_and_bounds_follow_the_object_across_projections() -> Result<(), DataError> {
    let mut host = table(100_000)?;
    current(&host, "Track 0", 0, 0, 100_000);
    press(&mut host, Key::ArrowRight);
    press(&mut host, Key::End);
    let last = "999990 mm";
    current(&host, last, 1, 99_999, 100_000);
    let id = host.get_by_label(last).accesskit_node().id();
    assert!(host.state().calls < 100, "virtual last page");
    host.state_mut().rows.sort_by(
        Sort {
            column: 1,
            direction: Direction::Descending,
        },
        u32::cmp,
    );
    host.run();
    current(&host, last, 1, 0, 100_000);
    host.state_mut().rows.set_rows([2, 99_999])?;
    host.run();
    current(&host, last, 1, 1, 2);
    host.state_mut().rows.set_rows([0, 2])?;
    host.run();
    current(&host, "20 mm", 1, 1, 2);
    host.state_mut().rows.set_rows(0..100_000)?;
    host.run();
    current(&host, last, 1, 99_999, 100_000);
    assert_eq!(
        host.get_by_label(last).accesskit_node().id(),
        id,
        "same cell after filtering"
    );
    assert!(host.state().calls < 100, "still virtual");
    Ok(())
}

#[test]
fn pointer_and_assistive_focus_use_the_requested_column() -> Result<(), DataError> {
    let mut host = table(4)?;
    host.get_by_label("10 mm").click();
    host.run();
    current(&host, "10 mm", 1, 1, 4);
    assert_eq!(
        host.state().requests,
        [Request::Choose(1)],
        "pointer selects the row"
    );
    host.get_by_label("Track 0").focus();
    host.run();
    current(&host, "Track 0", 0, 0, 4);
    host.get_by_label("30 mm").focus();
    host.run();
    current(&host, "30 mm", 1, 3, 4);
    assert_eq!(
        host.state().requests.last(),
        Some(&Request::Focus(3)),
        "assistive focus only"
    );
    host.state_mut().columns = 1;
    host.run();
    current(&host, "Track 3", 0, 3, 4);
    host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    host.run();
    current(&host, "Track 3", 0, 3, 4);
    Ok(())
}

#[test]
fn narrow_tables_reveal_the_active_column_and_preserve_the_range_anchor() -> Result<(), DataError> {
    let mut host = table(4)?;
    host.state_mut().columns = 3;
    host.set_size(egui::vec2(88.0, 300.0));
    host.run();
    press(&mut host, Key::Space);
    for _ in 0..2 {
        press(&mut host, Key::ArrowRight);
    }
    current(&host, "Type 0", 2, 0, 4);
    let cell = host.get_by_role_and_label(Role::GridCell, "Type 0");
    assert!(
        host.ctx.content_rect().contains_rect(cell.rect()),
        "last column revealed"
    );
    host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    host.run();
    assert!(
        matches!(
            host.state().requests.last(),
            Some(Request::Extend {
                anchor: 0,
                focused: 1,
                ..
            })
        ),
        "column movement preserves the range"
    );
    current(&host, "Type 1", 2, 1, 4);
    press(&mut host, Key::Home);
    press(&mut host, Key::ArrowUp);
    press(&mut host, Key::Enter);
    assert_eq!(host.state().sort, None, "plain heading cannot sort");
    Ok(())
}

#[test]
fn empty_tables_keep_a_heading_until_data_arrives() -> Result<(), DataError> {
    let mut host = table(0)?;
    press(&mut host, Key::ArrowRight);
    press(&mut host, Key::ArrowDown);
    assert!(
        host.get_by_role_and_label(Role::ColumnHeader, "Length")
            .is_focused(),
        "stay on the heading"
    );
    host.state_mut().rows.set_rows([1])?;
    press(&mut host, Key::ArrowDown);
    current(&host, "10 mm", 1, 0, 1);
    Ok(())
}
