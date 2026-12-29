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
Use `group.radio_wrapped(ui, selected)` to place short options side by
side. Options wrap at the available width. A caption longer than one
row wraps within its own target. Arrows follow the original order across
row breaks. Use `group.radio(ui, selected)` for a single column.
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

For a discrete slider, use `Scale::try_new(0.0..=126.0, 1.0)?.with_step_aligned_pages()`.
The page keys, track clicks and AccessKit use a jump of 13 steps on this
scale. Starting at 50, Page Up reaches 63. Keep the unmodified scale for
an exact tenth of 12.6. A number field still pages by ten steps.

The [print settings example](../../crates/flieder-egui/examples/print_settings.rs)
combines a wrapping radio group and a discrete slider with
`progress::show_task(ui, fraction, name, status)`. Keep `name` stable,
provide a translated `status` for the visible caption and accessible
value, and pass a fraction between zero and one. AccessKit reports the
numeric percentage separately. Run it without a window using
`cargo run --locked -p flieder-egui --example print_settings`.

## Position previews and reversible sliders

These additions are available in the source checkout. The registry release
0.4.1 predates them. Use the same signed revision of the adapter and its
workspace dependencies, egui 0.38.1 and Rust 1.100 or later. Both controls
work without optional features. Supply localised text from the application,
including the value formatters. See the [host guide](../hosting.md).

### Accept or discard an edit

Pass the last confirmed value on every call. Keep any live side effect or
draft separate and key it by the same viewport and item identity. Both
`PositionPreview::show` and `Slider::show_phased` return `Option<Change<T>>`.

| Event | Host action |
| --- | --- |
| `None` | Leave any existing preview in place. |
| `Preview(value)` | Use the distinct temporary value. Keep the saved value intact. |
| `Commit { value, changed }` | Decide once whether to accept the complete proposal. If `changed` is true the final sample also supplied a new value. Apply it to a live preview if necessary. |
| `Revert` | Clear the draft and restore the confirmed value, including any external live effect. |

For a confirmation dialogue, keep only the proposed commit until the
decision. Accept by supplying the new confirmed value. To decline, clear
any external preview and continue to supply the original. Returning to the
starting value after a preview ends the gesture with `Revert`. A stationary
click on the thumb needs no write. A release outside the control uses the
bounded position from the release event itself.

Escape, window focus loss, loss of pointer capture, competing pointers and
disabling the control cancel the gesture. When removing a row or closing a
window, discard its host draft immediately and restore any live effect.
An absent control cannot emit an event. A gap in drawing expires capture.
Use a new instance key for a replacement, a reopened window or an external
reset during input, even if the name and value are identical. Keep keys
stable across translation, sorting and resizing. Never derive them from
the label or row number.

### Place a marker

`Position::new(x, y)` bounds finite coordinates to 0 through 1 and maps
each non-finite coordinate to zero. The top left of the area is the origin.
X increases rightwards and Y downwards in every language. Pass the inner
size in points, for example `egui::vec2(ui.available_width(), 160.0)`.
Negative and non-finite lengths become zero. Supply a short string or
styled `WidgetText`. The control measures the wrapped text, padding, minimum
target and any `marker_size` minimum. It clips oversized content to the
preview. Keep important copy available outside the clip as well.

Travel is the area size minus the measured marker size on each axis,
bounded below by zero. A primary press on the marker keeps the original
grab offset. A pointer move on an axis without travel yields zero on that
axis. Reflow and zoom alone leave the position untouched. The next movement
uses the current origin and travel. Supply finite platform pointer data to
egui before starting a pass.

Tab reaches the two labelled tracks in order. Left and Right adjust the
current fraction. Down increases the vertical coordinate. The step is
one percentage point. Home and End reach the limits. Enter proposes the
keyboard draft, Escape or leaving the axis discards it. Each accessible
slider exposes a fraction, its formatted value, limits and available
actions. An assistive adjustment commits directly. Finish an edit on one
axis before editing the other. The host can reset both coordinates to any
`Position` using an ordinary localised action.

### Choose slider behaviour

Keep `Slider::show` for immediate `Option<f64>` updates. Use `show_phased`
for distinct drag previews and a final decision. Keyboard, page clicks
and AccessKit adjustments propose a stepped value directly. For a control
that seeks from anywhere along the track, opt into `seek_on_press()`.
The initial press previews the target and subsequent movement follows
the pointer. Pressing the thumb still preserves the grab offset.

For a non-linear readout, keep the step number as the value and format
the converted magnitude with its units in the host. The same text is
painted and supplied to AccessKit alongside the numeric step.

Run the [two-instance consumer](../../crates/flieder-egui/examples/position_and_slider.rs)
with `cargo run --locked -p flieder-egui --example position_and_slider`.
It drives synthetic input without opening a window. Try the bilingual
[Studio form](integrations.md) for a native example.

The [position tests](../../crates/flieder-egui/tests/position_preview.rs)
and [slider tests](../../crates/flieder-egui/tests/slider_phases.rs) cover
event sequences. The [position layout](../../crates/flieder-egui/tests/position_display.rs)
and [slider rendering](../../crates/flieder-egui/tests/slider_display.rs)
checks inspect paint and AccessKit data. Mixed-script checks permit missing
glyphs with the harness fonts. Test fallback fonts, visual reading order,
native speech and platform capture separately on every shipped host.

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
