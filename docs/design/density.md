# Control size

Control size is a personal preference. A narrow window can still need
large touch targets. `Viewport::Compact` describes available space and
`Density::Compact` describes controls. Keep the two decisions independent.

## Resolve the saved preference

Start with **Comfortable** (36 points) whenever touch input is unconfirmed.
A dense desktop application can set Compact as its desktop default. Passing
Touch as that default still resolves to Comfortable on a desktop. The
[decision](../adr/0013-touch.md) applies to all Flieder applications.

| Confirmed capabilities | Automatic | Compact | Comfortable | Saved Touch |
| --- | --- | --- | --- | --- |
| Unknown or precise only | Desktop default | Compact | Comfortable | Desktop default |
| Touch and precise (Hybrid) | Touch | Compact | Comfortable | Touch |
| Touch with no known precise pointer | Touch | Touch | Touch | Touch |

A current platform report or direct contact can establish touch. Treat
absent or ambiguous evidence as `Capabilities::Unknown`. A small window,
a touchpad acting as a mouse, a large font and a coarse pointer alone
cannot establish it. Keep the saved choice separate from the current
device report. Restore it when the required input returns. On a confirmed
hybrid, mouse movement alone leaves touch available.

Pass the same desktop default and capabilities to the picker and resolver.
Keep the preference independent of colour, motion, language, contrast and
zoom. See [input changes](input-switching.md) for the first contact and
[web integration](../../web/README.md#resolve-control-size) for HTML.

```rust
use flieder_egui::design::{Capabilities, DensityPreference as Choice};
use flieder_egui::{Density, Motion, appearance, density_picker};

fn restore(key: Option<&str>) -> Choice {
    match key {
        Some("compact") => Choice::Compact,
        Some("comfortable") => Choice::Comfortable,
        Some("touch") => Choice::Touch,
        _ => Choice::Automatic,
    }
}

fn settings(
    ui: &mut egui::Ui,
    key: &mut Option<&'static str>,
    devices: Capabilities,
    label: impl Fn(Choice) -> &'static str,
) {
    let saved = restore(*key);
    let desktop = Density::Comfortable;
    let size = saved.resolve(devices, desktop);
    appearance::layout(ui.style_mut(), size, Motion::Reduced);
    if let Some(next) = density_picker::show(
        ui, egui::Id::unique("density"), "Control size",
        saved, devices, desktop, label,
    ) {
        *key = match next {
            Choice::Compact => Some("compact"),
            Choice::Comfortable => Some("comfortable"),
            Choice::Touch => Some("touch"),
            _ => None,
        };
        ui.ctx().request_repaint();
    }
}
```

Read the key on start-up, persist a changed key, and delete it to reset
to Automatic. Without touch the picker disables the Touch option, skips
it during keyboard navigation and shows the desktop result, for example
**Automatic · Comfortable**. It leaves a stored Touch choice intact. On a
confirmed hybrid the automatic label reads **Automatic · Touch**.
Supply the group name and all copy from the host's catalogue. In a full
application apply the resolved size to both styles before creating panels, preserving each view's palette and
motion policy. Studio demonstrates this in **Theme → Control size**.

## Gallery previews

Use [`density_picker::preview`](../../crates/flieder-egui/src/density_picker.rs)
with the same arguments as `density_picker::show`, replacing the saved
preference with a `segmented::Preview`. Likewise `segmented::preview`
accepts the same options and kind as `segmented::show`. Both require
only the base adapter.

```rust
use flieder_egui::design::{Capabilities, DensityPreference as Choice};
use flieder_egui::segmented::{Preview, PreviewState};
use flieder_egui::{Density, density_picker};

fn example(ui: &mut egui::Ui, devices: Capabilities, name: &str,
           label: impl Fn(Choice) -> &'static str) {
    let sample = Preview {
        selected: Choice::Automatic,
        target: Choice::Compact,
        state: PreviewState::Focused,
    };
    density_picker::preview(ui, egui::Id::unique("keyboard"), name, sample,
        devices, Density::Comfortable, label);
}
```

Give each sample a distinct ID and a localised name describing the
illustrated state. The target receives the feedback, the selected option
keeps its indicator. Unavailable options remain disabled. Other enabled
options appear at rest, including when the target key is absent.
The read-only group exposes full names and selection through AccessKit
with unavailable radio buttons. It has no tab stop, returns no command
and never scrolls to the illustrated focus. Use `show` with separate
example state for practice.

Run the [native gallery](../../crates/flieder-egui-integrations/examples/density_gallery.rs)
with `cargo run --locked -p flieder-egui-integrations --features studio --example density_gallery`.
It stacks the five samples, wraps their options to fit and includes
one interactive group. The optional Studio dependencies belong to this
example only. The [public tests](../../crates/flieder-egui/tests/density_preview.rs)
compare the painted output of each sample with pointer, keyboard or
disabled controls and a second view in the same frame.

On Windows an isolated Rust 1.101.0 host also rendered both sides with
`egui_kittest` 0.38.1 and wgpu. It reused Noto Sans Regular and SemiBold
via `install_host` and hid the cursor. At 1.5 pixels per point each
315 × 930 RGBA image matched its live counterpart byte for byte across
five states, four modes and two languages. The disabled reference used
the same segments with only the target unavailable. The input events
were synthetic.

## Measure once per layout

The [design tokens](../../crates/flieder-design/src/control_size.rs)
describe single-line content in logical points. The first number is the
visible height and the second is the minimum layout and hit height.
The hit width is at least 28, 36 or 48 points respectively. Numeric
segments use the corresponding height for both axes at each size.

| Role | Compact | Comfortable | Touch |
| --- | ---: | ---: | ---: |
| Standard command or toggle | 32 / 32 | 36 / 36 | 48 / 48 |
| Toolbar or row command | 28 / 28 | 32 / 36 | 48 / 48 |
| Workspace tab | 26 / 28 | 32 / 36 | 36 / 48 |
| Panel tab | 24 / 28 | 28 / 36 | 32 / 48 |
| Text segment | 28 / 28 | 32 / 36 | 48 / 48 |
| Numeric segment | 28 / 28 | 32 / 36 | 48 / 48 |
| Search input | 32 / 32 | 36 / 36 | 48 / 48 |
| Table row | 28 / 28 | 32 / 36 | 48 / 48 |
| Control label | 13 | 14 | 16 |
| Gap between independent controls | 6 | 8 | 12 |

In Touch, the [panel menu](navigation.md#space-for-the-panel-menu) and
the tab strip keep at least 12 points between their hit areas. The gap
runs vertically when the menu wraps. Compact and Comfortable allow this
gap to shrink before wrapping.

Use `Density::size(role)` for starting values, then measure the active
font and line height with `ControlLayout::new(ui, role)`. Use its
`minimum` for allocation and `surface` for the vertical inset. A tab sits
against the bottom edge of the strip. Its upper margin belongs to its
target. Larger text and personal toolbar minima can increase the height.
Give a clickable row room for its tallest command and keep their targets
disjoint. Include the gap between consecutive row actions when computing
the virtual row stride. Recompute sizes, cached text and scroll offsets
when text, scale, width, font or density changes. egui applies DPI once.

Hosts with Noto Sans data can register both faces and proportional
fallbacks, call `typography::install_host(&mut fonts, regular, semibold)?`,
then `ctx.set_fonts(fonts)` and `ctx.all_styles_mut(typography::apply)`.
This path works without the `noto-sans` feature. Apply larger host text
sizes after the shared scale. See [the font test](../../crates/flieder-egui/tests/host_typography.rs).

## Choose one value

```rust
use flieder_egui::segmented::{self, Kind, Segment};

fn priority(ui: &mut egui::Ui, current: &mut u8) {
    let values = [
        Segment::new(0, "0"), Segment::new(1, "1"),
        Segment::new(2, "2"), Segment::new(3, "3"),
    ];
    if let Some(next) = segmented::show(
        ui, egui::Id::unique("priority"), "Minimum priority",
        Kind::Numbers, *current, &values,
    ) {
        *current = next;
    }
}
```

Use `Kind::Text` with `Segment::new(key, label).with_count(count)`
for labelled filters. The count is localised text. Provide stable group
and option identities across translation and reordering. The component
centres each complete caption, uses one weight across states and underlines
the selection with a three-point accent line over a tinted face.
A dashed top edge marks `.disabled()` options. Adjacent
segments share a boundary. Numeric targets take the largest measured size.

Tab enters the selected available option or the first available option.
Arrows cycle focus, skipping unavailable options. Enter or Space commits.
Tab leaves the group. A pointer or tap commits on release inside the
original target. Releasing elsewhere or choosing the current option yields
no event. AccessKit exposes a named radio group, labelled radio buttons,
their positions, availability and selection. Focus has its own outline.

Whole segments move to the next line as space runs out. A caption wider
than a line wraps within its own target, including exceptionally long
numbers. Reserve at least one target width and use a vertical scroll area
on short screens so focus can scroll into view.

## Compare the native windows

The same 840 × 760 point review queue ran on Windows with wgpu and
Noto Sans at 150%, producing 1260 × 1140 pixel images. The three captures
simulate confirmed hybrid input so all sizes can be compared. The live
example starts at desktop size. The **0.2.0** build used the release tag's
`Density::Compact.for_input(Input::Touch)`, ordinary toggle actions,
a labelled text field and standard row actions. Its numbers already
centre in Flieder buttons. The new group also removes the inter-button
gaps. At 150% its individual numeric targets occupy 42, 54 and 72 pixels
per axis, with 48-pixel visible squares inside the 54-pixel targets.

| [0.2.0](../../crates/flieder-egui-integrations/evidence/density/baseline-0.2.0.png) | [Compact](../../crates/flieder-egui-integrations/evidence/density/compact.png) |
| --- | --- |
| ![Automatic on 0.2.0](../../crates/flieder-egui-integrations/evidence/density/baseline-0.2.0.png) | ![Compact](../../crates/flieder-egui-integrations/evidence/density/compact.png) |
| [Comfortable](../../crates/flieder-egui-integrations/evidence/density/comfortable.png) | [Touch](../../crates/flieder-egui-integrations/evidence/density/touch.png) |
| ![Comfortable](../../crates/flieder-egui-integrations/evidence/density/comfortable.png) | ![Touch](../../crates/flieder-egui-integrations/evidence/density/touch.png) |

Run the [public API example](../../crates/flieder-egui-integrations/examples/density/main.rs)
interactively or add `-- --evidence NEW_DIRECTORY` to capture all three
current sizes at the active display scale.

```text
cargo run --locked -p flieder-egui-integrations --features studio --example density
cargo test --locked -p flieder-egui-integrations --features studio --example density
```

[Device resolution](../../crates/flieder-design/tests/density.rs),
[geometry and keyboard input](../../crates/flieder-egui/tests/segmented.rs),
[contrast and pointer feedback](../../crates/flieder-egui/tests/segment_feedback.rs)
and [the live picker](../../crates/flieder-egui/tests/density_picker.rs)
are automated checks. They simulate 100%, 150% and 200% scales, larger
text, narrow layouts, German and British English, all four colour modes
and touch events. Test the actual consumer with its saved preferences,
physical devices, screen reader and supported renderers before adoption.

## Migrate from 0.2.0

Pass `Input::Touch` to `Density::for_input` only with confirmed touch.
For precise input it preserves desktop sizes and replaces a stored Touch
value with Comfortable. Prefer `DensityPreference::resolve` for current
capability reports, explicit hybrid choices and a custom desktop default.
Replace local toggle groups, standard toolbar buttons and search wrappers with
`segmented::show`, `Action::toolbar` and `Field::search`. Remove fixed
`add_sized`, `min_size`, `set_min_height`, row heights, padding and
`spacing.interact_size` overrides that hold controls at the previous
size. Remove manual DPI multiplication. Keep egui 0.38.1. Use a reviewed
workspace revision for development. Registry consumers need a new
Flieder release with the matching design and egui APIs before updating
their dependency pins. The published 0.2.0 packages lack these APIs.
The [compatibility decision](../adr/0007-control-size.md) covers 0.3.0.
