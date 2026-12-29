# Long values in a combo box

Pass stable keys and translated strings to [Choices](../../crates/flieder-egui/src/inputs/choices.rs).
Use an optional access key unique to the current view and language.
The host retains the committed key until `combo` returns a choice.

```rust
use egui::{Id, Key, Ui};
use flieder_egui::inputs::{Choice, Choices};

fn view(ui: &mut Ui, current: &mut u8) {
    let items = [Choice::new(1, "Übergang"), Choice::new(2, "Übersicht Ost")];
    let field = Choices::new(Id::unique("view"), "Ansicht", &items).access_key(Key::A);
    if let Some(key) = field.combo(ui, *current) {
        *current = key;
    }
}
```

Alt+A opens this list at the current choice. The focused field also accepts
Space, Enter and Alt+Down. Arrows, Home, End and a typed prefix move the
preview past unavailable options. Typing `über` and then `s` within one
second finds *Übersicht Ost*. A longer pause or reopening clears the prefix.
Enter or a click confirms. Escape and Tab cancel and return focus to the field.
On macOS, Command+full stop (⌘.) does the same. Handle dialog shortcuts
after drawing the fields. An open list consumes the first press and discards
its preview. The next press reaches the dialog. Windows and Linux leave
Ctrl+full stop available to the host. A simulated platform must agree with
`Context::os()`. Use `Harness::builder().with_os(OperatingSystem::Mac)`
in egui_kittest.

The field and list wrap values at the host's text size, preserving line breaks.
Oversized values scroll vertically. Allow space for the label, a complete target
and focus clearance. Put a longer form in a scrolling work area. The popup
is bounded by the window's content area. AccessKit reports its bounds, the
full value, access key, expanded state and a single selected preview. See
[input controls](inputs.md) for the AT-SPI profile.

[Public tests](../../crates/flieder-egui/tests/choice_popup.rs) cover German
at 300% text size in a 400 × 300 point window at two pixels per point, all
four modes and optional Noto Sans. They inspect egui's AccessKit tree.
Check native speech separately in each host.

## Profile hints and repeated choices

Pass the translated hint for each combo box on every frame. As with
`Field::with_hint`, it wraps below the control and supplies its AccessKit
description. Pass `None` when the condition clears to remove both together.
This needs no optional feature.

The host owns the profile key and mode. Confirming the current profile
returns `Some(current)`. Compare stable keys before applying a profile
default so that confirming the same key preserves a personal mode.

```rust
use egui::{Id, Ui};
use flieder_egui::design::Mode;
use flieder_egui::inputs::{Choice, Choices};

fn profile(
    ui: &mut Ui,
    current: &mut u8,
    mode: &mut Option<Mode>,
    label: &str,
    items: &[Choice<'_, u8>],
    hint: Option<&str>,
) {
    let field = Choices::new(Id::unique("profile"), label, items).with_hint(hint);
    if let Some(next) = field.combo(ui, *current)
        && next != *current
    {
        *current = next;
        *mode = None;
    }
}
```

In this example `None` selects the profile default. Give the mode field
its own ID and hint. The [profile tests](../../crates/flieder-egui/tests/choice_profiles.rs)
check both fields with 300% system text, including the painted hints,
their descriptions and the selected mode after a repeated confirmation.

## Spurwerk comparison

An isolated Windows harness used #396 (`c856b6ba`) and #397 (`3c8d9be5`)
with their respective `spwk-theme` crates, Noto Sans faces and de-DE and
en-GB settings catalogues. At 640 × 1152 points, two pixels per point,
300% text, Touch density and reduced motion, it simulated macOS cancellation
after arrow navigation in each field. All 48 cases passed across five bundled
palettes including Dimmed and a personal profile in each branch. Four further
cases switched the personal profile from its default to light high contrast.
Both localised hints and descriptions disappeared and confirming the same
profile kept the chosen mode. Native key handling and speech need host checks.

### Long values in earlier exports

An isolated Windows harness passed 24 cases at the same size, zoom and text
scale. It opened the theme and scale fields in de-DE and en-GB for each of
the five palettes in #396 (`76d7ee0c`, including Dimmed) and the one bundled
palette in #397 (`50d6513c`, Dark).

For each export, build its own `crates/theme` and use `default_theme` plus
`bundled_themes` where available. Map the resolved colours into a Flieder
palette, install the export's Noto Sans Regular and SemiBold with
`typography::install_host` and load each language's `settings.ftl` with
`Options::isolate` set to false as in the host. Use the localised theme
names and format `settings-scale-percent` for all eight steps from 80 to 200.
The check covered opening via Alt, window bounds, focused and selected
options, prefix navigation to 200%, Enter and focus restoration. It used
the public Flieder control in egui_kittest outside the product.
