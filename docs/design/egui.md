# egui coverage and integration rules

The compatibility boundary is [egui 0.38.1](https://github.com/emilk/egui/tree/0.38.1).
Use one copy of egui throughout a process. Resolve the host signals, install
the text edit provider and fonts once, then style every context and auxiliary
viewport before panels are created. [Adapter examples](../../crates/flieder-egui/README.md)
compile with the workspace. [Studio](integrations.md) exercises the opt-in crates.

“Covered” means there is an integration rule for the API. The evidence column
identifies specific working paths. Treat every other behaviour, renderer and
locale as a host test. A global Style neither translates a widget's own
English strings nor adds keyboard semantics to an arbitrary painted surface.

## Official workspace

The [upstream manifest](https://github.com/emilk/egui/blob/0.38.1/Cargo.toml)
and [crates directory](https://github.com/emilk/egui/tree/0.38.1/crates)
define this inventory. Check the directory again at a version change,
including packages that upstream does not publish.

| Crate | Apply Flieder here | Evidence or host responsibility |
| --- | --- | --- |
| `emath` | Measure logical rectangles and insets. Round final painted edges using the active scale. | [Pane fitting](../../crates/flieder-design/tests/brand.rs), test monitor moves. |
| `ecolor` | Convert opaque sRGB with `appearance::colour`. Preserve premultiplication when blending. | [Selection pairs](../../crates/flieder-egui/tests/selection.rs), sample final pixels for transparency. |
| `epaint` | Use palette roles for strokes, labels, curves and meshes. Keep a separate semantic control for painted interaction. | [Action strokes](../../crates/flieder-egui/tests/action.rs), host checks texture and callback output. |
| `epaint_default_fonts` | Keep compatible fallback families after Noto and retain font notices. | [Font chain](../../crates/flieder-egui/tests/typography.rs), verify script coverage. |
| `egui_system_font_provider` | Resolve host fonts where available before first layout. Rebuild both families and remeasure on a change. | Host checks missing fonts, offline fallback, glyph coverage and local licensing. |
| `egui` | Apply the greluc default or a [personal theme](../hosting.md#personal-themes) and keep app state outside the UI. | [Brand](../../crates/flieder-egui/tests/brand.rs), [complete switches](../../crates/flieder-egui/tests/complete.rs), [independent views](../../crates/flieder-egui/tests/view_theme.rs) and [native controls](../../crates/flieder-egui/tests/native.rs). |
| `egui_extras` | Share strip, table and SVG helpers. Own loaders, date and code localisation separately. | [Studio adapters](integrations.md). |
| `eframe` | Install fonts, AccessKit and system listeners at creation. Child windows inherit their view's theme unless the user chooses another. | Windows wgpu Studio. Check [independent views](personal-themes.md) in the host. For web, pair a canvas with an accessible document path and check zoom and focus transfer. |
| `egui-winit` | Forward platform events, scale factor, keyboard layout, IME, clipboard and accessibility output in both directions. | Exercised through eframe on Windows. Verify custom event loops and multiple viewports. |
| `egui-wgpu` | Match surface format and alpha mode, submit texture deltas once, free after painting. | Studio render checks. Verify custom callbacks, HDR and resource loss independently. |
| `egui_glow` | Apply identical colours and clipping, restore graphics state after callbacks. | Compare edge, glyph and blend samples with the wgpu reference on each supported GL backend. |
| `egui_kittest` | Query by role and accessible name, inject keyboard, pointer and accessibility actions. | [Form regression tests](../../crates/flieder-egui/tests/form.rs). Add host language and DPI cases. |
| `egui_inspection` | Use in development to inspect layout, focus, layers and IDs. Keep diagnostic controls outside shipped user tasks. | Reproduce an issue on the smallest viewport in the host, record the offending bounds. |
| `egui_demo_lib` | Explore native variants under the four resolved styles and compare to application scenarios. | Review hard-coded colours, animation, strings and third-party assets before any adoption. |
| `egui_demo_app` | Use as an upstream feature and renderer reference. | Compare [upstream examples](https://github.com/emilk/egui/tree/0.38.1/examples) at upgrade. Keep product fixtures in the consumer. |

Separately versioned Plot, Tiles, Dock, Table and WebView have [pinned
feature flags, examples, browser runtimes and acceptance paths](integrations.md).
Build them only where the host needs them. Keep network, persistence, platform
APIs and untrusted navigation outside the design core.

## Widgets and containers

Consult the [widget list](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/widgets/mod.rs),
[Ui methods](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/ui.rs) and
[containers](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/containers/mod.rs).
Prefer native semantics. Use a Flieder wrapper where a generic style cannot
meet the contract. The experimental [style providers](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/theme/themes.rs)
cover only a subset. Flieder delegates text field sizing to the default
provider and changes its active stroke. Recheck Button, Checkbox, Separator
and TextEdit providers on upgrades.

| Family | Implementation and acceptance |
| --- | --- |
| Label, heading, RichText, WidgetText, galleys, separator | Wrap complete localised text, expose headings and meaningful reading order. Keep a labelled equivalent for canvas text. Use spacing and lines to separate sections. |
| Link and Hyperlink | Use meaningful destination text and an underline. Indicate external navigation in words. Check keyboard activation, browser policy and focus on return. |
| Button, image action, selectable and toggle | Use `Action` with a caller ID and explicit verb. Use `icons::Icon::button` for [Tabler commands](../../icons/README.md) or `symbol::button` for host artwork. Keep selection distinct from focus. Explicitly label icon-only commands, including context and state. |
| Checkbox, RadioButton, segmented choices | Use [named choices](inputs.md) or [segmented groups](density.md). Include the full visible label in the target. Expose checked or mixed state and group meaning. Verify one logical selection, keyboard navigation and a touch path. Use `mode_picker` for mode and [`theme_picker`](../../crates/flieder-egui/tests/theme_picker.rs) for accents. |
| ComboBox, menu, submenu, context menu, popup | Use `inputs::Choices::combo` and [navigation bars](navigation.md) with stable IDs and translated text. Surface a visible menu button as an alternative to secondary click. Test opening, arrows, confirming, cancelling and focus restoration. |
| TextEdit, TextBuffer, password, multiline, code, completions | Use `Field` or `inputs::Edit`. Keep the returned response on the actual editor. Permit paste, mark private input appropriately and preserve pre-edit text. Expose suggestions as labelled choices with dismiss, commit and a path to plain text. |
| DragValue, Slider, SliderSpec, ValueFormat | Set units, limits, step and locale-aware parse/format together in [numeric controls](inputs.md#values-and-units). Preserve invalid input with corrective help. Provide direct entry and step commands for any drag-only interaction. |
| RangeSlider | The [built-in names](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/widgets/range_slider.rs#L406-L418) restrict localisation. Use two labelled fields with constrained, non-crossing bounds. [Keyboard example](../../crates/flieder-egui/tests/form.rs). Pair a slider with direct numeric entry for precise values. |
| Colour picker | For domain data and [theme editing](personal-themes.md) use named samples and labelled sRGB fields with numeric entry and validation. Test hex entry, focus and a textual value. Exclude the [English picker](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/widgets/color_picker.rs) from translated screens until verified. |
| ProgressBar, Spinner, alerts and status | Use `progress::show` for a known fraction, `status::show` for pending work, `status::Queue` for concurrent events and `Notice` for warnings or errors. Keep progress text separate from the bar. |
| Image, textures, animation, custom paint | Provide a text alternative or adjacent explanation. Give actions a real accessible control. Set aspect ratio, placeholder, failure and retry. Stop automatic frame advance under reduced motion. |
| CollapsingHeader, Grid, ScrollArea | Keep disclosure state across relabelling. Expose the expanded state, headers and relationships. Test Tab at the scroll boundary, wheel, trackpad and direct touch. |
| Panel, CentralPanel, Frame, Sides, Aligned, columns, strips | Reserve insets for focus. Use `responsive::panes` for linear reflow or `responsive::tasks` to preserve one active view. Reserve fixed commands with `responsive::workspace`. Measure the longest label and cap prose. Do not equate window width with input capability. |
| Area, Window, Resize, Scene, drag and drop | Give a named region, keyboard alternatives for moving, zooming and resizing, Reset view, and a single-pointer route to the same result. Keep floating content inside the current viewport. |
| Modal, tooltip, context help | Use [`dialog::preview`](../../crates/flieder-egui/tests/dialog.rs) for read-only inspection. Use [scrollable decisions](../../crates/flieder-egui/tests/decision.rs) for wrapped commands. For a transactional modal focus the safe action and keep edits until explicit confirmation. Help must be dismissible and available without hover. |
| Extras tables and virtual rows | Use [collections](collections.md) with stable row identities independent of visual index. Announce sort direction and selection. Offer a record view or export, including off-screen records. Test headers and keyboard traversal across lazy loading. |
| Extras date picker, syntax highlighting, loaders | [Check date picker copy](https://github.com/emilk/egui/tree/0.38.1/crates/egui_extras/src/datepicker) and week rules. Prefer localised date fields with an explicit format hint. Validate every syntax ink against the code surface or use plain code. Install only loaders appropriate to the host, bound decoded size and provide errors. |

### Bidirectional notices and actions

Give `Notice` and `Action` the localised source in logical order. Install the
host's fallback fonts before measuring text. Isolate inserted names and
identifiers in the translation layer. A right-aligned panel controls
placement separately from the direction of the text.

For text containing right-to-left runs the adapter resolves paragraph
levels, wraps at Unicode line breaks and orders the runs within each
line. A long word can break between grapheme clusters. The shaper still
receives the characters of each word in logical order, including joining
and combining characters. Spaces may come from a different font.

The original message supplies the live announcement and clipboard text.
The action uses its explicit accessible name when supplied. With selectable
labels enabled, drag within a notice or double-click a word, then copy.
Shift and the horizontal arrows extend or shrink the selection using the
direction of the initial run. A double-click excludes the directional
marks surrounding the word.
Check a Latin identifier beside a right-to-left word, a bracketed number
and a wrapped message. Check the focus and activation of adjacent commands
before and after selection.

Use [`reading::heading` and `reading::label`](../reading-editors.md#standalone-headings-and-labels)
for standalone copy. Direct egui labels and headings bypass the adapter.
Check editable text, cross-widget selection, other widgets and native
speech separately.

### Locale and release gates

The [layout implementation](https://github.com/emilk/egui/blob/0.38.1/crates/epaint/src/text/text_layout.rs#L1567-L1570)
and [AccessKit text output](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/text_selection/accesskit_text.rs#L100-L150)
need specific mixed-script review. Reversing the layout direction cannot
supply full paragraph bidi, glyph shaping or spoken order. In right-to-left
products check the physical order of panes, [grids](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/grid.rs)
and keyboard navigation. Provide a host-native editor or verified document
view where needed. Keep affected languages disabled for release until their
input, reading, copying and speech tests pass on the target system.
