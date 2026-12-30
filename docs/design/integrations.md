# Native Flieder integrations

[Studio](../../crates/flieder-egui-integrations/examples/studio/main.rs)
uses one set of illustrative review counts to show a chart, a short table,
a virtual table, two workspace layouts and an offline help page. Open
**Controls** to try English and German Fluent labels, a reversible byline
preview, validation, disabled and primary actions, and a polite status.
Drag the byline or adjust its labelled position controls with the keyboard.
The text size slider and the marker share a host-owned reset. Both use
[explicit commit events](inputs.md#position-previews-and-reversible-sliders).
Open **Theme** to select a preset or preview an accent in `#RRGGBB` form.
**Apply** retains the accent for this session. **Cancel** restores the
confirmed choice and **Reset** returns to violet. The saved colour stays
available under **Custom**. Use **Preview report** to check the table
in a modal. The shell and sample report use British English.

```text
cargo test --locked -p flieder-egui-integrations --all-features --all-targets
cargo run --locked -p flieder-egui-integrations --example studio --features studio
```

Studio needs a desktop session and the [native runtime](#native-runtimes)
for that platform. The tests use egui's headless harness.

## Adoption

The [design contract](README.md) applies to every Flieder host. To evaluate
design D, use a checkout with the new design. The published 0.8.0 packages
contain the earlier defaults. Keep the application on its reviewed packages
until the updated release passes the [consumer checks](../hosting.md#compatibility-checks).

For [tiled panels](../../crates/flieder-egui/README.md#tiled-panels)
in an adjacent checkout, use the following dependencies.

```toml
[dependencies]
egui = { version = "=0.38.1", default-features = false }
flieder-egui = { path = "../flieder/crates/flieder-egui", features = ["tiles"] }
egui_tiles = { version = "=0.19.0", default-features = false }
```

Enable `tiles` and `dock` independently on `flieder-egui`. Add `icons` for
shared outlines. Use [workspace tabs and local panel tabs](navigation.md#workspace-and-local-tabs)
at their respective levels. The [panel comparison](tiles-comparison.md) covers the host's own window
management and the adapter's drawing and input responses.

The unpublished [Studio package](../../crates/flieder-egui-integrations/Cargo.toml)
re-exports both modules under their existing feature names. It has no
default integrations. Select additional adapters as needed, for example
to combine plots and tables.

```toml
[dependencies]
flieder-egui-integrations = { path = "../flieder/crates/flieder-egui-integrations", features = ["plot", "extras"] }
```

Match the versions below in application code. Keep one egui version in the
dependency tree. Follow [the hosting guide](../hosting.md) for fonts,
language and identity. Call `appearance::install` at context setup. Studio
uses [`ViewTheme::apply`](../../crates/flieder-egui/src/view_theme.rs)
on both egui styles before creating panels. In particular, `egui_tiles`
creates a fresh UI from the context for each tile. Set the density on
both context styles so a fixed tile tree receives the full hit height.
The native `egui_dock` strip shares its painted height with its target.
Keep that height at the input minimum. Compare the resolved theme
when updating styles. The same pack and mode can supply a new palette,
density or motion setting. Pass the same palette to custom painting,
actions and [embedded pages](#native-runtimes). Use `ViewTheme::scope`
to carry distinct control roles into the workspace. In that scope,
`workspace::colours(ui)` supplies the header, diagram surface, decorative
grid, selection marker and primary states. Give essential data and controls
their own contrasting ink and edges. Keep [protected actions](protected-surface.md)
visible ahead of [toolbar overflow](navigation.md#allocate-commands-by-priority).
Give the plot and each table stable, distinct identities.
The application owns the model, sorting, pane state, commands, rendering
backend and any storage. The core and `flieder-egui` build independently
of the Studio package.

| Feature and upstream source | Use in a host |
| --- | --- |
| [extras · egui_extras 0.38.1](https://github.com/emilk/egui/tree/4c9460b644b27168d16fdadf646f4390aab2250f/crates/egui_extras) | `extras::pair` uses a strip with two equal cells where both minimums and the gap fit at 840 logical points or more. Otherwise it stacks them in reading order. Measure the row height for the longest translation. For variable height, use `responsive::panes`. `extras::table` starts a striped table without drag resizing or animated scrolling. |
| [icons · SvgGlyph](https://github.com/emilk/egui/blob/4c9460b644b27168d16fdadf646f4390aab2250f/crates/egui_extras/src/svg_glyph.rs) | `icons::glyph` parses host-supplied SVG once, with one em of advance and text tint. Use a reserved private-use character and the painter for decoration. Keep translated text in the accessibility tree. See [the info icon](../../crates/flieder-egui-integrations/examples/studio/studio.rs) and [shared Tabler artwork](../../crates/flieder-egui/assets/tabler/). |
| [plot · egui_plot 0.39.0](https://github.com/emilk/egui_plot/tree/ac7a50f7126736166adfb5d857fb63a18d6d733e/egui_plot) | `plot::line` uses a single accent line and exposes the visible finding as its accessible name. Pass the metric, period and units. Keep all values available without hover, zoom or panning. |
| [table · egui_table 0.12.0](https://github.com/rerun-io/egui_crates/tree/5e68f409fbfecca16dc3f298918a08d6c9cb9a71/crates/egui_table) | `table::builder` sets a density-aware header. Give the delegate a finite visible area, column widths and row heights. Give each editable cell a stable record and field identity across sorting and virtualisation. |
| [dock · egui_dock 0.23.0](https://github.com/anhosh/egui_dock/tree/6b5fb2e52d0f4708d35395321c0a6d1609bb2325) | Use `dock::show_fixed` with stable keys, a localised group name, measured widths and translated titles. Narrow windows show one task while preserving the original arrangement. Use `dock::style` for other dock areas. |
| [tiles · egui_tiles 0.19.0](https://github.com/rerun-io/egui_crates/tree/5e68f409fbfecca16dc3f298918a08d6c9cb9a71/crates/egui_tiles) | `tiles::behaviour` keeps keyboard cycling and fixes pane positions and sizes. With `tiles::hosted`, the host draws headers and splitters, handles keyboard navigation and returns each pane's `UiResponse`. Supply the minimum size, gap and drop preview stroke in `tiles::PanelLayout`. Use `egui::Stroke::NONE` when dragging outside the window. |
| [webview · egui_webview 0.3.0](https://github.com/rerun-io/egui_crates/tree/78fe6cb3cde483c42e67908b235ed88a7670844d/crates/egui_webview) | Send `webview::apply_palette` on load and on palette changes. Use `webview::apply_mode` to restore the stylesheet defaults. Both preserve the document, input, expanded sections and scroll position. |
| [studio · eframe 0.38.1](https://github.com/emilk/egui/tree/4c9460b644b27168d16fdadf646f4390aab2250f/crates/eframe) | Runs all adapters with wgpu, AccessKit, Noto Sans, the host clipboard and Fluent. Initialises the browser runtime before eframe, places embedded views from `output_hook` and keeps page errors visible. |

A [chart needs a text equivalent](https://www.w3.org/WAI/tutorials/images/complex/).
Studio shows its finding and all six values in **Overview**. In **Dock**,
use Tab and the arrow keys to reach **Trend** and **Values**. In **Tiles**,
use **Show values** or **Show trend** by Tab and Enter or
by a single tap. If a host introduces moving, resizing or sorting, include
both [a single-pointer action without dragging](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html)
and a keyboard command. Test virtualised data with a screen reader and
provide a labelled record view or an accessible export when only the
visible rows are exposed.

## Native runtimes

The [page](../../crates/flieder-egui-integrations/examples/studio/report.html)
and [CSS](../../web/tokens.css) are compiled into the example. No network
resource or external navigation is needed. The host scopes its messages
to that trusted page. The [palette bridge](../../crates/flieder-egui-integrations/src/webview.rs)
uses the token stylesheet's mode key and all 24 colour variables from
[`Palette::roles`](../../crates/flieder-design/src/workspace_colours.rs).
These include the 13 common colours and ten derived roles for workspace
surfaces, selection marks and primary actions. A personal palette supplies
its own pairs to those roles. Host-specific control overrides stay local.
It writes fixed role names and hex channels into one dedicated style
element. The override applies only to screens without forced colours.
For an initial personal palette put `webview::palette_css(&palette)`
in `<style data-flieder-palette>` and set `data-mode` on the root.
Check the page identity before calling the bridge. Process load and
command errors returned by the native view.
Follow the [upstream backend requirements](https://github.com/rerun-io/egui_crates/blob/78fe6cb3cde483c42e67908b235ed88a7670844d/crates/egui_webview/README.md).

- **Windows** uses Wry and a [WebView2 runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution).
  Use a transparent viewport and `win32::apply_wgpu_configuration` as
  shown in Studio. For repeatable checks, point `WEBVIEW2_USER_DATA_FOLDER`
  at a [separate writable folder](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/user-data-folder)
  for that run before launching the process.
- **macOS** uses Wry with WKWebView and wgpu. Run the same command in
  a graphical session. Check Retina scaling, VoiceOver and keyboard
  access into and back out of the page, including overlaid native menus.
- **Linux** uses CEF 158.0.7 with runtime linking. In CI leave `CEF_PATH`
  unset. The [build script](https://docs.rs/crate/re_cef_dll_sys/0.1.0+158.0.7/source/build.rs)
  then needs no CEF distribution. For Studio, provision matching runtime
  files in the [upstream layout](https://github.com/rerun-io/egui_crates/blob/78fe6cb3cde483c42e67908b235ed88a7670844d/crates/egui_webview/README.md#where-to-put-cef),
  for example `$XDG_CACHE_HOME/egui_webview/cef/158.0.7/cef_linux_x86_64`.
  Studio does not download Chromium. Leave the default CEF configuration
  restricted to the bundled page. It does not sandbox untrusted content.
  Check Wayland and X11 with Orca, keyboard, touch and input methods.

## Reproduce the evidence

Pass a new directory inside a writable parent. In a desktop session the
window stays hidden during capture. A missing runtime, load error, colour
mismatch, capture error or timeout fails the run.

```text
cargo run --locked -p flieder-egui-integrations --features studio --example studio -- --evidence NEW_DIRECTORY
```

The [check](../../crates/flieder-egui-integrations/examples/studio/smoke.rs)
starts with two personal accents under the same custom ID in Dark, then
restores the brand default and exercises all four modes. It checks the
CSS canvas, body text and summary accent from the same document against
the resolved palette. The embedded summary follows the host control
size. Without confirmed touch the expected target is 36 CSS pixels in
these captures. Each **WebView2** text file records the backend, scale,
mode, three computed colours and the minimum target height reported by
the page. The **Overview** and **Controls** PNGs capture the native
egui framebuffer separately. The summary uses `accent` for text. For an
enabled primary command, inspect **Copy CSV** in the [density gallery](density.md#compare-the-native-windows).
The empty name field in **Controls** keeps **Apply** disabled.

| Mode and seed | Canvas | Text | Summary accent | Evidence |
| --- | --- | --- | --- | --- |
| Dark | `#10181E` | `#F7F9FC` | `#CEB7FF` | [Overview](../../crates/flieder-egui-integrations/evidence/dark.png) · [Controls](../../crates/flieder-egui-integrations/evidence/controls-dark.png) · [WebView2](../../crates/flieder-egui-integrations/evidence/dark.txt) |
| Light | `#F4F6F7` | `#19222D` | `#502983` | [Overview](../../crates/flieder-egui-integrations/evidence/light.png) · [Controls](../../crates/flieder-egui-integrations/evidence/controls-light.png) · [WebView2](../../crates/flieder-egui-integrations/evidence/light.txt) |
| Dark high contrast | `#000000` | `#FFFFFF` | `#D7BFFF` | [Overview](../../crates/flieder-egui-integrations/evidence/dark-contrast.png) · [Controls](../../crates/flieder-egui-integrations/evidence/controls-dark-contrast.png) · [WebView2](../../crates/flieder-egui-integrations/evidence/dark-contrast.txt) |
| Light high contrast | `#FFFFFF` | `#000000` | `#480088` | [Overview](../../crates/flieder-egui-integrations/evidence/light-contrast.png) · [Controls](../../crates/flieder-egui-integrations/evidence/controls-light-contrast.png) · [WebView2](../../crates/flieder-egui-integrations/evidence/light-contrast.txt) |
| Dark · custom `#008478` | `#14121B` | `#F8F6FF` | `#55AEA5` | [Overview](../../crates/flieder-egui-integrations/evidence/custom-teal.png) · [Controls](../../crates/flieder-egui-integrations/evidence/controls-custom-teal.png) · [WebView2](../../crates/flieder-egui-integrations/evidence/custom-teal.txt) |
| Dark · custom `#E77E23` | `#14121B` | `#F8F6FF` | `#EA8F3F` | [Overview](../../crates/flieder-egui-integrations/evidence/custom-orange.png) · [Controls](../../crates/flieder-egui-integrations/evidence/controls-custom-orange.png) · [WebView2](../../crates/flieder-egui-integrations/evidence/custom-orange.txt) |

Weekly reviews in the captures rise from 14 to 32. The six counts are
14, 21, 17, 26, 22 and 32. The selected appearance and view are underlined.

The recorded Windows run used Wry with WebView2, wgpu, 1.5 pixels per
point, a 1,080 × 760 point viewport and Noto Sans for egui. Each native
image measures 1,620 × 1,140 pixels.
The page requests Noto Sans and falls back to the local sans-serif face.
The chart tests exercise all modes and widths of 320, 825 and 1,024 points.
[Headless tests](../../crates/flieder-egui-integrations/examples/studio/checks.rs)
cover keyboard, pointer, translated errors, selection, status semantics,
preview focus and live appearance changes in an additional egui window.
Repeat the native run on Linux and macOS before adoption.

Use the colour comparison in a standard environment. Check forced system
colours separately and preserve them when they override authored RGB.
Studio follows the system light or dark preference. The host must bridge
any platform-specific contrast or custom system palette. Native assistive
technology, touch hardware, operating system contrast settings and focus
transfer across the page boundary still need acceptance on each platform.
