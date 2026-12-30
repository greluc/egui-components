# Tracks and playback

## Choose three distances

`Scale::try_new(range, step)` uses the same step for pointer input and
arrows. The automatic slider page is a tenth of the span, at least one
step. Use `with_step_aligned_pages()` to round that automatic distance
to whole steps. `Scale::try_with_steps(range, drag, step, page)` supplies
all three distances explicitly and takes precedence over that rounding.

Each distance must be finite, positive and representable at the endpoints.
The drag grid must fit inside the interval. Keyboard steps and page
jumps can exceed the interval. The result stops at either end. Arrow
keys and AccessKit Increment and Decrement share the small step.
Page Up and Page Down use the announced jump. Home and End reach the
endpoints. Keep units and translated value text in the host.

```rust
use egui::{Id, InnerResponse, Ui};
use flieder_egui::design::Palette;
use flieder_egui::inputs::{InvalidScale, Scale, Slider};

fn level(ui: &mut Ui, current: f64, palette: &Palette)
    -> Result<InnerResponse<Option<f64>>, InvalidScale>
{
    let scale = Scale::try_with_steps(0.0..=1.0, 0.001, 0.1, 0.25)?;
    Ok(Slider::new(Id::unique("level"), "Level", scale)
        .vertical()
        .touch_thumb()
        .colours(palette.border, palette.accent, palette.text)
        .show_with_response(ui, current, |value| format!("{:.1} %", value * 100.0)))
}
```

By default the density and current style determine the dimensions and
colours. `touch_thumb()` reserves at least 48 logical points for both
the grip and its hit area. Leave room for travel along the main axis.
Resolve track, fill and grip colours from the active palette on each pass.
Disabled controls retain the theme's disabled colours. Check contrast
against the actual background, including system high contrast colours.

Use `output.response` for the actual focus target and `output.inner` for
a proposed value. `show_phased_with_response` returns the same target
with a reversible change. Keep supplying the confirmed value while
previewing. Accept one commit on release or restore the confirmed value
on `Change::Revert`. The shorter `show` and `show_phased` calls still
return only the value or change.

## Place the readout in the host

Use `external_labels()` when a panel already shows the caption and value.
This draws only the track. The accessible name, formatted value and units
remain on the slider. Supply the same localised formatter used by the
panel. Keep a separate stop action reachable when resizing.

```rust
use egui::{Id, InnerResponse, Ui};
use flieder_egui::inputs::{InvalidScale, Scale, Slider};

fn speed(ui: &mut Ui, value: f64, available: f32, format: impl Fn(f64) -> String)
    -> Result<InnerResponse<Option<f64>>, InvalidScale>
{
    ui.label("Speed");
    ui.label(format(value));
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    Ok(Slider::new(Id::unique("speed"), "Speed", scale)
        .external_labels()
        .vertical()
        .touch_thumb()
        .length(available)
        .show_with_response(ui, value, format))
}
```

Reserve space for all other controls first. `length` is the full track
extent in logical points including both end positions of the thumb.
It has a minimum of two thumb diameters. Non-positive or non-finite
values restore automatic sizing. Omit `vertical()` to place the same
slider horizontally. If the track cannot fit, rearrange the panel while
keeping the stop and other protected actions independently reachable.

## Seek through a short recording

```rust
use egui::{Id, Ui};
use flieder_egui::inputs::{InvalidScale, Scale};
use flieder_egui::preview::{Playback, PlaybackResponse, Timeline};

fn player(ui: &mut Ui, position: f64, level: f64)
    -> Result<PlaybackResponse, InvalidScale>
{
    let track = Timeline {
        scale: Scale::try_with_steps(0.0..=0.5, 0.001, 1.0, 5.0)?,
        name: "Position",
        position,
        format: &|t| format!("{t:.3} s"),
        seekable: true,
    };
    Ok(Playback::new(Id::unique("sample"), "Play", "Repeat")
        .volume("Volume", level, &|v| format!("{:.1} %", v * 100.0))
        .try_volume_steps(0.001, 0.1, 0.25)?
        .show_with_response(ui, false, false, Some(track)))
}
```

The example can preview 0.25 seconds even though a single arrow step
covers the recording. The normalised volume defaults to a 0.01 step and
a 0.1 page. Use `PlaybackResponse::request` for the command and
`timeline` and `volume` for the optional responses. Pass `None` if
duration is unknown. A changed scale or removed timeline cancels a
pending seek with `Transport::Seek(Change::Revert)`. Give unrelated
recordings distinct view identities and clear any host preview when
switching sources.

The [step tests](../crates/flieder-egui/tests/track_steps.rs),
[playback tests](../crates/flieder-egui/tests/timeline_steps.rs) and
[grip tests](../crates/flieder-egui/tests/thumb.rs) exercise synthetic
keyboard, pointer, touch and accessibility input. Check physical touch
and native announcements on the target platform.
