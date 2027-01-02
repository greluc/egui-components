# Flieder design contract

[Design D](../adr/0012-design-d.md) is the common application standard.
People should be able to see what is happening, choose their next step and
recover from a mistake. Begin with the task and its reading order. Make the
current object, consequences and available actions explicit. Test the task
after changing language, size, mode and input method in mid-edit.

Use [greluc](../../brand/marks/README.md) for personal attribution and
LucWerk for projects. Hosts keep their own artwork and personal themes.
The [brand handbook](../../brand/handbook.md) covers voice, imagery,
print and publication. Use the [standards notes](research.md) to distinguish
external requirements from the greluc choices below.

| Deliverable | Contract and example |
| --- | --- |
| Any language or framework | [DTCG exchange](../../tokens/README.md), [icon policy](../../icons/README.md) |
| Web | [Ready CSS](../../web/README.md), [working form](../../web/index.html) |
| Rust | [Components](../components.md), [host contract](../hosting.md), [egui matrix](egui.md), [native integrations](integrations.md) |
| Office and print | [Slides](../../presentations/README.md), [reports, references and manuals](../../documents/README.md), [drawings](../../drawings/README.md), [email](../../email/README.md) |
| Adoption | [Identity](../adr/0010-identities.md), [media](../adr/0005-flieder.md), [personal themes in egui](../adr/0006-personal-themes.md), [evidence and release checks](verification.md) |

## Resolve appearance

1. Preserve platform overrides. In forced colours use system surface, text,
   button, link, selection and focus pairs. Leave user styles, text scaling,
   large cursors, reduced motion and contrast independent. Where the platform
   exposes only a contrast flag, use the matching high contrast palette.
2. Start in **System** and keep any fixed personal choice. In System resolve
   lightness and increased contrast independently, listen for changes and
   retain the stored preference. Flieder defaults to dark without a signal.
3. Apply the full palette atomically to content, controls, chrome, portals,
   menus, embedded pages, charts and any additional viewport. Preserve focus,
   input composition, scroll anchors and selection. Do not animate palette
   changes through illegible intermediate colours.
4. Choose density from simultaneous input capabilities and personal preference.
   Language, mode, commands and permissions are independent of density.

In egui, resolve the [personal theme](../hosting.md#personal-themes) for
the current view and mode. Use the shared Flieder default when no
personal or explicit team choice applies. The colours below describe
that shared default. Check contrast, focus, selection and non-colour cues with every theme.

Use **Dark** as the default for fixed editions, including the handbook,
email signature, Office templates and PDFs. In System, export HTML in Dark
or Dark high contrast when increased contrast is active. Preserve a fixed
choice on export. Keep the [light drawing proofs](../../drawings/README.md)
for physical checks at actual size.

| Mode key | Canvas | Panel | Primary text | Minimum text | Boundary and focus |
| --- | --- | --- | --- | --- | --- |
| `dark` | `#10181E` | `#202E39` | `#F7F9FC` | 4.5∶1 | 3∶1 |
| `light` | `#F4F6F7` | `#FFFFFF` | `#19222D` | 4.5∶1 | 3∶1 |
| `dark-contrast` | `#000000` | `#000000` | `#FFFFFF` | 7∶1 | 3∶1 |
| `light-contrast` | `#FFFFFF` | `#FFFFFF` | `#000000` | 7∶1 | 3∶1 |

**Shared default.** Use the [workspace hierarchy](workspaces.md) throughout
desktop and web applications. Pair `accent-fill` with `on-accent` for text and
icons. Dark uses lime with dark ink. Light uses deep violet with white.
The high contrast modes retain the violet identity field with white.
Ordinary controls, menus and idle tabs have neutral surfaces. Keep the
violet brand field, white body copy and short lime highlights (#B2EC5E)
for identity and publication. Preserve logo clear space and user content.
For [documents](../../documents/README.md) use the paper mode's
`document-heading` token for the title, contents heading and all six
heading levels. Use `#BD75FF` on dark paper and `#6720B0` on light paper
in both standard and high contrast editions. A title on a violet brand
cover uses `brand.highlight` (`#B2EC5E`). Underline links and use the
`document-link` token in both visited and unvisited states. Follow the
[print spacing and table rules](../../documents/README.md#spacing-and-tables)
for each heading and the first block beneath it.

Resolve interface `accent` and `marker` independently of publication ink.
The dark selection surface keeps violet text above 4.5:1. Dark high
contrast uses a brighter violet to reach 7:1 on the selected row.
For active toggles use the paired selection ink on its own fill.
Keep personal accents, system pairs, safety and domain roles intact.

| Layer | Dark | Light |
| --- | --- | --- |
| Header / control | `#17181A` / `#202E39` | `#FFFFFF` / `#FFFFFF` |
| Frame / divider | `#384955` / `#384955` | `#CED5DE` / `#CED5DE` |
| Secondary / functional border | `#C0CDD8` / `#708593` | `#4E5E6D` / `#78848F` |
| Selection / marker | `#362657` / `#BD75FF` | `#EDE6F9` / `#6720B0` |
| Navigation marker | `#B2EC5E` | `#6720B0` |
| Plot and table header / grid | `#15212B` / `#253541` | `#E9EDF0` / `#DDE2E8` |
| Primary fill / ink | `#B2EC5E` / `#152305` | `#40216D` / `#FFFFFF` |
| Hover / press | `#C5F789` / `#98D448` | `#522E81` / `#2C144E` |

**Meaning.** Decorative frames, dividers and grid lines can recede. Use
`border` for any essential edge. Check status ink separately from the tab
marker and focus. Pair a status with text and a symbol. Keep domain signals
under the host's control. [Decision 0012](../adr/0012-design-d.md)
defines the saturation and migration rules.

| Mode | Accent | Error | Warning | Success |
| --- | --- | --- | --- | --- |
| Dark | `#BD75FF` | `#FF8C80` | `#FFC472` | `#50DCAD` |
| Light | `#6720B0` | `#B60018` | `#945405` | `#086A4A` |
| Dark high contrast | `#C383FF` | `#FF7A6B` | `#FFBA00` | `#00FF81` |
| Light high contrast | `#6720B0` | `#900014` | `#703400` | `#004F30` |

These are the brand defaults. For personal accents use the
[neutral status colours](personal-themes.md#neutral-status-colours).
Keep the backing under the entire short label and only under the cross
beside running error text.

**Colour pairs.** `canvas` is the workspace, `panel` groups related content,
`control` is an input surface and `selection` marks a selected or active item.
Use `text`, `secondary`, `accent`, `success`, `warning` and `error` on these
four surfaces. Pair `border` with each adjacent surface. In a text edit,
reverse to `control` ink on `accent` for the marked range. Keep a separate
caret and focus indicator. Test actual rendered pairs, including hover,
disabled explanations and image overlays. The core compares unrounded WCAG
ratios for opaque sRGB. Hosts must check compositing and system overrides.

## Build from available space

Measure the content box **after** safe insets, zoom, sidebars and split
windows. Use logical CSS pixels, dp or toolkit points. Let the platform
convert these once to device pixels. Reflow on resizing, rotation, scaling,
keyboard appearance and movement across monitors. Preserve the active record
and show the focused field above the on-screen keyboard.

| Available width | Class | Eligible arrangement |
| --- | --- | --- |
| Below 600 | Compact | Single task. Full-width inputs and a return path to the list. Collapse secondary navigation. |
| 600–839 | Medium | One reading column. Related fields can share a row if both labels and errors fit. |
| 840–1199 | Expanded | List and detail, or content and navigation. Stack when either minimum fails. |
| 1200–1599 | Large | Optional third region for an inspector or reference. Keep secondary panes dismissible. |
| 1600 and above | Wide | Centre the reading area. Give extra width to timelines, diagrams or an additional task pane as needed. |

Fit at most three related panes. For each candidate count, require the sum of
translated minima, internal padding, focus clearance and all inter-pane gaps
to fit. Reduce the count until they do. Never reorder controls visually ahead
of their focus order. In a short landscape window, allow vertical scrolling
and let a fixed toolbar rejoin the document. At 4K and ultra-wide sizes avoid
scaling text with the monitor resolution. Cap long Latin prose near 66
characters per line and check the measure with readers in each script.
Scroll a two-dimensional object locally. Offer the same data in a list or
table and keep surrounding tasks reflowable.

**Spacing.** Start with 4, 8, 12, 16, 24, 32, 48 and 64 units. Use 12 for
notice insets, 16–24 around a group and 32–64 between major regions. Use
flat surfaces, 2-unit control corners and 1-unit functional edges, increased
to 2 in high contrast. Align text to logical start. Keep one strong primary
action per task and give destructive actions their own explicit verb.

**Type.** Use [Noto Sans](../../crates/flieder-egui/assets/noto-sans/README.md)
Regular and SemiBold. Desktop starts at 12 for supporting text, 14 for
body text and 20 for headings. Control labels start at 13, 14 or 16
according to the [effective size](density.md). Web prose starts at 1rem with roughly
1.5 line spacing. Use tabular numerals for comparable quantities, a suitable
monospace for code and aligned data, and tested script-specific fallbacks.
Grow a row with its content. Preserve full text when clipped in a data grid
through a keyboard- and touch-accessible detail view.

## Input and states

| Simultaneous capabilities | Minimum target in each direction | Default clear gap |
| --- | --- | --- |
| Confirmed touch only, or confirmed hybrid on Automatic or Touch | 48 | 12 |
| Desktop default, including unknown input, or explicit Comfortable on desktop or hybrid | 36 | 8 |
| Compact desktop preset or explicit Compact on desktop or hybrid | 28 | 6 |

Use the [control size matrix](density.md) to resolve a saved choice.
Start at Comfortable until a device report or direct touch confirms touch
input. A saved Touch choice stays inactive without confirmation.
On a hybrid, restore an explicit Compact or Comfortable choice while a
precise pointer remains available. Keep that choice when a capability
change temporarily calls for Touch. A Compact viewport is a width class.
Resolve it after zoom and fixed insets without changing control size.
Reserve each complete hit area. Segments within one group share dividers.

Apply the larger platform minimum where necessary. Test hit bounds after
host scaling, including icons, check labels, row commands, tabs and close
controls. Keep an enlarged invisible hit area inside its allocation.
Never shrink the UI on a mouse move. A visible glyph can be smaller than its
target. Inline text links retain readable line spacing and visible underlines.

| Condition | Required behaviour |
| --- | --- |
| Rest / hover | Show the label and affordance at rest. Hover reinforces the edge. Additional information also opens by focus or tap, stays available and can be dismissed. |
| Focus / selected | Keep a 2-unit contrasting outline with a 1-unit clear gap around commands. Reserve space at clips and scroll edges. Mark persistent selection separately by underline, tick or text and expose its state. |
| Press / cancel | Confirm press visually. Activate ordinary commands on release inside the target and allow cancellation. Reserve immediate activation for an explicit host choice. Ignore key repeats and duplicate pointer events on that path. |
| Read-only / disabled | Preserve selection and copying where useful. Expose read-only separately. Explain unavailable commands visibly and retain readable labels. Never make a tooltip the only explanation. |
| Empty / loading | Explain the empty state and a useful next action. Use labelled progress with units or a static polite status for unknown duration. Keep cancellation available when safe. |
| Invalid / failed | Keep the draft. Identify the field and the correction. Link a summary to individual errors for longer forms. Announce new failures once. Offer a safe retry and distinguish unsaved changes. |
| Success / destructive | Confirm what changed and where. Support undo where possible. For an irreversible action, name its scope and consequence and let the user cancel before committing. |

Use Tab and Shift+Tab between controls, arrow keys inside composites and
Escape to dismiss transient layers. Support visible alternatives to drag,
pinch, swipe, long press, shortcuts and hover. Let a modal receive focus,
contain its tab sequence and restore focus to the invoker or a logical
successor. Keep background content inert. Avoid nested modal workflows.
Keep help and navigation in predictable positions. Preserve previously
entered values within a process. Allow paste, password managers and an
accessible authentication path. Warn before timeouts and allow extensions
when possible.

**Motion.** State changes should be understandable in a still image.
Use 120 ms for short feedback. With reduced motion, switch immediately,
disable smooth scrolling, repeated decoration and spinners, and retain
static progress text. Provide pause and stop for moving media. Avoid flashes,
autoplay with sound and movement triggered only by device motion.

## Language and reading order

Use BCP 47 tags. Set the document language and mark passages that change it.
Keep `de-DE` and `en-GB` as working examples. Offer language names in their
own scripts. Use locale data for dates, times, plural categories, list
separators, decimal marks and units. Keep identifiers, commands, stored
numbers and timestamps independent of local formatting. Show the time zone
where an appointment or record could be ambiguous.

Keep grammar in complete messages with named parameters. Isolate inserted
mixed-direction text and preserve grapheme clusters in selection, truncation
and editing. Set page direction explicitly. Use auto direction for unknown
user text, logical margins and mirrored navigation arrows. Keep logos,
media transport, formulae and physical diagrams in their intended orientation.
Support IME composition without submitting on the commit keystroke.

Test label expansion, long unbroken strings, German compounds, Japanese
line breaks, Arabic mixed with serials and Latin annotations, combining marks
and emoji sequences. Check text rendering, copy and paste, caret movement,
reading order and speech independently. A passing translation lookup cannot
release a locale with failed shaping. See [the native limits](egui.md).
