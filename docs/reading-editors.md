# Reading columns and suggestion editors

## Standalone headings and labels

Use `reading::heading` and `reading::label` for static localised text.
Both wrap to the available width and preserve the original source for
copying. The heading uses the host's heading style and exposes the
heading role. Pass a string or a single styled `RichText` value.

```rust
use egui::{RichText, Ui};
use flieder_egui::reading;

fn status(ui: &mut Ui, title: &str, description: &str) {
    reading::heading(ui, title);
    reading::label(ui, RichText::new(description).strong());
}
```

Replace direct calls to `ui.heading` and `ui.label` where mixed scripts
or right-to-left translations need the [shared reading order](design/egui.md#bidirectional-notices-and-actions).
Keep the host's alignment, font fallbacks and original translations.
An update to the dependency alone leaves direct egui calls untouched.

## Read long lines

`Lines::show` and `Lines::show_with` retain the single vertical row index.
Pass `None` to leave vertical scrolling alone. Each lane starts at the left
and keeps its own horizontal offset. `show_named` adds a translated
accessible name for each lane in reading order. Give every view its own
stable ID. Keep the same ID across translations and content updates.

```rust
use egui::{Id, Ui};
use flieder_egui::reading::{Column, Line, Lines};

fn compare(ui: &mut Ui, right_x: Option<f32>) -> Option<Column> {
    let rows = [["North", "Nord"], ["South", "Süd"]];
    let lines = Lines::new(Id::unique("directions"), rows.len()).paired();
    let view = right_x.map_or(lines, |x| lines.horizontal_offset(1, x));
    view.show_named(
        ui,
        None,
        &["Source", "Translation"],
        |row, side| Some(Line::new(row.to_string(), rows.get(row)?.get(side)?)),
        |_, _, _| {},
    );
    lines.column(ui.ctx(), 1)
}
```

Read `column` after drawing. An unavailable lane has no result. The
`Column` exposes its stable focus `id`, clamped `offset`, `viewport_width`,
`content_width` and horizontal `limit()` in logical points. Content
width describes the currently built rows, including their gutters. The
view never scans a whole file to find its widest line. A new range of
shorter rows can therefore reduce the limit.

Supply a finite `horizontal_offset` once for a host jump. The view clamps
it to the measured width. A new measurement can require another paint.
Tab moves between columns. Left and Right move by one monospace line
height. Home and End reach the horizontal limits. Keys at the boundary,
modified keys and vertical commands stay available to the surrounding
view. AccessKit exposes horizontal scroll actions in each available
direction. Text selection and context menus still use the per-line
response in the last callback.

## Complete a draft

`Suggestions::show` still returns `Option<Completion<K>>`. By default the
editor grows with the draft and the list shows plain captions. Use
`show_response` to obtain the interactive `response`, current `selection`,
primary `caret` rectangle in screen points and optional `event` together.

```rust
use egui::text::{CCursor, CCursorRange};
use egui::{Id, Ui};
use flieder_egui::inputs::{Annotation, Completion, Proposition, Suggestions};

fn complete(ui: &mut Ui, draft: &mut String) -> Option<Completion<u8>> {
    let items = [Proposition::new(1, "Blue").detail("Colour")];
    let marks = [
        Annotation::highlight(0, "Bl"),
        Annotation::error(2, "eu", "Check the spelling"),
    ];
    let editor = Suggestions::new(Id::unique("colour"), "Colour name")
        .max_height(120.0)
        .annotations(&marks);
    let output = editor.show_response(ui, draft, &items, "One result");
    if output.event == Some(Completion::Accept(1)) {
        "Blue".clone_into(draft);
        let cursor = CCursor::end_of_str(draft);
        editor.target().select(ui.ctx(), CCursorRange::one(cursor));
    }
    output.event
}
```

The example replaces the entire draft. In an application refresh the
candidates after acceptance and empty the list on dismissal. Keep each
candidate key unique and stable across updates. A replacement at the
same position cannot inherit a pointer press. Clicking inside the popup
keeps the editor focused. Clicking outside or pressing
Escape dismisses the list. Tab and Enter choose the active option.
Command+Enter, including Ctrl+Enter on Windows, requests submission.
Composition events take priority over these shortcuts until composition
ends or the editor loses focus.

- `max_height` accepts a positive finite height in logical points. Reserve
  space for the label, any correction and the actions separately. Call
  `scroll_to_cursor()` on the next draw after moving the caret. Normal
  typing already follows the caret.
- `target()` exposes the same `EditorTarget` as text and number fields.
  Request or query focus with `request_focus` and `has_focus`. Read the
  stored range with `selection` or set the next range with `select`.
  Prefer the clamped range in `SuggestionResponse` for current text.
- Positions count Unicode scalar values from zero. Each annotation spans
  the supplied text starting there. Pass complete grapheme clusters,
  including combining marks. Empty spans, mismatched text, out-of-range
  starts and errors with blank messages are ignored. The host tracks the
  document revision and refreshes spans when identical text changes
  meaning. Errors appear underlined, with a visible correction linked to
  the editor. Corrections use the text after the current edit.
  `Proposition::detail` adds a translated description to the
  visible option and its AccessKit node.

## Integration checks

Run the [lane tests](../crates/flieder-egui/tests/reading_lanes.rs),
[editor tests](../crates/flieder-egui/tests/suggestions.rs),
[editor update tests](../crates/flieder-egui/tests/suggestion_updates.rs),
[keyboard and composition tests](../crates/flieder-egui/tests/desktop_fields.rs)
and [profile checks](../crates/flieder-egui/tests/reading_profiles.rs).
These use synthetic input and the AccessKit tree. Verify actual speech,
font coverage and platform input methods on each target system.

After accepting the new controls, remove duplicate horizontal key handlers,
popup focus exceptions and private editor ID lookups in the host. Retain
data revision checks, translations, candidate matching, replacements and
submission policy in the application.
