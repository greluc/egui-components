# Virtual tables, lists and trees

Keep one `collections::State<Key>` in the host for each view. Supply stable
object keys and a viewport-unique egui ID. The key must implement `Copy`,
`Eq`, `Hash` and `Debug`. Localised names, values and sorting rules belong
to the host. A translated label or a row number makes a poor object key
because it can change whenever the view updates.

## Table

Build the initial projection once, then replace it only when the data or
filter changes. A filter may temporarily hide a selection or the current
object. Restoring the filter brings the preferred object back unless the
user has moved the cursor elsewhere. Remove a deleted key from selection
with `set_selected(key, false)`. Keep the current sort order when supplying
a filtered projection, or reapply `state.sort()` with the host comparison.

```rust
use egui::{Id, Ui};
use flieder_egui::collections::{Collection, Column, DataError, Selection, State};

fn initial_view() -> Result<State<u32>, DataError> {
    let mut state = State::new(Selection::Multiple);
    state.set_rows(0..100_000)?;
    Ok(state)
}

fn draw(ui: &mut Ui, state: &mut State<u32>, label: &str, name: &str,
        number: &str, ascending: &str, descending: &str,
        name_for: impl Fn(u32) -> String) -> Option<u32> {
    let columns = [Column::new(name), Column::new(number).numeric()
        .sortable(ascending, descending)];
    let result = Collection::table(Id::unique("catalogue"), label, &columns)
        .max_height(240.0)
        .show(ui, state, |key, column| {
            if column == 0 { name_for(key) } else { key.to_string() }
        });
    if let Some(sort) = result.sort {
        state.sort_by(sort, u32::cmp);
    }
    result.opened
}
```

Pass full translated names for the sorted header, including the direction.
With several sortable columns choose a comparison using `sort.column`.
Supply the ascending comparison for both directions. The widget applies the
requested direction. Sorts preserve equal-key order within each sibling group.
The first cell names its row. Numeric cells align to the end of the column.
The pinned heading and the first label of each selected row use the
heading family at the row's normal size. A rule separates adjacent rows.
A selected row has a subtle fill and its own four-point marker. Cell
focus has its own outline. The same row treatment applies to lists and trees.

### Tables in narrow panes

Keep one `Collection::table(id, label, &columns).cell_navigation()` at
every width, even when none of the columns support sorting. Reuse the
same `egui::Id`, column order and persistent `State`. The table follows
the row by object key and the column by index as the pane changes size.
This also applies to `show_external` and to
[indexed views](#borrow-a-projection-for-one-frame).

The table measures the horizontal space visible inside its parent.
AccessKit reports only the visible width of each column heading. A
heading entirely outside the viewport has zero width at the nearer
edge and keeps its ID, name and column index. Its vertical position and
height stay intact so an outer scroll area can bring it into view.
Moving focus or resizing the pane reveals the active heading or cell.

### Divide the width and describe selection

Columns have equal width by default. Give a column a positive finite
weight with `try_weight`. Invalid values return `InvalidWeight`. Each
unspecified weight is one. Headers and cells share the usable width
after gaps and the vertical scroll bar. A column that would fall below
the target minimum keeps that minimum. The remaining columns divide the
rest in proportion. If all minima cannot fit, the table scrolls
horizontally and follows the active cell when the view changes size.

```rust
use egui::{Id, Ui};
use flieder_egui::collections::{Collection, Column, InvalidWeight, Outcome, State};

fn log(ui: &mut Ui, state: &mut State<usize>, selected: impl Fn(usize) -> bool,
       text: impl FnMut(usize, usize) -> String)
    -> Result<Outcome<usize>, InvalidWeight>
{
    let columns = [
        Column::new("Time"),
        Column::new("Direction"),
        Column::new("Source"),
        Column::new("Message").try_weight(4.0)?,
    ];
    Ok(Collection::table(Id::unique("log"), "Messages", &columns)
        .cell_navigation()
        .with_menu()
        .with_row_name(&|parts| parts.join(", "))
        .selected_description("Selected")
        .show_external(ui, state, selected, text))
}
```

Update `State::set_indexed` with both directions of the projection after
sorting or filtering. Apply selection requests after drawing and use
`menu.key` for the context target. A translated `selected_description`
adds an AccessKit description only while a row is selected. Row and cell
names, positions and selection flags keep their own meanings. Without
this option there is no extra description. The
[table tests](../../crates/flieder-egui/tests/table_weights.rs) follow
a selected object across 100,000 rows, sorting, filtering and resizing.

### Borrow a projection for one frame

Use `state.indexed` when the host only lends the current view. It borrows
both lookups without requiring `Send`, `Sync` or `'static`. Recreate the
frame on each pass and keep the same `State`. Supply unique stable keys
and matching positions in the current filtered order. The reverse lookup
can come from the host's existing index, even when its row interface
only supplies the forward mapping. Avoid scanning every row or copying
keys on a paint pass.

```rust
use std::borrow::Cow;
use egui::{Id, Ui};
use flieder_egui::collections::{Collection, Column, InvalidWeight, Outcome, Sort, State};

trait TableRows {
    fn count(&self) -> usize;
    fn id(&self, row: usize) -> u64;
    fn text(&self, row: usize, column: usize) -> Cow<'_, str>;
    fn is_selected(&self, row: usize) -> bool;
}

fn objects(ui: &mut Ui, state: &mut State<u64>, rows: &dyn TableRows,
           position: &dyn Fn(u64) -> Option<usize>, order: Option<Sort>)
    -> Result<Outcome<u64>, InvalidWeight>
{
    let columns = [Column::new("Name").sortable("Ascending", "Descending"),
                   Column::new("Details").try_weight(3.0)?];
    let view = Collection::table(Id::unique("objects"), "Objects", &columns)
        .cell_navigation()
        .with_menu()
        .selected_description("Selected");
    let key = |i| rows.id(i);
    let mut frame = state.indexed(rows.count(), &key, position, order);
    Ok(frame.show_external(ui, view,
        |id| position(id).is_some_and(|i| rows.is_selected(i)),
        |id, column| position(id).map_or_default(|i| rows.text(i, column))))
}
```

Use `frame.focus(key)` and `frame.range(anchor, focused)` while the
lookups are borrowed. Apply sort, selection and menu requests after
drawing. Keep `menu.key` for the whole lifetime of a context menu.
The view stores focus, the first visible key and the selection anchor
between frames. `frame.show` uses selection stored in `State`.
`show_external` leaves the selected set entirely with the host.

## List and tree

A list takes the same flat projection as a table. Trees take the keys in
preorder with zero-based depths. A child follows its parent or an earlier
sibling's subtree. Duplicate keys and depth jumps leave the prior view intact.
New branches start collapsed. The host can restore saved expansion by key.

```rust
use egui::{Id, Ui};
use flieder_egui::collections::{Collection, DataError, Selection, State};

fn groups() -> Result<State<u32>, DataError> {
    let mut tree = State::new(Selection::Single);
    tree.set_tree([(20, 0), (31, 1), (32, 1), (40, 0)])?;
    tree.set_expanded(20, true);
    Ok(tree)
}

fn draw(ui: &mut Ui, tree: &mut State<u32>, flat: &mut State<u32>,
        group_label: &str, item_label: &str, name_for: impl Fn(u32) -> String) {
    Collection::tree(Id::unique("groups"), group_label)
        .max_height(180.0)
        .show(ui, tree, |key, _| name_for(key));
    Collection::list(Id::unique("items"), item_label)
        .max_height(180.0)
        .show(ui, flat, |key, _| name_for(key));
}
```

The host queries `current()` for the cursor and `selected()` for the selected
keys. A tree indents each level by 16 logical points. Its disclosure control
expands or collapses a branch independently of selection.

## Input and accessibility

| Input | Result |
| --- | --- |
| Tab | Enter or leave the composite control |
| Up, Down, Home, End, Page Up, Page Down | Move by a row, to an end or by a page |
| Type a prefix | Search the active column in cell navigation or the first column in row navigation |
| Space or click | Select the active row |
| Shift with movement or click | Extend a multiple selection |
| Platform command modifier with Space or click | Toggle a member of a multiple selection |
| Enter or double click on a data row | Return the object key in `opened` |
| Up from the first row | Focus the current column heading in cell navigation or the first sortable heading in row navigation, if present |
| Left and Right on headings | Move between columns in cell navigation or between sortable headings in row navigation |
| Enter or Space on a heading | Request sorting only if the column supports it |
| Down from a heading | Return to the data row if present |
| Right and Left in a tree | Expand or enter a branch, collapse it or return to its parent |

Selectable tables expose an AccessKit grid with selected rows and cells.
`Selection::None` exposes a table with ordinary cells. Lists use list box
options or plain list items. Trees expose item levels and disclosure state.
AccessKit keeps focus on the composite and names the active descendant.
The count covers all rows in the current projection, including the rows
outside the viewport. Row indices and positions in the set start at zero.

Row height follows the current density and enlarged font metrics. Drawing
queries rows intersecting the table viewport. A one-row viewport also exposes
the next AccessKit target for forward navigation. Type-ahead can inspect more
labels. Keep the callback local and inexpensive. Text that does not fit is
ellipsised, with its full value in the tooltip and accessible name.
