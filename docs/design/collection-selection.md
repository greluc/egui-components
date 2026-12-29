# Host-controlled table selection

Keep one `collections::State` per view. Give `State::set_rows` stable object keys in
display order. Use `State::focus` when the host changes the cursor. Calling it on
every frame would restart a range at its moving end.

Use `Collection::show` for selections managed by the view. For a selection shared
across views, use `Selection::Multiple` and supply the host's membership test.
Only rendered rows need that test. Rows and cells expose the same selection to
AccessKit, including after scrolling.

```rust
let outcome = Collection::table(id, label, &columns)
    .removable()
    .with_menu()
    .show_external(ui, state, |key| selected.contains(&key), text);

if let Some(menu) = outcome.menu {
    *menu_target = Some(menu.key);
}
let command = Bar::new(menu_id, actions_label, &items).context_menu_at(
    ui,
    &outcome.response,
    outcome.menu.map(|menu| menu.place.anchor()),
);
```

Supply localised column names, actions and cell text. Keep the menu target until
the command or dismissal, and check that it still exists before acting. Call
`context_menu_at` every frame with the same opener and menu ID. A secondary click
targets the pointed row. Shift+F10 and the Menu key target the visible part of the
active row. An AccessKit menu request on a cell targets its row. Opening a menu
leaves selection unchanged.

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

## Consumer checks

Run `cargo test --locked -p flieder-egui --test collection_selection --test collections --test navigation`.
The [public tests](../../crates/flieder-egui/tests/collection_selection.rs) cover
the shared selection, filtered ranges, virtual rows and the live menu.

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
