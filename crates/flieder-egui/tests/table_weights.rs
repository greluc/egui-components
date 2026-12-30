//! Cell edges, selection and focus on a host-owned projection.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{
    Collection, Column, Direction, InvalidWeight, Selection, Sort, State,
};

struct Log {
    rows: State<usize>,
    selected: bool,
    menu: Option<usize>,
    calls: usize,
}

impl Log {
    fn project(&mut self, count: usize, order: Direction) {
        let map = move |index| match order {
            Direction::Ascending => index,
            Direction::Descending => count - 1 - index,
        };
        self.rows.set_indexed(
            count,
            map,
            move |key| (key < count).then(|| map(key)),
            Some(Sort {
                column: 0,
                direction: order,
            }),
        );
    }

    fn draw(&mut self, ui: &mut Ui, columns: &[Column<'_>]) {
        self.calls = 0;
        let result = Collection::table(Id::unique("log"), "Messages", columns)
            .max_height(240.0)
            .with_menu()
            .cell_navigation()
            .with_row_name(&|parts| parts.join(", "))
            .selected_description("Ausgewählt")
            .show_external(
                ui,
                &mut self.rows,
                |key| self.selected && (key == 1 || key == 2),
                |key, column| {
                    self.calls += 1;
                    format!("{key}.{column}")
                },
            );
        if let Some(menu) = result.menu {
            self.menu = Some(menu.key);
        }
    }
}

fn table(weight: Option<f32>) -> Result<Harness<'static, Log>, InvalidWeight> {
    let message = Column::new("Message");
    let columns = [
        Column::new("Time"),
        Column::new("Direction"),
        Column::new("Source"),
        match weight {
            Some(value) => message.try_weight(value)?,
            None => message,
        },
    ];
    let mut log = Log {
        rows: State::new(Selection::Multiple),
        selected: true,
        menu: None,
        calls: 0,
    };
    log.project(100_000, Direction::Ascending);
    Ok(Harness::builder()
        .with_size(egui::vec2(768.0, 400.0))
        .build_ui_state(move |ui, log: &mut Log| log.draw(ui, &columns), log))
}

#[test]
fn headers_and_cells_share_the_same_weighted_widths() -> Result<(), InvalidWeight> {
    for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(
            Column::new("Name").try_weight(invalid).is_err(),
            "weight {invalid}"
        );
    }
    for weight in [None, Some(1.0), Some(4.0)] {
        let host = table(weight)?;
        let first = host
            .get_by_role_and_label(Role::ColumnHeader, "Time")
            .rect();
        for (index, label) in ["Time", "Direction", "Source", "Message"]
            .iter()
            .enumerate()
        {
            let header = host.get_by_role_and_label(Role::ColumnHeader, label).rect();
            let cell = host
                .get_by_role_and_label(Role::GridCell, &format!("1.{index}"))
                .rect();
            let factor = if index == 3 {
                weight.unwrap_or(1.0)
            } else {
                1.0
            };
            assert!(
                first.width().mul_add(-factor, header.width()).abs() < 0.1,
                "ratio for {label}"
            );
            assert!(
                (header.min.x - cell.min.x).abs() < 0.1 && (header.max.x - cell.max.x).abs() < 0.1,
                "edges for {label}"
            );
        }
    }
    Ok(())
}

#[test]
fn selected_rows_follow_objects_and_lose_the_description_on_deselection()
-> Result<(), InvalidWeight> {
    for weight in [None, Some(1.0), Some(4.0)] {
        let mut host = table(weight)?;
        for key in [
            Key::Tab,
            Key::ArrowDown,
            Key::ArrowRight,
            Key::ArrowRight,
            Key::ArrowRight,
        ] {
            host.key_press(key);
            host.run();
        }
        for (count, order, index) in [
            (100_000, Direction::Ascending, 1),
            (100_000, Direction::Descending, 99_998),
            (4, Direction::Descending, 2),
        ] {
            host.state_mut().project(count, order);
            host.run();
            assert!(host.state().calls < 100, "virtual rows only");
            let row = host.get_by_role_and_label(Role::Row, "1.0, 1.1, 1.2, 1.3");
            let node = row.accesskit_node().data();
            assert_eq!(node.description(), Some("Ausgewählt"), "selected object");
            assert_eq!(node.is_selected(), Some(true), "selected row");
            let cell = host.get_by_role_and_label(Role::GridCell, "1.3");
            assert!(cell.is_focused(), "same active column");
            assert_eq!(
                cell.accesskit_node().data().position_in_set(),
                Some(index),
                "reordered cell"
            );
            assert_eq!(
                cell.accesskit_node().data().is_selected(),
                Some(true),
                "cell selection"
            );
        }
        host.key_press(Key::Menu);
        host.run();
        assert_eq!(host.state().menu, Some(1), "menu follows the object");
        host.state_mut().selected = false;
        host.run();
        for row in host.get_all_by_role(Role::Row) {
            assert_eq!(
                row.accesskit_node().data().description(),
                None,
                "no stale text"
            );
            assert_eq!(
                row.accesskit_node().data().is_selected(),
                Some(false),
                "no stale selection"
            );
        }
    }
    Ok(())
}

#[test]
fn the_active_column_stays_visible_when_the_view_narrows() -> Result<(), InvalidWeight> {
    let mut host = table(Some(4.0))?;
    for key in [Key::Tab, Key::ArrowRight, Key::ArrowRight, Key::ArrowRight] {
        host.key_press(key);
        host.run();
    }
    for width in [138.0, 680.0, 130.0] {
        host.set_size(egui::vec2(width, 400.0));
        host.run();
        let cell = host.get_by_role_and_label(Role::GridCell, "0.3");
        assert!(cell.is_focused(), "active column after resize");
        let rect = cell.rect();
        assert!(
            rect.left() >= 0.0 && rect.right() <= width && rect.width() >= 24.0,
            "last column at {width} points: {rect:?}"
        );
    }
    Ok(())
}

#[test]
fn the_active_row_stays_visible_when_only_the_height_changes() -> Result<(), InvalidWeight> {
    let mut host = table(Some(4.0))?;
    host.key_press(Key::Tab);
    host.run();
    for _ in 0..5 {
        host.key_press(Key::ArrowDown);
        host.run();
    }
    for height in [128.0, 400.0, 136.0] {
        host.set_size(egui::vec2(768.0, height));
        host.run();
        let cell = host.get_by_role_and_label(Role::GridCell, "5.0");
        assert!(cell.is_focused(), "active row after resize");
        let rect = cell.rect();
        assert!(
            rect.top() >= 0.0 && rect.bottom() <= height,
            "row at {height} points: {rect:?}"
        );
    }
    Ok(())
}

#[test]
fn a_frame_can_borrow_a_non_sync_index_across_sort_and_filter() -> Result<(), InvalidWeight> {
    use std::cell::Cell;

    struct Host {
        state: State<usize>,
        count: usize,
        reverse: bool,
        menu: Option<usize>,
        selected: bool,
    }

    let columns = [Column::new("Name"), Column::new("Details").try_weight(3.0)?];
    let mut host = Harness::builder()
        .with_size(egui::vec2(480.0, 360.0))
        .build_ui_state(
            |ui, host: &mut Host| {
                let queries = Cell::new(0);
                let key = |i| {
                    queries.set(queries.get() + 1);
                    if host.reverse { host.count - 1 - i } else { i }
                };
                let position = |id| (id < host.count).then(|| key(id));
                let collection = Collection::table(Id::unique("borrowed"), "Objects", &columns)
                    .with_menu()
                    .cell_navigation()
                    .selected_description("Selected");
                let mut rows = host.state.indexed(host.count, &key, &position, None);
                let result = rows.show_external(
                    ui,
                    collection,
                    |id| host.selected && id == 1,
                    |id, column| format!("{id}.{column}"),
                );
                if let Some(menu) = result.menu {
                    host.menu = Some(menu.key);
                }
                if host.count >= 4 {
                    assert_eq!(
                        rows.range(1, 3).count(),
                        3,
                        "range uses the frame's projection"
                    );
                }
                assert!(queries.get() < 100, "no full projection on a normal frame");
            },
            Host {
                state: State::new(Selection::Multiple),
                count: 100_000,
                reverse: false,
                menu: None,
                selected: true,
            },
        );
    for key in [Key::Tab, Key::ArrowDown, Key::ArrowRight] {
        host.key_press(key);
        host.run();
    }
    host.state_mut().reverse = true;
    for count in [100_000, 4, 1, 0, 100_000] {
        host.state_mut().count = count;
        host.run();
        if count <= 1 {
            assert_eq!(
                host.state().state.current(),
                (count == 1).then_some(0),
                "visible fallback"
            );
            continue;
        }
        let cell = host.get_by_role_and_label(Role::GridCell, "1.1");
        assert!(cell.is_focused(), "focus follows key across filtering");
        assert_eq!(
            cell.accesskit_node().data().position_in_set(),
            Some(count - 2),
            "reordered cell"
        );
        let row = host.get_by_role_and_label(Role::Row, "1.0");
        assert_eq!(
            row.accesskit_node().data().description(),
            Some("Selected"),
            "selection follows key"
        );
    }
    host.key_press(Key::Menu);
    host.run();
    assert_eq!(host.state().menu, Some(1), "stable menu target");
    host.state_mut().selected = false;
    host.run();
    let row = host.get_by_role_and_label(Role::Row, "1.0");
    assert_eq!(
        row.accesskit_node().data().description(),
        None,
        "cleared selection"
    );
    Ok(())
}
