//! Stable spoken text independent of cell decoration.
use egui::{Id, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::collections::{Cell, Collection, Column, Selection, State};
#[test]
fn the_default_table_separates_rows_and_emphasises_selected_identifiers() {
    use egui::{FontFamily, FontId, Shape, TextStyle};
    use flieder_egui::design::{Density, Mode, Palette};
    use flieder_egui::{Motion, ViewTheme, appearance};

    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let theme = ViewTheme::new(palette, Density::Touch, Motion::Reduced);
        let mut state = State::new(Selection::Multiple);
        assert!(state.set_rows([1, 2, 3]).is_ok(), "unique identifiers");
        state.set_selected(1, true);
        state.set_selected(2, true);
        let host = Harness::builder().build_ui_state(
            |ui, state| {
                theme.scope(ui, Id::unique("view"), |ui| {
                    ui.style_mut()
                        .text_styles
                        .insert(TextStyle::Heading, FontId::monospace(20.0));
                    Collection::table(
                        Id::unique("objects"),
                        "Objects",
                        &[Column::new("Name"), Column::new("Length").numeric()],
                    )
                    .show(ui, state, |key, column| format!("{key}.{column}"));
                });
            },
            state,
        );
        let mut markers = 0;
        let mut lines = 0;
        let mut emphatic = Vec::new();
        for clip in &host.output().shapes {
            if let Shape::Rect(r) = &clip.shape
                && r.fill == appearance::colour(palette.workspace().marker)
                && (r.rect.width() - 4.0).abs() < 0.1
            {
                markers += 1;
            } else if let Shape::LineSegment {
                points: [a, b],
                stroke,
            } = &clip.shape
                && stroke.color == appearance::colour(palette.workspace().divider)
                && (a.y - b.y).abs() < 0.1
            {
                lines += 1;
            } else if let Shape::Text(t) = &clip.shape
                && t.galley
                    .job
                    .sections
                    .first()
                    .is_some_and(|s| s.format.font_id.family == FontFamily::Monospace)
            {
                emphatic.push(t.galley.text());
            }
        }
        assert_eq!(markers, 2, "one marker per selected row in {mode:?}");
        assert_eq!(lines, 4, "one rule per row and header in {mode:?}");
        assert_eq!(
            emphatic,
            ["Name", "Length", "1.0", "2.0"],
            "only headers and selected identifiers in {mode:?}"
        );
    }
}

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
