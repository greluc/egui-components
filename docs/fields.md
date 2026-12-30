# Responsive field rows and editor targets

## Align a form

Captions start above the control. Use `side_label()` for an individual field
or give all rows the same `LabelPosition::Column` in the same available width.
The fraction applies after the horizontal gap. The following example gives
40% to captions. Use `0.6` for wide captions with short values.

```rust
use egui::{Id, KeyboardShortcut, Ui};
use flieder_egui::LabelPosition;
use flieder_egui::inputs::{Choice, Choices, Edit, EditOutput, Number, ShortcutEvent, ShortcutField};

struct Decisions {
    note: EditOutput,
    side: Option<u8>,
    shortcut: Option<ShortcutEvent<KeyboardShortcut, ()>>,
}

fn rows(ui: &mut Ui, draft: &mut String) -> Decisions {
    let labels = LabelPosition::Column(0.4);
    let note = Edit::new(Id::unique("note"), "Note")
        .label_position(labels)
        .multiline(2)
        .show_editor(ui, draft, "");
    Number::unbounded(Id::unique("height"), "Height")
        .label_position(labels)
        .unit("mm")
        .read_only(ui, 12.5, |n| n.to_string());
    let sides = [Choice::new(0, "Left"), Choice::new(1, "Right")];
    let side = Choices::new(Id::unique("side"), "Side", &sides)
        .label_position(labels)
        .combo(ui, 0);
    let shortcut = ShortcutField::new(Id::unique("binding"), "Shortcut", "Record")
        .label_position(labels)
        .show(ui, "F8", Ok::<KeyboardShortcut, ()>);
    Decisions { note, side, shortcut }
}
```

The layout applies to `Field`, `Edit`, `Number`, `Choices` combo boxes and
`ShortcutField`. It also works with selectable read-only and multiline text.
Use a finite fraction strictly between zero and one. An invalid share, an
oversized caption or insufficient width stacks that row. The minimum
remaining width is the larger of the preferred combo width and interaction
width. Each row keeps its original identity and label association.
Leave room for the focus outline on all sides.

## Focus, selection and errors

`Edit::show` returns the validation event. `show_response` also reports an
explicit single-line submission, including unchanged text. `show_editor`
returns that decision, the focusable response and input-limit feedback.
Use `target()` on `Edit`, `Number` or `Suggestions` to address the editor
before drawing. The same target survives translation and changes to layout.

```rust
use egui::text::{CCursor, CCursorRange};
use egui::{Id, Ui};
use flieder_egui::inputs::{Edit, EditOutput};

fn pattern(ui: &mut Ui, draft: &mut String, saved: &str, entering: bool) -> EditOutput {
    let field = Edit::new(Id::unique("pattern"), "Pattern")
        .side_label()
        .char_limit(64);
    if entering {
        let target = field.target();
        target.request_focus(ui.ctx());
        target.select(ui.ctx(), CCursorRange::one(CCursor::new(0)));
    }
    field.show_editor(ui, draft, saved)
}
```

Request focus once when entering the form. Query `target.has_focus(ui.ctx())`
or read the latest selection with `target.selection(ui.ctx())`. Indices use
Unicode scalar positions. Pass a range valid for the replacement draft.
`CCursorRange::two(start, end)` selects text. A focused field reveals its
outline and correction when focus arrives, the message changes or the
layout resizes. This includes `ShortcutField::with_error` in a host
`ScrollArea`. Pass the current correction on every frame. Leave room inside
the scroll area for the outer focus ring. When the message exceeds the
viewport, the editor stays at the start of the correction. The reader can
scroll to its last line without the field snapping back. Avoid issuing
another scroll request for just the editor.
The [nested scroll test](../crates/flieder-egui/tests/editor_focus.rs)
covers forward and reverse Tab at 225% text size.

## Limit text

Without `char_limit` the editor imposes no extra length limit. A limit counts
Unicode scalar values, so a combining mark occupies one slot. During typing,
paste, selection replacement and IME composition, the editor first frees the
selected slots, then accepts the longest prefix that fits. The unselected
suffix remains intact. A zero limit permits deletion. Setting a shorter
limit leaves existing host text intact until edited. Validate saved data
and replacements made outside the editor in the host.

`EditOutput::rejected` signals a rejected portion of input in that pass,
independently of `decision.event` and `decision.submitted`. A preedit and its
commit can each report rejection. Composition alone never submits the form.
Use the normal editor for undo. Escape restores its saved draft.

For masked input use `field.masked_editor(ui, buffer)`. It returns the same
feedback, obscures the display and clears native undo history after each
draw. The caller owns the buffer and clears or restores it on
`EditEvent::Revert`. Avoid recording the draft in diagnostics or validation
messages. The short `masked` call still returns just the decision.

## Adjust a number

`Number::unbounded` remains a text input and `Number::new` takes a bounded
`Scale`. A finite positive step enables unbounded spin behaviour.

```rust
use egui::{Id, InnerResponse, Ui};
use flieder_egui::inputs::{InvalidScale, Number, NumberEvent};

fn length(ui: &mut Ui, draft: &mut String, current: Option<f64>)
    -> Result<InnerResponse<Option<NumberEvent>>, InvalidScale>
{
    let field = Number::try_stepped(Id::unique("length"), "Length", 0.5)?
        .unit("mm")
        .placeholder("Mixed")
        .side_label();
    Ok(field.show_response(ui, draft, current, |s| s.parse().ok(), |n| n.to_string()))
}
```

Use `response` for focus and `inner` for the event. The existing `show`
and `show_optional` calls continue to return only the event. Format and
parse the number without a separate unit. Only the host accepts a commit.
A mixed or empty value supplies no start for a step until a valid number is
typed. Arrow Up and Arrow Down move by one step, Page Up and Page Down by
ten. AccessKit reports the same small step and page increment and leaves
the bounds unset. Read-only values expose no editing actions. A result
outside finite floating-point values is ignored.

An immutable field can display an absent or mixed value without inventing
a number. The placeholder also supplies its accessible value. Only a
confirmed, finite measurement invokes the formatter. Keep editable drafts
in host state across layout, language and focus changes.

```rust
use egui::{Id, Response, Ui};
use flieder_egui::inputs::Number;

fn measurement(ui: &mut Ui, current: Option<f64>) -> Response {
    Number::unbounded(Id::unique("length"), "Length")
        .placeholder("Mixed")
        .unit("mm")
        .read_only(ui, current, |value| value.to_string())
}
```

## Integration checks

Before replacing a host adapter, run its localised form at its smallest
window size, with a large font and a system contrast palette. Check the
keyboard and accessibility tree across a language switch. Remove manual
label columns, draft truncation, duplicate step handling and private ID
derivation once the host tests pass. Keep parsing, localised messages,
persistence and final validation with the caller. The automated checks
cover simulated input and AccessKit. Verify speech, IME behaviour and
physical input on each supported desktop separately.
