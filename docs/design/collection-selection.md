# Host-controlled table selection

Keep one `collections::State` per view. Give `State::set_rows` stable object keys in
display order. Use `State::focus` when the host changes the cursor. Calling it on
every frame would restart a range at its moving end.

Use `Collection::show` for selections managed by the view. For a selection shared
across views, use `Selection::Multiple` and supply the host's membership test.
Only rendered rows need that test. Rows and cells expose the same selection to
AccessKit, including after scrolling.

```rust
use flieder_egui::navigation::{self, Bar, ContextMenuOutcome};

if leaving_workspace {
    navigation::close_context_menu(ui, menu_id);
    *menu_target = None;
    return;
}

let outcome = Collection::table(id, label, &columns)
    .removable()
    .with_menu()
    .show_external(ui, state, |key| selected.contains(&key), text);

if let Some(menu) = outcome.menu {
    *menu_target = Some(menu.key);
}
let result = Bar::new(menu_id, actions_label, &items).context_menu_outcome_at(
    ui,
    &outcome.response,
    outcome.menu.map(|menu| menu.place.anchor()),
);
if !matches!(result, ContextMenuOutcome::Open) {
    let target = menu_target.take();
    if let (Some(key), ContextMenuOutcome::Chosen(event)) = (target, result)
        && objects.contains_key(&key)
        && can_run(key, event)
    {
        dispatch(key, event);
    }
}
```

Supply localised column names, actions and cell text. Call
`context_menu_outcome_at` every frame with the same opener and menu ID. A secondary click
targets the pointed row. Shift+F10 and the Menu key target the visible part of the
active row. An AccessKit menu request on a cell targets its row. Opening a menu
leaves selection unchanged.

Keep the stable row key across idle frames and sorting while the outcome
is `Open`. On `Closed`, including Escape or a click outside the menu, clear
the target. On `Chosen(event)`, take the key once and check that the object
still exists and the action remains available before dispatch. When a
shortcut changes workspace or the target disappears, call
`navigation::close_context_menu` with the bar ID and clear the key even if
the table will no longer be drawn. This leaves focus to the new view.
Callers that need only the event can keep using `Bar::context_menu_at`.

Apply `outcome.requests` in order **before** changing the projected rows.

| Request | Host action |
| --- | --- |
| `Focus(key)` | Move the cursor only. |
| `Choose(key)` | Focus the key and replace the selection with it. |
| `Toggle(key)` | Focus the key and invert its membership. |
| `Extend { anchor, focused, mode }` | Focus the moving endpoint. For `RangeMode::Replace`, clear the old selection. For `Add`, retain it. Extend with `state.range(anchor, focused)`. |
| `Remove` | Decide whether to remove selected objects. The view sends a request on Delete or Backspace only when removal is enabled. |

The inclusive range follows the displayed order and excludes filtered rows. If
either endpoint is missing, `range` yields no keys. The next Shift gesture uses
the current row when the anchor has disappeared. Keep filtered selections in
the host's set and discard deleted keys there. Handle `outcome.opened` and
`outcome.sort` separately. Apply sorting with `State::sort_by` or supply the
new order with `set_rows`.

## Cell navigation and row names

For a keyboard cursor within each table row, opt into `cell_navigation()`.
The default cursor still points to a row. The naming option is independent.
Both work with `show` and `show_external` without optional features.

```rust
use egui::{Id, Ui};
use flieder_egui::collections::{Collection, Column, Outcome, State};

fn tracks(
    ui: &mut Ui,
    state: &mut State<u32>,
    selected: impl Fn(u32) -> bool,
    text: impl FnMut(u32, usize) -> String,
) -> Outcome<u32> {
    let columns = [Column::new("Track"), Column::new("Length").numeric()];
    Collection::table(Id::unique("tracks"), "Tracks", &columns)
        .cell_navigation()
        .with_row_name(&|parts| parts.join(", "))
        .show_external(ui, state, selected, text)
}
```

Localise the headings and the separator. The callback receives all non-blank
values in display order, including those after an empty first column. It
does not fetch cells again. Without the callback the first cell names the row.
The grid has one tab stop. Its active descendant is the current cell.
AccessKit exposes the zero-based row index and position in the filtered
projection, plus the total number of rows, on both the row and its cells.

Left and Right stop at the column edges and preserve the range anchor.
Vertical movement, Home, End and paging keep the column. Type-ahead
searches that column. Reordering and filtering keep the preferred object
by key. The column follows its index and clamps if columns disappear.

Check [narrow panes](collections.md#tables-in-narrow-panes) with a table
whose columns have no sort action. From the first cell press Up, then
Right. The next heading gains focus and scrolls into view. Enter on that
heading leaves the order unchanged and opens nothing. Press Down to
return to the same column in the first row. Enter on the cell returns
the row key in `outcome.opened`.

The [viewport tests](../../crates/flieder-egui/tests/table_viewport.rs)
check that the same cell keeps focus and Enter opens the same object
when the pane narrows to 96 points and expands again. Call `host.run()`
after each key press and resize in the test harness. Repaints must stop
even when the focused heading reaches the scroll limit.

For a [menu without pointer preselection](navigation.md#open-without-selecting-a-command),
keep the placement supplied by the table. Use the same target handling as
above and replace the call to `context_menu_outcome_at` with this one.

```rust
let result = Bar::new(menu_id, actions_label, &items)
    .without_pointer_preselection()
    .context_menu_for(ui, &outcome.response, outcome.menu.map(|menu| menu.place));
```

The [cell tests](../../crates/flieder-egui/tests/table_cells.rs) cover
100,000 rows, narrow viewports, selection, accessible names and stable
identity. The original table suites passed on Spurwerk #396 (`b65aa6d2`,
13 tests) and #397 (`37dbdce6`, 11 tests). Separate Windows consumers
checked both languages, five bundled themes and a personal accent at 300%
text and two pixels per point. All 24 cases passed, including twelve
row-menu cases on #396. Native speech remains a host check.

## Consumer checks

Run `cargo test --locked -p flieder-egui --test collection_selection --test collections --test context_menu --test navigation`.
The [public tests](../../crates/flieder-egui/tests/collection_selection.rs) cover
the shared selection, filtered ranges, virtual rows and the live menu.
The [context menu tests](../../crates/flieder-egui/tests/context_menu.rs)
check the original key after sorting, selection, dismissal and returning
to a workspace after a keyboard shortcut.

For the Spurwerk comparison the original UI kit passed all 11 table tests on
each revision with `cargo +1.101.0 test --offline --locked -p spwk-ui-kit --lib table::tests`.

| Revision | Additional comparison |
| --- | --- |
| #396 `76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa` | Keyboard menu on key 50 and secondary click on key 20 |
| #397 `50d6513c76b810be10acc760e3c6177b87bb27101601274e192bceab96ffe056` | Same selection and sorting sequence without a menu |

A separate egui test host drove each unmodified kit and Flieder with the same
100,000 rows, keyed by multiples of ten. It translated kit indices to keys.
Tab, Down, Space, Down, Command+Space and two Shift+Down presses produced the
same requests and selected keys 30, 40 and 50 with focus on 50. Enter, Delete
and Backspace produced one open and two removal requests. After the optional
menu checks, focus returned to the grid. Home, Up and Enter requested column
zero. Reversing the projection and filtering out key 40 kept the selection,
reported 99,999 rows and required fewer than 80 text lookups per checked frame.
This check exercised the UI kit in isolation. Adoption in the application and
native screen reader checks remain separate.

### Context menu lifetime in Spurwerk #396

The Windows comparison used the #396 revision above, Rust 1.101.0, egui
and egui_kittest 0.38.1 and a local Flieder build. Five original UI kit
tests and ten application tests passed, including the shortcut that
leaves the workspace and returns. Run these commands on a separate export
to repeat the behavioural checks without the image snapshot.

```powershell
cargo test --locked --offline -p spwk-ui-kit --lib -- context_menu::tests
cargo test --locked --offline -p spwk-ui --lib -- context_menu::tests workbench::tests::menus:: --skip looks_like
```

In an isolated consumer, compare Spurwerk's `Table` and `ContextMenu`
with Flieder's `Collection` and `Bar`. Use the host's bundled translations,
Noto fonts and reduced motion. The 108 pairs covered de-DE and en-GB,
the five supplied themes and a personal accent based on Dimmed, at
1, 1.5 and 2 pixels per point with 100%, 200% and 300% text.

Both tables retained the requested key across idle frames. Shift+F10
followed by Enter chose Copy on key 10. A secondary click on the second
row followed by a click on Delete chose key 20. The Menu key and Escape,
an outside click and a round trip with Ctrl+3 and Ctrl+1 left no
pending action. Enter on return sent no further menu event. AccessKit reported
both translated commands within the viewport in every case.
The checks used simulated input. Repeat the comparison against the stable
package before adoption.
