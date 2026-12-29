# Host acceptance for the next Flieder UI release

## Scope and compatibility

The comparison starts at [0.2.0](https://github.com/greluc/flieder/tree/v0.2.0)
(`26b9c1e8`). The implementation includes [personal themes](personal-themes.md)
at `42138209`. The workspace still carries the release's version numbers.
Plan a coordinated [0.3.0 release](../adr/0007-control-size.md) of the three
public crates. Run the [release checks](../release.md) and review the published
checksums before changing a product's dependency. Keep the product lockfile
and saved settings on the accepted version until then.

| Reference | Revision | Input to the comparison |
| --- | --- | --- |
| [Spurwerk #422](https://github.com/Spurwerk-HQ/Spurwerk/pull/422) | `bb12bce26674c13eb678e9cf0909c4c66fd86280d3948e425537a3fa160ba16d` | ADR-0071, shared components and design chapters 08–16 |
| [Spurwerk #396](https://github.com/Spurwerk-HQ/Spurwerk/pull/396) | `76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa` | UI kit, themes, fonts and localised resources |
| [Spurwerk #397](https://github.com/Spurwerk-HQ/Spurwerk/pull/397) | `50d6513c76b810be10acc760e3c6177b87bb27101601274e192bceab96ffe056` | Activation and control priorities |
| [Spurwerk Depot #1](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1) | `289b4633fea0ff600ed42be9d52e413ab1e9e4b90a52fb735f5d032d62b63962` | Gallery fieldset and bilingual labels |

The application owns files, labels, state, artwork, command dispatch,
native listeners and the independent stop path. Keep the existing egui
0.38.1 pin. Enable only the features a host uses.

| Package | Selection |
| --- | --- |
| `flieder-design` | Rust 1.99. The default core has no dependencies. Enable `theme-file` for TOML. |
| `flieder-i18n` | Rust 1.99. Files, corrections, host functions and strict namespaces work without egui. |
| `flieder-egui` | Rust 1.100. Use `fluent` and `theme-file` to access both loaders. Use `icons` for Tabler and `dock` for egui_dock 0.23.0. Enable `noto-sans` only if the host lacks the faces. |
| `flieder-egui-integrations` | Unpublished reference host. Use `studio` locally for [native checks](integrations.md) and the [density example](density.md#compare-the-native-windows). |

## Component comparison

The final column links to executable examples of each public contract.
Headless checks inspect egui geometry, paint output or AccessKit events.
They do not measure speech or physical input latency.

| 0.2.0 starting point and missing behaviour | Public API and example | Regression checks |
| --- | --- | --- |
| In-memory colours, one brand in the picker. Personal files and independent views need their own identities. | [Load a candidate](../files.md) with `ThemeFile::load`. Use `ViewTheme::from_file` or [map an existing profile](personal-themes.md#spurwerk-adapter). Pass stable keys to `theme_picker::try_show_packs`. | [File validation](../../crates/flieder-design/tests/theme_file.rs), [reload](../../crates/flieder-egui/tests/theme_file.rs), [missing key](../../crates/flieder-egui/tests/theme_packs.rs), [duplicates, accent and repaint](../../crates/flieder-egui/tests/live_profile.rs), [scoped views](../../crates/flieder-egui/tests/view_theme.rs) |
| The scheme alone loses the difference between absent and neutral reports. A fixed mode still needs text, motion and caret updates. | [Resolve system reports](system.md) via `Preference::resolve_report`, `Settings::update` and `DisplayScale::x11`. Wake the target viewport with `ViewTheme::update`. | [System reports](../../crates/flieder-egui/tests/system.rs), [actual background paint](../../crates/flieder-egui/tests/live_profile.rs) |
| Bundled Noto and binary input cannot express a saved choice on hybrid equipment or host font ownership. | [Install host faces and resolve the saved size](density.md). Use `DensityPreference::resolve`, `ControlLayout` and `density_picker::show`. | [Combinations](../../crates/flieder-design/tests/density.rs), [dimensions](../../crates/flieder-design/tests/control_size.rs), [layout](../../crates/flieder-egui/tests/control_layout.rs), [picker](../../crates/flieder-egui/tests/density_picker.rs), [fonts](../../crates/flieder-egui/tests/host_typography.rs) |
| Separate toggles lack one radio group, shared boundaries and equal numeric widths. | [Show numbers or counted filters](density.md#choose-one-value) with `segmented::show` and `Segment::with_count`. | [Geometry and keys](../../crates/flieder-egui/tests/segmented.rs), [feedback, counts and contrast](../../crates/flieder-egui/tests/segment_feedback.rs) |
| String catalogues include NUMBER and shared keys. Language files need diagnostics, controlled corrections and independent opt-outs. | [Load and correct Fluent](../files.md#languages-and-corrections) through `Catalogue::loader`. Choose `Builtins::None` and `SharedLabels::Separate` for host-only resources. | [Limits, correction and origin](../../crates/flieder-i18n/tests/files.rs), [functions, missing references, Stop and fallback](../../crates/flieder-i18n/tests/host.rs) |
| Selection helpers and table styling alone cannot retain an object cursor through projection changes. | [Use one state per view](collections.md) with `Collection::table`, `list` or `tree`. Keep the keys stable for sorting, filtering, expansion and range selection. | [100,000 rows, headers, keyboard paging, levels, selected cells and nested scrolling](../../crates/flieder-egui/tests/collections.rs) |
| Stacking panes does not keep a fixed command area clear or make room for a single task. | [Reserve essential controls](../components.md#responsive-forms-and-previews) via `responsive::workspace`. Use `responsive::tasks` and passive `status::line`. | [400 × 300 logical points at 200%, 204 reserved, two readouts, scrolling, focus and modal access](../../crates/flieder-egui/tests/workspace.rs) |
| A single caption can crowd out the state or its replacement command at 225% and 300% text. | [Use translated short forms](system.md#large-text-in-a-narrow-window) with `banner::show`, `Action::accessible_name` and `status::details`. | [400 × 300, first frame after resize and command change](../../crates/flieder-egui/tests/banner.rs), [complete text, keys, touch and assistive scrolling](../../crates/flieder-egui/tests/status_details.rs) |
| Stock tabs and commands need shared overflow and keyboard return paths. Dock styling alone cannot restore the arrangement. | [Use a navigation bar](navigation.md) for tabs, menus, submenus, context menus and tools. Use [fixed docking](navigation.md#fixed-dock-groups) for a saved split. | [Four tabs and a menu at 96 points, fractional clips, F10, Alt, Escape and settling](../../crates/flieder-egui/tests/navigation.rs), [splitters and focused panels](../../crates/flieder-egui/tests/responsive_dock.rs) |
| A preview with one close command cannot express a safe default for three choices. | Use [`dialog::decide`](../components.md#responsive-forms-and-previews) with labelled choices. Keep `dialog::preview` for reading. | [Multiline actions and default](../../crates/flieder-egui/tests/decision.rs), [preview focus](../../crates/flieder-egui/tests/dialog.rs) |
| Basic actions need destructive styling, shortcuts and a distinct opt-in press path. | Bind [`Action::command`](../components.md#actions-and-settings). Use `Action::on_press` or `first_presses` exactly once per frame for immediate input. | [Commands, cancellation, repeat and paired touch events](../../crates/flieder-egui/tests/activation.rs), [priority above a modal](../../crates/flieder-egui/tests/workspace.rs) |
| Static outlines and product symbols require separate rendering paths. | Use [`icons::Icon`](../../icons/README.md) for shared artwork. Use [`SymbolInk::resolve` and `symbol::paint`](system.md#host-symbols) for a local backing under host artwork. | [Raster sizes, rotation and names](../../crates/flieder-egui/tests/icons.rs), [contrast, clipping and hits](../../crates/flieder-egui/tests/symbol.rs) |
| A field wrapper alone lacks editing, read-only selection, choice and numeric semantics. | [Edit, choices and values](inputs.md) use stable identities, host drafts and localised units. Choose the [bridge profile](inputs.md#accesskit-and-at-spi) for the deployed adapter. | [IME and errors](../../crates/flieder-egui/tests/inputs.rs), [mixed, radio and combo states](../../crates/flieder-egui/tests/input_choices.rs), [spin and slider values](../../crates/flieder-egui/tests/input_values.rs) |
| Generic selection and one live region need distinct feedback for focus, selection and concurrent completions. | [Supply independent roles](personal-themes.md#selection-and-focus). Feed the host's completions to `status::Queue`. | [Focus, links and selection](../../crates/flieder-design/tests/control_colours.rs), [two messages in order](../../crates/flieder-egui/tests/status_queue.rs) |
| Script-based appearance needs an offline radio alternative. | [Use the native fieldset](../../web/appearance.html) with the generated [radio selectors](../../web/tokens-radio.css). | [Keyboard, no script and system preferences](../../web/tests/radio.cjs), [printing](../../web/tests/print.cjs) |

## Isolated consumer checks

Nine external tests passed against Flieder UI
`68158448cd91ba2bb737e072f3ba2c1e79542a5c82eb91ec6a783e6dbcdeb7e7`.
Use a separate Cargo workspace on Windows x64 with Rust 1.101.0, an
export of #396, the local Flieder crates, the exported `spwk-theme`
and egui and egui_kittest pinned to 0.38.1. Use a separate lockfile
and output directory. All 90 exported inputs checked against the Git
objects in #396 matched, including the manifest, lockfile, theme sources
and translations. Only the isolated test package resolved dependencies.
All input events were synthetic. No train commands, hardware or product
builds were involved.

1. For each of `de-DE` and `en-GB`, sort the 20 FTL paths under
   `crates/l10n/languages`. Load each file into the same strict loader
   with isolation off. For each referenced variable use 1, then 2.
   All 1,524 message IDs per language formatted non-empty values with a
   source location. The 27 explicit shared labels remained available.
   A partial de-AT file resolved its own value and inherited the German
   settings heading through the de-DE → en-GB chain. Check domain argument
   types and approved safety copy in the host.
2. Run the [profile adapter test](personal-themes.md#spurwerk-adapter)
   with all five bundled IDs, including Dimmed. Add all four modes of
   [Harbour](../../crates/flieder-design/examples/harbour.theme.toml).
   Install the product's Noto Sans Regular and SemiBold before the first
   frame, without Flieder's embedded font feature. Use automatic hybrid
   input, reduced motion, 28-point body and button styles and scales of
   100%, 150% and 200%. Across all 27 combinations the focused edit kept
   its ID and draft when the language changed during composition. Commit
   “Café”, select segments by pointer and paired touch events, then invoke
   Export through AccessKit. The primary fill agreed with the chosen view.
3. For #397's immediate commands, use the protected colour pairs from the
   two #396 contrast profiles on a simulated `#7F7F7F` system window.
   Nine of eleven pairs needed a black backing at 3∶1. The route and
   occupied indicators remained unbacked. The backing stayed within a
   24-point square. All eleven 48-point targets retained the original
   style, hit bounds and two activations for two presses near the edge
   at 200%. A surrogate shape stood in for the product artwork.
4. Use the same host fonts for the two fixed-dock tests and the
   [narrow banner](system.md#large-text-in-a-narrow-window) with the
   four adapter features `fluent`, `theme-file`, `icons` and `dock`.
   The command and state remained visible at 225% and 300% text
   alongside a separately scrollable history. Check one egui version
   with `cargo tree -i egui`. A standalone host must install its fonts
   before the first frame even when it uses no native windowing backend.
5. For Depot use the fieldset from `crates/gallery/tests/de-DE-fitted.html`
   and the British English strings from `crates/gallery/locales/en-GB.ftl`.
   Exercise the native radios offline at 320 CSS pixels without scripts.
   System, Dark, Light and both contrast modes worked in Chromium, Firefox
   and WebKit. Dimmed remains a product choice. The [web tests](../../web/README.md)
   cover pointer capabilities, long copy, focus, print selection and
   browser overrides.

## Reference outputs

| Material | Coverage | Local evidence |
| --- | --- | --- |
| [Windows Studio](integrations.md#reproduce-the-evidence) | Four modes and two personal accents | wgpu and WebView2. Compare the [density images](density.md#compare-the-native-windows) at the same 150% display scale. |
| [Brand handbook](../../brand/README.md) | Dark and light, 33 pages each | 49 source links and 891 text runs per edition. Page 16 compares shared edges and individual frames. Page 17 shows sizing. |
| [Reports, technical references and guides](../../documents/README.md) | A4 portrait and landscape, four colour editions | 96 editable Word and Writer files and 48 tagged PDFs. All 72 portrait files remained identical. Body 12 pt with 18 pt leading. Open XML SDK and ODF validation, LibreOffice rendering, actual-size page boxes, embedded fonts, text order and tags. Text contrast across 1,476 runs met 6.77∶1 or higher and 8.90∶1 or higher in contrast modes. |
| [Technical drawings](../../drawings/README.md) | Mechanical, schematic and connection sets in A4 portrait, A4 landscape and A3 landscape | 30 new files, 60 earlier files identical. Editable SVG/TechDraw, DXF and Draw. All 18 screen and paper PDF pairs matched. A4 landscape is 297 × 210 mm. The 100 × 60 mm reference measured 1,000 × 600 pixels at 254 dpi. |
| [Downloads](../../web/README.md) | 263 targets and six HTML articles | Three browser engines, DocBook validation, [article printing](../../documents/site/README.md) and [presentation templates](../../presentations/README.md). |

## Outstanding host evidence

Repeat the [acceptance script](verification.md#acceptance-script) in each
application against reviewed registry releases. Check real touch and hybrid
equipment, OS notifications while idle, X11 and XWayland scaling, native IME
and screen readers including Orca through AT-SPI. Check each separate native
window's tree and keep a docked alternative. Verify actual product artwork,
safety priorities and independent command paths in the product's own process.
The density example leaves the installed P4KX check to its integration team.

Validate physical printing at 100%, desktop Word and PowerPoint, intended
PDF and office readers and spoken reading order on the delivery systems.
The structural checks establish neither PDF/UA compliance nor a product
accessibility or safety approval.
