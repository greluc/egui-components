# Editable forms

Use [`dialog::form`](../../crates/flieder-egui/src/dialog/form.rs) for a
host-owned draft with a separate action area. Use `dialog::preview` for
read-only material and `dialog::decide` for a list of choices. All three
work with the default features.

## Open, validate and apply

Call the dialog every frame with the same opener response, including
frames where `open` is false. Use distinct command keys and stable field
IDs. Supply translated labels in the order appropriate to the platform.
Pass the resolved palette to `Choice::primary`. Include a
`Choice::cancel` even when the form has no editable fields.

1. Copy the application value into a working model when the opener fires.
2. Draw the [input controls](inputs.md) in the body closure. Handle
   `EditEvent` and `NumberEvent` against the working model. Return
   `true` only if all values are valid after handling those events.
3. On `Outcome::Chosen(key)`, execute the matching command once. Only a
   command that saves the form should apply the working model. Discard
   it on cancellation or `Outcome::Dismissed`. Keep it for
   `Outcome::Pending`.

The first enabled `Field` receives focus. A form without an enabled field
starts on Cancel. A destructive choice also starts the form on Cancel
and suppresses the default. Tab and Shift+Tab move within the modal.
The body scrolls to include a newly focused field, its outline and any
correction. Keep action labels short enough for the available height.

Enter in a single-line `Edit` or `Number` asks the host to accept a changed
draft before activating the first safe primary choice. A visible field
error, an invalid number, IME composition or a failed host check blocks
submission. In a multiline editor Enter inserts a line break. A click
outside the dialog leaves it open.

Escape and, on macOS, Command+Period first close an open choice list or
restore the active editor's last accepted value. Repeating the command
dismisses the form and returns focus to the opener.

## Optional and mixed numbers

Use `Number::show` for a required initial value. For `show_optional`, pass
`Some(value)` and the formatted draft for a known number. For `None`, start
with an empty draft and supply a localised `placeholder`, for example
“Not set” or “Mixed”. The application knows which meaning applies. The
placeholder remains separate from the editable text and is exposed as
the accessible value without a numeric zero.

| User input | Event |
| --- | --- |
| Leave the original draft unchanged | `None` |
| Submit zero | `Some(NumberEvent::Commit(0.0))` if within the scale |
| Delete and submit with `clearable()` | `Some(NumberEvent::Cleared)` |
| Delete and submit without `clearable()` | `Some(NumberEvent::Invalid(NumberError::Empty))` |
| Cancel an edit | `Some(NumberEvent::Revert)` |

After a clear, supply `None` and the translated empty-state placeholder.
Provide the parser, decimal convention, formatter and units. A step uses
the typed number when available. With no starting value, an empty draft
has no increment or decrement action.

Run the [editable form example](../../crates/flieder-egui/examples/editable_form.rs)
with `cargo run -p flieder-egui --example editable_form`. It submits an
explicit zero and checks focus restoration without opening a native window.
See the [keyboard tests](../../crates/flieder-egui/tests/form_dialog.rs),
[large-text checks](../../crates/flieder-egui/tests/form_scroll.rs) and
[optional number tests](../../crates/flieder-egui/tests/optional_number.rs).
