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

## Spurwerk comparison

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
