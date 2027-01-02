# Portable contract version 1

Use [flieder.tokens.json](flieder.tokens.json) as a UTF-8 data file from any
language. It follows the [DTCG 2025.10 format](https://www.designtokens.org/tr/2025.10/format/)
and [colour specification](https://www.designtokens.org/tr/2025.10/color/).
Each leaf carries its own type and resolved value. Keys are stable and
case-sensitive. Ignore metadata when walking groups. The contract version
is separate from Cargo versions. Record the repository revision with any
vendored copy. Add new roles compatibly. Rename or remove keys only with
a new contract version and an explicit migration.

| Group | Consumer contract |
| --- | --- |
| `brand` | `field` and `on-field` pair deep violet with white text. Use `highlight` for lime emphasis on the violet field. |
| `modes` | Pick one complete group by `Mode::token_name()`. Use the 24 application roles in the [colour contract](../docs/design/README.md#resolve-appearance) together. Use `document-heading` for titles on paper, the contents heading and H1 to H6. Titles on violet covers use `brand.highlight`. Underline links in `document-link`. Publication roles are independent of application palettes. Colours are opaque sRGB with normalised components and hexadecimal fallback. |
| `neutralStatus` | [Personal status colours](#neutral-status-inks) by mode, including the optional paired error marker. |
| `target`, `gap` | Choose compact, comfortable or touch after checking simultaneous inputs. |
| `controls` | The resolved density selects a control label size and each role's visible height and minimum allocated height. |
| `shape`, `space`, `viewport` | Control radius, focus width and clearance, tab and row edges, spacing steps and width thresholds. Treat px as logical design units. |
| `type` | Shared family, weights, desktop sizes and web body. Respect user scaling. Use medium-specific point sizes in print. |
| `workspace` | Gap 20, caption inset 12, inspector inset 24, sidebar 340–456 and fixed page limit 1800. Docks fill the remaining viewport. Use the details route when space runs out. |
| `motion` | Short standard duration and zero reduced duration in ms. |

### Resolve the standard workspace

Use `accent-fill` with `on-accent` for one primary action per task.
Use lime with dark ink in Dark, violet with white in Light and the
violet brand field with white in both contrast modes. Use `primary-edge` at rest,
`primary-hover` with `primary-hover-edge` under the pointer and
`primary-pressed` with the same hover edge under pressure.
Keep the separate focus outline visible in each state.
Use `control` for ordinary buttons and `header` for context and menus.

`frame`, `divider` and `grid` are decorative. Required boundaries use
`border`. The `plot` role backs diagrams and column headings.
Use `nav-marker` below the current workspace and `marker` for local views,
the inspector and selected rows. Their dimensions are `shape.tab-workspace`,
`shape.tab-panel`, `shape.inspector` and `shape.row-marker`. Use `accent`
for focus and links. Resolve `type.ui-title` and `type.ui-detail` at the
user's text scale.

All version 1 keys remain available. Update the JSON and CSS together.
Resolve custom profile values before filling missing roles. For a profile
with its own primary pair and no interactive fills, reuse that pair in
all three states and distinguish hover and pressure by outline.
Never replace the saved choice with the current default.

### Neutral status inks

A personal palette that inherits the neutral status roles can use
`neutralStatus[mode]`. Each mode supplies `error`, `success` and `warning`.
The corresponding CSS properties start with `--flieder-neutral-`.
The values are also checked against the six standard application surfaces
including selection. Recheck contrast after any personal surface changes.

Only `light-contrast` adds the paired roles `error-mark` and `error-surface`.
Paint a correction symbol or a short error label in `error-mark` on its own
opaque `error-surface`. Keep the correction text itself in `error` on the
ordinary surface. Without the pair, draw the symbol in `error` alongside
the text. See [the web example](../web/README.md#corrections-and-short-error-labels)
and `Palette::error_marker()`. Keep a profile's explicit inks and forced
system colours in preference to these defaults.

### Python consumer

```python
import json
from pathlib import Path

system = json.loads(Path("tokens/flieder.tokens.json").read_text(encoding="utf-8"))
theme = system["modes"]["dark-contrast"]
button = {role: theme[role]["$value"]["hex"] for role in ("accent-fill", "on-accent", "primary-edge")}
touch = system["target"]["touch"]["$value"]["value"]
assert button["accent-fill"] == "#3C1F66" and button["on-accent"] == "#FFFFFF"
assert touch == 48
toolbar = system["controls"]["comfortable"]["toolbar"]
assert toolbar["visual"]["$value"]["value"] == 32
assert toolbar["target"]["$value"]["value"] == 36
```

### Browser and native mapping

[Attribute CSS](../web/tokens.css) and [radio CSS](../web/tokens-radio.css)
expose identical colour roles as `--flieder-<role>` and dimensions as
`--flieder-<group>-<key>` in rem at a 16px reference. Choose one sheet per
page. [Native radio buttons](../web/README.md#choose-colours-without-javascript)
switch the second sheet without scripts.

The `controls` group has a `label` token for each density. Under that
density, `action`, `toolbar`, `text-segment`, `numeric-segment`, `search`
and `table-row` each supply `visual` and `target`. For example, centre
`--flieder-controls-comfortable-toolbar-visual` inside the taller
`--flieder-controls-comfortable-toolbar-target`. Allow more room for
wrapped or enlarged text. Apply the shared gap between independent
controls. [Resolve density](../docs/design/density.md) independently
of available width and appearance.

Targets, visible heights, gaps and contours retain their logical minimum
when root type shrinks. Width classes are available in JSON for media
or container rules. Use the user's
actual root type size. A Kotlin host can map the selected hex value through
`android.graphics.Color.parseColor` and size the target in dp. A native
editor must preserve system colours, host fonts and live accessibility
preferences when applying these values.

### Print layout

Run `node tokens/export.mjs` to export the [Rust print measurements](../crates/flieder-design/src/document.rs).
Rust hosts can use `flieder_design::document::{Heading, TABLE}` and
`Mode::document_table()` directly. Convert `TABLE.rule` (0.75 pt) at the
point of output and keep a minimum width of 0.25 mm.

Use [document-layout.json](document-layout.json) alongside the colour
tokens. Unsuffixed lengths are points. Keep the print measurements
separate from CSS pixel dimensions. Look up `contentsTitle` in
`headings` and use the table's role names in the chosen mode and
brand group. Read `table.dark` for either dark mode and `table.light`
for either light mode. Apply the [flow rules](../documents/README.md#spacing-and-tables)
and regenerate the [publication CSS](../documents/site/layout.css) with
`python -B -m documents.site.build`.

For a [calibrated sheet](../drawings/README.md#calibrated-sheets),
`sheetTitle.sizePt` and `lineHeightPt` are points, `gapMm` and
`reservedMm` are millimetres. Resolve `sheetTitle.weight` in `type`.
Rust hosts use `flieder_design::document::SHEET_TITLE`.

### Maintain the exports

From the repository root with the locked Rust toolchain and Node 24.2+
or Node 22.18+ on the 22 line, run

```powershell
node tokens/export.mjs
node tokens/check.mjs
```

[The Rust example](../crates/flieder-design/examples/tokens.rs) validates
each palette and emits shared values. [The exporter](export.mjs) adds the
web body, type families and weights, spacing scale and zero-motion value.
[The CSS mapper](palette.mjs) resolves media queries and system colours.
[The signature renderer](../email/render.mjs) combines the plain text with
the dark and light palettes. CI compares the JSON, CSS and both HTML
signatures against fresh in-memory output. Regenerate the
[offline deck](../presentations/README.md#start-a-presentation) after
changing the embedded stylesheet. Update the source,
regenerate all affected documents, examples and drawings, then run each
medium's checks. Review rendered contrast separately.
