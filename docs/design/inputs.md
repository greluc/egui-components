# Input controls

Use the public [input module](../../crates/flieder-egui/src/inputs.rs) with egui
0.38.1 and the [resolved size](density.md) of the view. No optional feature is
required. Give each field a unique, stable viewport ID. Reuse it across
changes of language, palette and zoom. Supply the visible copy, draft,
validation policy, units and commands from the host.

Install `appearance::install` at context setup. Apply a `ViewTheme` or
`appearance::brand` before laying out controls. Leave clearance for the
focus ring inside any scroll clip. For a disabled control give a visible
reason. Keep a correction until a valid submission or cancellation.

## Text and corrections

`Field::new` accepts a native editor. Call `with_hint` and `with_error` to
connect its visible label, description and polite error message. The error
adds a shape, a border, the invalid state and an explicit error link.

```rust
use egui::{Id, Ui};
use flieder_egui::inputs::{Edit, EditEvent};

fn title(
    ui: &mut Ui,
    draft: &mut String,
    saved: &mut String,
    error: &mut Option<&'static str>,
) {
    let edit = Edit::new(Id::unique("title"), "Title")
        .hint("One line")
        .error(*error);
    match edit.show(ui, draft, saved) {
        Some(EditEvent::Commit) if draft.trim().is_empty() => {
            *error = Some("Enter a title.");
        }
        Some(EditEvent::Commit) => {
            saved.clone_from(draft);
            *error = None;
        }
        Some(EditEvent::Revert) => *error = None,
        _ => {}
    }
}
```

Initialise the draft from the saved value. A single-line editor accepts
Enter without surrendering focus. An IME pre-edit or commit keeps that
Enter away from form submission. Escape restores the saved value. Leaving
a changed field requests validation. `multiline(rows)` accepts line breaks.
For selectable text use `Edit::read_only`, which allows copying without
exposing a value-changing action.

## Choices

```rust
use egui::accesskit::Toggled;
use egui::{Id, Ui};
use flieder_egui::inputs::{self, Choice, Choices};

fn preferences(ui: &mut Ui, colour: &mut u8, visible: &mut Toggled) {
    if let Some(next) = inputs::check(ui, Id::unique("all"), "Show all", *visible) {
        *visible = next.into();
    }
    let options = [Choice::new(1, "Blue"), Choice::new(2, "Green")];
    let group = Choices::new(Id::unique("colour"), "Colour", &options);
    if let Some(next) = group.radio(ui, *colour) {
        *colour = next;
    }
}
```

`Toggled::Mixed` exposes a bar and switches to checked on activation.
Radio groups have one Tab stop. Arrows select and move focus in one step.
Use `Choice::disabled()` to retain unavailable values. Use
`group.combo(ui, selected)` for a drop-down with the same keys. Space,
Enter and Alt+Down open at the current choice. Arrows and typing move the
preview. Enter or a click confirms. Escape and Tab cancel. The list
scrolls after twelve ordinary rows or earlier in a short window.

## Values and units

```rust
use egui::{Id, Ui};
use flieder_egui::inputs::{InvalidScale, Number, NumberEvent, Scale, Slider};

fn width(
    ui: &mut Ui,
    draft: &mut String,
    value: &mut f64,
    error: &mut Option<&'static str>,
) -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=100.0, 0.5)?;
    let format = |n: f64| format!("{n} mm");
    let parse = |s: &str| s.strip_suffix(" mm").unwrap_or(s).parse().ok();
    let number = Number::new(Id::unique("width"), "Width", scale).error(*error);
    match number.show(ui, draft, *value, parse, format) {
        Some(NumberEvent::Commit(next)) => {
            *value = next;
            *error = None;
        }
        Some(NumberEvent::Invalid(_)) => *error = Some("Enter 0 to 100 mm."),
        Some(NumberEvent::Revert) => *error = None,
        _ => {}
    }
    let slider = Slider::new(Id::unique("adjust"), "Adjust width", scale);
    if let Some(next) = slider.show(ui, *value, format) {
        *value = next;
        *draft = format(next);
        *error = None;
    }
    Ok(())
}
```

Use the application's unit converter and formatter for the active locale.
Initialise the numeric draft with the formatted value. For nullable fields
the host can handle `NumberError::Empty` as a clear request. Keep the
accepted value within the finite scale. Up and Down step the typed value.
Page Up and Page Down take ten steps. A slider also supports Left and Right,
Home and End. Its page increment is one tenth of the span, with a minimum
of one step. Dragging starts only on the thumb. A track click moves towards
the pointer by up to one page. Use `.vertical()` to increase upwards.

## AccessKit and AT-SPI

| Control | AccessKit tree | AT-SPI check |
| --- | --- | --- |
| Closed combo | Named `ComboBox`, value and expanded state | The Linux default `Bridge::AtSpi` adds a single selected `MenuListOption` keyed by choice. Other targets use `Bridge::Native`. |
| Open combo | Named `ListBox` and `ListBoxOption` children. Selection follows focus. | The additional closed child disappears. Verify list name, count and the focused item with Orca. |
| Number | One `SpinButton` with bounds, step, numeric value and unit-bearing text | Verify whether the deployed bridge passes the unit. |
| Slider | One `Slider` with a separate passive readout and numeric and text values | Check value, percentage and unit announcement independently. |

Both bridge profiles are exercised in [choice tests](../../crates/flieder-egui/tests/input_choices.rs).
Use `Choices::bridge` to test a specific adapter. The
[value tests](../../crates/flieder-egui/tests/input_values.rs) check both numeric
and formatted properties including unit conversion, keyboard, pointer
and assistive actions. The [editor tests](../../crates/flieder-egui/tests/inputs.rs)
exercise relabelling during composition, selection and correction semantics.

These checks observe the AccessKit tree using synthetic events. Verify
actual speech separately with each shipped adapter, including Orca on
Wayland and Xorg. Check the [combo bridge issue](https://github.com/AccessKit/accesskit/issues/824)
and [numeric text support](https://github.com/AccessKit/accesskit/pull/891)
before changing the Linux profile. Recheck native IME behaviour,
physical touch and platform text editing in the consuming application.
