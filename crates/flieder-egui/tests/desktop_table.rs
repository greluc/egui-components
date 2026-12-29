//! Stable spoken text independent of cell decoration.
use egui::{Id, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::collections::{Cell, Collection, Column, Selection, State};
#[test]
fn marked_cells_keep_numeric_names() {
    let mut state = State::new(Selection::Single);
    assert!(state.set_rows([10, 20]).is_ok(), "distinct keys");
    let host = Harness::builder().build_ui_state(
        |ui, state| {
            let _out = Collection::table(
                Id::unique("table"),
                "Objects",
                &[Column::new("Name"), Column::new("Length").numeric()],
            )
            .striped()
            .cell_navigation()
            .decorate(&|_, column, text| {
                if column == 1 {
                    Cell::new("10").symbol("+").badge("mm")
                } else {
                    Cell::new(text)
                }
            })
            .show(ui, state, |_, column| {
                if column == 1 {
                    "10 millimetres"
                } else {
                    "First"
                }
            });
        },
        state,
    );
    assert_eq!(
        host.get_all_by_role_and_label(Role::GridCell, "10 millimetres")
            .count(),
        2,
        "names preserved"
    );
}

#[test]
fn unexpanded_nodes_do_not_require_children() -> Result<(), flieder_egui::collections::DataError> {
    let mut view = State::new(Selection::Single);
    view.set_loaded_tree([(1, 0, true), (4, 0, false)])?;
    assert!(view.focus(1), "root exists");
    view.set_expanded(1, true);
    view.set_loaded_tree([(1, 0, true), (2, 1, true), (4, 0, false)])?;
    view.set_expanded(2, true);
    view.set_loaded_tree([(1, 0, true), (2, 1, true), (3, 2, false), (4, 0, false)])?;
    assert!(view.focus(3), "descendant");
    view.set_selected(3, true);
    view.set_expanded(1, false);
    assert_eq!(view.current(), Some(1), "collapse restores parent");
    assert!(view.is_selected(3), "disclosure is independent");
    let host =
        Harness::builder().build_ui_state(
            |ui, state| {
                let _out =
                    Collection::tree(Id::unique("tree"), "Objects").show(ui, state, |key, _| {
                        match key {
                            1 => "Root",
                            4 => "Neighbour",
                            _ => "Unexpected child",
                        }
                    });
            },
            view,
        );
    assert!(
        host.query_by_label("Unexpected child").is_none(),
        "no hidden rows"
    );
    Ok(())
}
