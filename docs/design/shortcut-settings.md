# Finding and changing a shortcut

The [executable example](../../crates/flieder-egui/examples/shortcut_settings.rs)
uses a settings page, a search field and a recorder. It exercises keyboard
navigation and verifies the accepted binding without opening a native window.

```powershell
cargo run --locked -p flieder-egui --example shortcut_settings
cargo test --locked -p flieder-egui --test page_list --test search_field --test shortcut_field
```

All three controls use the default features. Use unique IDs independent of
the current language, list order and selected theme. Supply the active
[theme and translations](../hosting.md) each frame.

## Choose a settings page

Call `Choices::pages(ui, selected, minimum_width, draw)` with a stable key
for each page. The minimum refers to the content column at normal text
size in logical points. The control measures the translated tabs and scales
the required space with the control font. Draw the current page in the
closure and store a returned key for the next frame.

The vertical tab list has one keyboard stop. Up and Down wrap and skip
disabled entries. Home and End reach the first and last available page.
AccessKit links the selected tab to its named panel. In a narrow window
the [combo box](choice-popup.md) replaces the tabs. Widening the window
while its popup is open discards an unconfirmed highlight. Focus follows
the selector or stays inside the page.

## Filter immediately and announce the count

Use `Field::search` for a bare single-line editor. For result navigation
call `Field::search_with_results(ui, id, label, query, clear, summary)`.
The editor has the `SearchInput` role. Supply the translated result count
every frame. The polite status keeps the previous message until 500 ms
after the most recent edit. The search string stays in the application.

| Event | Host action |
| --- | --- |
| `SearchEvent::Changed` | Apply the edited query immediately and refresh the count. |
| `SearchEvent::EnterResults` | Move focus to the first result if one exists. |
| `SearchEvent::Left` | Continue outside the empty search. |

The named clear action appears only for a non-empty query. It restores
focus to the editor. Escape clears a non-empty query before leaving it.

## Capture a binding

Use `ShortcutField::new(id, label, prompt).with_error(error)` with a
translated name, recording instruction and optional correction. Pass the
formatted current binding, including a label for an unassigned command,
and a validator to `show`. Run the recorder before dispatching application
shortcuts. The host can normalise platform-specific combinations, reject
conflicts and translate errors.

- A click or keyboard activation starts recording. Modifier keys alone
  leave the prompt visible. Copy, Cut and Paste events supply the primary
  modifier with C, X or V. Clipboard content never reaches the validator.
- `ShortcutEvent::Recorded(value)` carries the validated host value.
  `Rejected(error)` carries the host error. Plain Delete and Backspace
  return `Cleared` even when a focused recorder is idle.
- Tab, focus loss and cancellation preserve the binding. Escape and macOS
  Command+Period cancel an active recording. The host decides whether to
  persist changes when the [form](form-dialog.md) is accepted.

## Related examples

The [print settings example](../../crates/flieder-egui/examples/print_settings.rs)
combines wrapped radio choices, a slider with whole-step page jumps and a
named task. [Settings and feedback](settings-and-feedback.md) covers
switches, checkboxes and notices with one or more answers.

```powershell
cargo run --locked -p flieder-egui --example print_settings
cargo run --locked -p flieder-egui --example editable_form
cargo run --locked -p flieder-egui --example settings_and_feedback
```
