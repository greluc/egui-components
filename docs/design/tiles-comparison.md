# Hosted tiles in Spurwerk

The [hosted adapter](../../crates/flieder-egui/src/tiles/hosted.rs)
produced the same panel output as Spurwerk's own `Behavior` in 100 cases
on each of [two pinned revisions](portable-acceptance.md#isolated-product-comparison).
The Windows comparison used Rust 1.101.0 and a local Flieder build
with the [merged adapter source](https://github.com/greluc/flieder/blob/80828fa2fdc53bf1ff8cf34d59d3afc8eb84515a37d6144235f0847f34cd3d45/crates/flieder-egui/src/tiles/hosted.rs).

## Feature selection

[flieder-egui 0.3.0](https://crates.io/crates/flieder-egui/0.3.0)
publishes `dock`, `fluent`, `icons`, `noto-sans` and `theme-file`. It lacks
`tiles`. Keep the host's own behaviour on that release. For adoption,
check a stable package containing `tiles` and repeat the comparison against
the registry pin. Leave `dock` off. Spurwerk installs its own fonts.

In each temporary consumer, keep the existing `egui_tiles` dependency.
Set the path to the local checkout and enable both optional features.

```toml
[dependencies]
flieder-egui = { path = "../flieder/crates/flieder-egui", default-features = false, features = ["tiles", "icons"] }
egui_tiles = { version = "=0.19.0", default-features = false }
```

Both Cargo graphs contained one `egui` at 0.38.1, `egui_tiles` 0.19.0
and `egui_extras` 0.38.1. Neither included `egui_dock`.

## Connect the host

Inside `DockView::show`, keep the host's `DockTree`, `Panes` and pointer
test. Replace the call to `tree.show(ui, &mut panes)` with this block.

```rust
{
    let kit = self.kit;
    let preview = if outside.is_some() {
        Stroke::NONE
    } else {
        Stroke::new(
            kit.length(LengthToken::StrokeSelectionIndicator),
            kit.colour(ColourToken::SelectionIndicator),
        )
    };
    let layout = flieder_egui::tiles::PanelLayout {
        minimum: MIN_PANEL_LENGTH.get(),
        gap: kit.length(LengthToken::StrokeHairline),
        preview,
    };
    let mut adapter = flieder_egui::tiles::hosted(
        layout,
        |pane: &Panel| self.translator.text(pane.title()).into_owned().into(),
        |ui, id, pane| panes.pane_ui(ui, id, pane),
    );
    tree.show(ui, &mut adapter);
}
```

The host supplies the 96-point minimum and the hairline gap. The selection
outline disappears outside the viewport. The callbacks translate the title
and return the panel's `UiResponse` unchanged. The
[adapter tests](../../crates/flieder-egui/tests/tiles.rs)
also check `UiResponse::DragStarted`. Preserve the host's tab groups, menus,
F6 order, separators, input, cross-window drag IDs, viewport identities
and saved arrangements. The scoped adapter releases its borrow before
the host reads the resulting selection and commands.

## Repeat the comparison

Use separate source exports and Cargo target directories. The two
revisions share package names and versions. In each export, retain the
original renderer as the reference and render the same `DockView` through
both paths in separate egui contexts. Install the host kit and bundled
languages, enable AccessKit and start with each workspace's initial layout.

| Dimension | Cases |
| --- | --- |
| Palette | Dark, Light, Dimmed, High Contrast Dark, High Contrast Light |
| Workspace | Plan, Build, Manage, Simulate, Operate |
| Language | de-DE, en-GB |
| Panel text | 14 and 28 points |

[Spurwerk #396](https://github.com/Spurwerk-HQ/Spurwerk/pull/396) supplies all five
themes. Use `Kit::with_text_scale` at 1 and 2.
[Spurwerk #397](https://github.com/Spurwerk-HQ/Spurwerk/pull/397) ships only
Dark and has no separate text-scale setting. For the larger test size,
derive a temporary theme with 28-point `body` and `body-strong` text,
40-point line height, 48-point controls and 44-point dense rows.

The #397 loader rejects `border.hover` in the other four #396 packs.
For comparison only, resolve all 100 colour roles per theme in #396 and copy the RGBA
values of the 92 identically named roles into the four temporary #397
palettes. Inherit the definitions of the four #397-only throttle roles
from Dark. After `Pack::parse` and `install`, all 92 common values matched
per palette, including the original Dark. This comparison leaves the
source files intact. It does not establish direct pack compatibility.

In each case, use a surface of 1600 × 1200 points and label each active
panel with its translated title. Send five frames at 60 Hz, starting
at rest. Move the pointer to the first panel's content centre, press,
release and move outside the viewport. Check a panel was entered.
Compare the active panels, widget IDs, clip rectangles, complete
`DockInput`, clipped paint commands, texture deltas and AccessKit tree
updates before discarding the texture deltas. All 500 frame pairs matched
per revision. The [18 workbench and focus-cycle tests](navigation.md#workbench-comparison)
also passed per revision with both features active. Six public Flieder tests
passed with the same features.

```powershell
cargo test --locked -p flieder-egui --no-default-features --features tiles,icons --test tiles --test panel_tabs
```

## Fixed controls in #397

The host reserves space above the tile tree. Its `PanelGroup` intersects
the content clip with the region below the panel header. Test this by
putting Objects in a floating window in the Plan workspace. Supply
Spurwerk's `FakeStation` with track power off. Use Dark and en-GB at
normal size. Draw a viewport-sized rectangle from every active panel's content callback.
Intersect its paint command with its clip rectangle. Check the two
button bounds in AccessKit and the clipped drawing in each viewport.

| Window in points | Fixed controls | Lower edge of controls | Top of panel content |
| --- | --- | ---: | ---: |
| Main 800 × 600 | Side by side | 104 | 180 |
| Floating 800 × 360 | Side by side | 60 | 100 |
| Floating 480 × 360 | Stacked | 116 | 156 |
| Floating 400 × 300 | Stacked | 116 | 156 |

The track power and emergency stop buttons had separate bounds inside
every viewport. All three active panels painted below them.
Keep the reservation and content clip in the host.

These checks use simulated input and viewports. Repeat native window,
monitor, focus and assistive technology checks in the installed host.
No physical controller or emergency-stop hardware was involved.
