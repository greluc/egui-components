# Flieder for the web

Open the [local gallery](index.html). Change language and appearance while
editing a station guide. Clear the title to try the error path. Open a
preview, dismiss with Escape and check the return focus. The example runs
offline with no storage or submission to a server. Under **Templates and files**,
choose a publication and edition or paper size. Reports, technical references
and guides offer A4 portrait and landscape for Word, Writer and PDF. Drawings
also offer A3 landscape. Open the HTML articles in place to keep access to
the styles and fonts. Choose their print layout in the article. The template chooser
links 263 downloads and six articles. Templates start in Dark independently
of the gallery's appearance.

Under [Logos and symbols](index.html#marks), download the greluc personal
and LucWerk project logos for light surfaces, their black symbols for print
or the [16 px LucWerk symbol](../brand/marks/lucwerk/symbol-16-on-violet.svg)
for violet backgrounds. See the [artwork guide](../brand/marks/README.md)
for all variants. The gallery shows the LucWerk logo on violet and its name
as text in forced colours and in print. The shared stylesheets work
independently of the gallery artwork.

## Use the CSS

Copy [tokens.css](tokens.css) and [flieder.css](flieder.css) in that order.
Keep the local [Noto files and licence](../crates/flieder-egui/assets/noto-sans/)
or update the two font URLs for your asset layout. Use a UTF-8 document with
the actual language and base direction. The declarations are ready to use.
The gallery's separate [page stylesheet](gallery.css) and [script](gallery.js)
illustrate a two-pane application.

```html
<!doctype html>
<html lang="de-DE" data-mode="system" data-print="dark">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Entwurf prüfen · LucWerk</title>
  <link rel="stylesheet" href="tokens.css">
  <link rel="stylesheet" href="flieder.css">
</head>
<body class="flieder">
  <main>
    <h1>Entwurf prüfen</h1>
    <form method="get" action="/vorschau">
      <label for="subject">Titel (Pflichtfeld)</label>
      <input id="subject" name="title" required dir="auto">
      <label class="option"><input type="checkbox" name="date">Datum anzeigen</label>
      <div class="actions">
        <button class="primary">Vorschau öffnen</button>
        <a href="/entwuerfe">Alle Entwürfe</a>
      </div>
    </form>
  </main>
</body>
</html>
```

Connect both routes to the host. For sensitive data use a private flow with
no values in URLs. Retain the form and focus on failure. Give each field
a visible label, a meaningful name and a text correction linked only while
invalid. See the [complete interaction contract](../docs/design/README.md).

- Omit `data-mode` on the root or use `system` to follow colour scheme
  and increased contrast. Pin `dark`, `light`, `dark-contrast` or
  `light-contrast` for a personal choice. Forced colours take priority.
  With no colour scheme signal, the canvas is dark. Browsers can [report
  light even without an explicit preference](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-color-scheme).
  Treat that report as a light system setting.
- Print and browser PDF default to Dark in System. Increased contrast selects
  Dark high contrast. A fixed mode carries through to print. The optional
  `data-print="dark"` documents this default. To request a light paper copy
  regardless of the screen mode, use `data-print="light"`. Review background
  graphics in print preview. [User print settings take priority](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/print-color-adjust).
- Put `flieder` on the content container. Native checkboxes and radio
  buttons need a wrapping `label.option`. `fieldset` and `legend` group
  choices. `.actions` wraps commands, `.primary` emphasises one button.
  Use `.secondary` for supporting text, `.error` for corrections and
  `.status` with a live role for feedback. Include words with [icons](../icons/README.md).
- Use native `dialog`, `details`, `progress`, table captions and scoped
  header cells. Include the current progress in a visible label. Allow
  keyboard and touch dismissal and restore the invoker.
- Use [desktop controls by default](#resolve-control-size). Confirm touch
  availability before enabling larger targets. See the [density
  contract](../docs/design/density.md) for role sizes.
- Match layout changes to content minima. The form stacks below 52.5rem
  and caps the workspace at 90rem. Place skip links before repeated controls,
  preserve browser zoom and use logical positions. Do not copy the forms
  stylesheet onto unrelated native range, file or colour pickers without
  checking their platform-specific hit areas.

## Corrections and short error labels

Load [status.css](status.css) after the [token sheet](tokens.css) and
[component styles](flieder.css). The [status example](status.html)
uses the same rules with native radio buttons. Add
`data-flieder-status="neutral"` to the `.flieder` container for the
[neutral status inks](../tokens/README.md#neutral-status-inks).
The attribute changes error, warning and success together. It leaves
the link, focus and action roles alone.

Use `.error-message` for a correction that can wrap and `.error-label`
for a short, passive label. Both take a decorative inline
[Tabler X](../crates/flieder-egui/assets/tabler/x.svg) followed by
localised text. Keep the [licence](../crates/flieder-egui/assets/tabler/LICENSE)
with distributed copies. In neutral Light high contrast the correction
keeps dark red text beside a coral cross on black. The short label places
both text and symbol on black. Keep links outside that label and underline
them. The symbol follows the text size and leading edge. Forced colours
use the system text colour with an outlined cross.

```html
<section class="flieder" data-flieder-status="neutral">
  <h2>Review</h2>
  <span class="error-label">
    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
         stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path d="M18 6l-12 12M6 6l12 12"/>
    </svg>Error
  </span>
  <p class="error-message">
    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
         stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path d="M18 6l-12 12M6 6l12 12"/>
    </svg>Enter a title for the document.
  </p>
</section>
```

Link a field correction with `aria-describedby` while the field is invalid.
Keep both indicators out of the tab order. For a new failure use a single
announcement. Avoid separate alerts on the short label and the correction.

Omit the neutral attribute for the brand or a profile with its own status
inks. The classes then use `--flieder-error` for the text and symbol.
A profile can supply `--flieder-error-mark` and `--flieder-error-surface`
as a validated pair on its own container. Reapply the chosen profile on
each nested `data-mode` container. Test its actual backgrounds and keep
personal overrides out of forced colours. Existing `.error` markup still
works without the extra stylesheet.

## Resolve control size

Set `data-density` on the `.flieder` container to `automatic` (the default),
`comfortable`, `compact` or `touch`. Store this preference separately from
current input capabilities. A small screen, zoom, missing pointer information
or a coarse pointer alone always leave automatic sizing at the desktop
default. A stored touch preference takes effect only with confirmed touch.

| `data-input` | Automatic | Comfortable | Compact | Touch |
| --- | --- | --- | --- | --- |
| Missing, unknown or precise only | Comfortable | Comfortable | Compact | Comfortable |
| `hybrid` | Touch | Comfortable | Compact | Touch |
| `touch` | Touch | Touch | Touch | Touch |

For a script-free host, set `data-input="touch"` on the same container only
when touch is confirmed and no precise pointer is available. Use `hybrid`
for both. Update or remove the attribute as devices change. Leave it out
when the host has no device report. Neither the window width nor a saved
size is a capability report.

For a Rust/WebAssembly application, use the [host binding](../crates/flieder-web/README.md)
from your existing entry point. Keep the returned binding alive while the
root is mounted. Omit the standalone script in this case.

For standalone pages, load the generated [input.js](input.js) with `defer`
before the application script. It embeds the same Rust module and its
browser bindings. It needs no separate Wasm request and works offline.
Call `const disconnect = fliederInput(document.body)` and use `disconnect()`
when unmounting. Rebinding the same root releases the previous binding.

The [Rust adapter](../crates/flieder-web/src/input/binding.rs) owns
`data-input`. It accepts a positive
[maximum touch point count](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/maxTouchPoints)
together with a coarse pointer report, or a
[trusted](https://developer.mozilla.org/en-US/docs/Web/API/Event/isTrusted)
[pointer release from a touchscreen](https://developer.mozilla.org/en-US/docs/Web/API/PointerEvent/pointerType).
The latter changes the next frame, keeping the pressed target in place.
A fine pointer alongside touch identifies a hybrid. Returning to the page
or changing the coarse pointer report rechecks the available devices.

Pass a native select as the optional second argument to display the active
choice and disable unavailable sizes. Use the four preference values as
option values, in the local language for the visible text. Restore the
saved `data-density` before calling the adapter. Persist only changes made
by the user. The adapter leaves an unavailable preference on the container
and restores it in the picker when the device returns. Mark the Touch option
`disabled` in the initial HTML. Keep `data-input` unset until the adapter
runs. If WebAssembly is missing, blocked or unable to bind the root, the
[loader](input-loader.js) keeps the manual desktop choices working without
making device queries. Keep the host's content security policy in force.

## Rebuild the offline adapter

Edit the Rust source or [loader](input-loader.js). Generate `input.js`
from the [standalone entry point](../crates/flieder-web/examples/flieder_input.rs)
on Windows with the pinned Rust toolchain, Node, the locked
[browser tools](#reproduce-the-checks) and `wasm-bindgen` CLI 0.2.131 on
`PATH`. The [workflow](../.github/workflows/ci.yml) verifies the Windows
archive. To build the CLI locally, use
`cargo install --locked --version 0.2.131 wasm-bindgen-cli --root $tools`
and add `$tools/bin` to the process path.

```powershell
rustup target add wasm32-unknown-unknown
node web/build-input.mjs
node web/build-input.mjs --check
python -B web/offline.py presentations/index.html "$env:TEMP/standalone.html"
Copy-Item -LiteralPath "$env:TEMP/standalone.html" -Destination presentations/standalone.html
```

Use a fresh destination for the standalone export. Check in both generated
files together. Repeat the browser checks below and the
[presentation checks](../presentations/README.md).

## Build a workspace

Design D uses a horizontal application header. The active workspace
has a 3-point line below its label. In Dark the line and primary action
are lime. In Light both are violet. The local tabs use a tinted fill and
a violet lower edge. The inspector takes the same violet on its top edge.
A four-point marker at the start of a row and a frame around a selected
picture keep selection distinct from keyboard focus. The two high-contrast
modes use their own colour pairs.

Place the workspace tabs inside `.mast`. Put `.kicker` above the title
inside `.heading` and the compact command group beside it. The shared
layout caps content at 1,800 CSS pixels at the default font size. The
inspector takes 340 to 456 pixels where there is room. Sizes scale with
the root font. A chart caption has its own inset. Allow space inside
the chart for axis labels. Scale SVG text along with its view box.

Open the [working example](workspace.html) directly from disk. Its
[workspace stylesheet](workspace.css) extends the common controls.
For a gallery, add [records.css](records.css) after the workspace rules.
Use `class="flieder workbench"` on the body. Load [input.js](input.js),
[navigation.js](navigation.js) and [workspace.js](workspace.js) in order
with `defer`. The [sample host](example.js)
owns the records, sorting, access to data, confirmation and translations.
Its local illustrations come from [previews.js](previews.js), loaded
before the sample script. Replace those illustrations with your own
content. Decorative previews are hidden from assistive technology.
Give meaningful images a text equivalent in the host.
Keep the [Tabler licence](../crates/flieder-egui/assets/tabler/LICENSE)
with copies of the outline paths.

```js
fliederInput(document.body, document.querySelector('#density'));
const navigation = fliederNavigation(document.body);
const arrange = fliederCommands(document.querySelector('.commands'),
    document.querySelector('#more'), navigation);
const showList = fliederInspector(document.querySelector('.split'),
    document.querySelector('#details'), document.querySelector('#back'));
```

- Name each menubar and tablist. Use direct child buttons with stable IDs.
  Pair `aria-controls` with a named manual popover or tab panel. Set one
  tab stop per strip. The active tab needs `aria-selected="true"` and
  an associated visible panel. Place local tabs inside `.panel-head`.
  Keep the panel menu beside the scrolling strip. `navigation.activate(tab)`
  reveals the controlled panel and focuses its tab.
- F10 or unmodified left Alt reaches the menu when the browser forwards
  the key. Arrows move within a strip. Escape returns to the opener.
  Give unavailable menu commands `aria-disabled`, `aria-describedby`
  and a visible explanation trigger. Set `data-explanation` to a dialog
  ID for F1, Enter or tap. Keep critical commands outside overflow groups.
- Put search first and the actions menu trigger last in `.commands`.
  Keep one primary action. Add `data-priority` to optional buttons.
  Lower numbers move into the menu first. The same element retains its ID
  and listeners. Call `arrange()` after changing labels. The resize observer
  handles changes in available space.
- Use `.split` with the list first, the details button and a named
  inspector. The button points to the inspector via `aria-controls`.
  Below 52.5rem the focused pane stays open. `showList()` returns to the list.
  Use `.collection` around a named table. Keep sortable headings in
  `thead`, row identifiers in `th` and the selected state on their
  toggle buttons. Preserve object keys through filtering and sorting.
- Wrap a label, input and correction inside `.field` so they can be
  scrolled into view together. Use `.fields` for aligned label and
  control pairs. `fliederRange(input, output, unit)` binds a native range
  to a separate readout and returns a refresh function. Link the input
  to the title only. Set `aria-orientation="vertical"` for a vertical track
  and override `--flieder-range-length` on that input to set its length.
  Give every chart an equivalent table. The `.plot` surface separates
  decorative grid lines from meaningful series.

### Work with records

Choose Pictures, Table or Data sheet. Each view shares the same object
IDs, search, review filter and selection. A picture or an item in the
data sheet list selects one record. The Compare buttons under pictures
and the table rows toggle individual records in the shared selection.
Choose Compare in the command group to inspect the selected records
side by side in a table. Escape returns focus to the command.
Filtering does not clear a selection. The status reports both counts.
The deletion dialog names all affected records, including filtered ones.

Use `.cards` for the picture grid, `.collection` for a horizontally
scrollable table, and `.rail` for the data sheet list. Mark the current
view with a real tab and its associated tab panel. Resolve each button's
`aria-pressed` from the single selection in the host. A narrow inspector
opens on Details. Back returns to the list. When switching views from
inside a narrow inspector, reveal the list on tab focus. Preserve the
current object, sort order and filters.

### Upgrade an existing site

Replace both the selected token sheet and `flieder.css`. Existing
`button.primary` markup selects the standard action automatically.
Keep the standard focus ring separate from the button edge.
Use `data-immediate` on protected regions. Reduced motion and live
messages take effect without transitions.

For personal profiles retain the complete saved palette, including
`accent-fill` and `on-accent`. Add the [interactive roles](../tokens/README.md#resolve-the-standard-workspace)
when supplying a custom palette. Resolve `--flieder-nav-marker` from
`--flieder-marker` unless the profile supplies a separate workspace
underline. Apply screen-only overrides alongside
the selected mode and respect forced colours. Test both independent
paper choices and automatic system changes before distributing a copy.

## Choose colours without JavaScript

Load [tokens-radio.css](tokens-radio.css) as the token sheet, followed
by [flieder.css](flieder.css). The [working example](appearance.html)
uses native keyboard navigation. Reserve the radio group names `scheme`
and `print` for one appearance picker per document. Localise each legend
and label while keeping the values stable.

```html
<fieldset class="scheme">
  <legend>Appearance</legend>
  <label><input type="radio" name="scheme" value="system" checked>System</label>
  <label><input type="radio" name="scheme" value="dark">Dark</label>
  <label><input type="radio" name="scheme" value="light">Light</label>
  <label><input type="radio" name="scheme" value="dark-contrast">Dark high contrast</label>
  <label><input type="radio" name="scheme" value="light-contrast">Light high contrast</label>
</fieldset>
```

The generated selectors use `:has(...:checked)`. The alternative keys
`contrast-dark` and `contrast-light` select the same contrast palettes.
System is the fallback for an absent selection, unknown values and
browsers without `:has()`. A host can supply other profiles in its own
stylesheet. Preserve system colours when forced colours are active.

An optional second fieldset can offer `name="print"` with values
`follow` and `light`. The latter requests light paper independently of
the screen choice, as does a fixed `data-print="light"` on the root.
The host can restore saved choices by rendering the checked attributes.

### Keep fixed screen and print colours independent

By default, `forced-colors: active` sets the colour variables to system
colours for every choice, including print. To limit this mapping to the
checked System radio on screen, opt in on the root of a page that uses
`tokens-radio.css`. Keep the screen fieldset above and add a print group.

```html
<html lang="en-GB" data-flieder-forced-colors="system-screen">
```

```html
<fieldset class="scheme">
  <legend>Print colours</legend>
  <label><input type="radio" name="print" value="light" checked>Light</label>
  <label><input type="radio" name="print" value="dark">Dark</label>
  <label><input type="radio" name="print" value="dark-contrast">Dark high contrast</label>
  <label><input type="radio" name="print" value="light-contrast">Light high contrast</label>
</fieldset>
```

In this mode, choose either `print` or `paper` as the group name. Both
accept the same contrast aliases as `scheme`. Omit `data-print="light"`
when offering a choice because it always requests Light. Without a fixed
print selection, the usual print defaults apply.

In Light, the print canvas takes its white from `--flieder-panel`. This
also applies when printing follows a light screen choice. Use
`<body class="flieder">` with the two stylesheets above. Both the page
and its body use the print canvas. Light on screen keeps its own surface.

The four fixed screen choices and all four print choices keep their
colour variables under forced colours. Returning to System on screen
immediately restores system colours. A script restoring a saved choice
can set the radio's `checked` property. Keep `forced-color-adjust: auto`
so the browser can override rendered colours in every mode.

### Choose the A4 page layout

Open the [offline print example](print.html) with JavaScript disabled.
Tab moves between Screen, Print colours and Page layout. Arrow keys
change the current choice. The example starts with System on screen,
Light on paper and A4 portrait. Change the screen colour and open print
preview to check that the paper choices are independent.

Use `tokens-radio.css` followed by `flieder.css`. Set `data-flieder-page="a4"`
on the root and add this group alongside the colour groups. This also
enables the four independent print palettes. Set
`data-flieder-forced-colors="system-screen"` separately if required.

```html
<fieldset class="scheme">
  <legend>Page layout</legend>
  <label><input type="radio" name="orientation" value="portrait" checked>A4 portrait</label>
  <label><input type="radio" name="orientation" value="landscape">A4 landscape</label>
</fieldset>
```

Use `--flieder-document-paper` for the table and odd body rows, and
`--flieder-document-stripe` for even body rows. Both come from the
selected document palette, including when it differs from the system.
Light print uses white paper and a separate pale grey stripe. The two
high-contrast modes use the same surface on both rows and a contrasting
divider. Forced system colours use `Canvas` for both surfaces. Refresh the
[token sheet and publication styles](../documents/site/README.md#reuse-headings-and-tables) together
when rebuilding offline pages.

| Choice | Group `print` | Equivalent in `paper` |
| --- | --- | --- |
| Light | `light` | `light` |
| Dark | `dark` | `dark` |
| Dark high contrast | `dark-contrast` | `contrast-dark` |
| Light high contrast | `light-contrast` | `contrast-light` |

Both groups accept either order of the contrast keys. Use only one group
in a document. Portrait requests 20 mm on every side. Landscape requests
20 mm at the sides and 15 mm at the top and bottom. These are named CSS
pages. Check support in the host's print engine and print at actual size.
Omit the A4 attribute on technical drawings and labels with their own page
sizes. Their print geometry remains with the host.

## Reproduce the checks

The gallery runs offline without runtime packages. The [private test
manifest](tests/package.json) and [lockfile](tests/package-lock.json)
pin Playwright and axe-core for the gallery, articles and slides,
esbuild-wasm for the offline adapter and the Nu Html Checker for
publication HTML and CSS. The checker requires Java on the path.

On Windows, set `$env:TEMP` to an empty task directory. Run these commands
from the repository root in PowerShell 7. The initial download needs
network access. In the same session, repeat the Java and Node commands
to run the checks offline.

```powershell
$tools = Join-Path $env:TEMP 'browser-tests'
New-Item -ItemType Directory -Path $tools | Out-Null
Copy-Item -LiteralPath 'web/tests/package.json','web/tests/package-lock.json' -Destination $tools
$env:npm_config_cache = Join-Path $env:TEMP 'npm-cache'
$env:NODE_PATH = Join-Path $tools 'node_modules'
$env:PLAYWRIGHT_BROWSERS_PATH = Join-Path $env:TEMP 'browsers'
npm ci --prefix $tools --include=dev --ignore-scripts --no-audit --no-fund &&
& (Join-Path $env:NODE_PATH '.bin/playwright.cmd') install chromium firefox webkit &&
java -jar (Join-Path $env:NODE_PATH 'vnu-jar/build/dist/vnu.jar') --also-check-css --skip-non-html --errors-only documents/site web/tokens.css web/tokens-radio.css web/flieder.css web/status.css web/status.html &&
node web/tests/gallery.cjs &&
node documents/site/test_publications.cjs &&
node presentations/test_slides.cjs
```

Alternatively use matching preinstalled engines via `FLIEDER_CHROMIUM`,
`FLIEDER_FIREFOX` and `FLIEDER_WEBKIT` executable paths. Inspect the
[verification record](../docs/design/verification.md) for what the assertions
cover. The [workspace tests](tests/workspace.cjs) cover the computed colours
of both tab levels, the inspector, table header and primary action,
personal overrides, focus rings, hit areas, the three collection views,
filtering, comparison, keyboard navigation, touch and print.
The [input tests](tests/input.cjs) cover missing and contradictory reports,
hybrid and touch-only devices, disabled sizes, disconnection, restoration,
independent roots and desktop fallback under a restrictive browser policy.
The [status tests](tests/status.cjs) cover error labels, wrapping corrections,
personal overrides, nested modes, forced colours and enlarged RTL text.
The [radio tests](tests/radio.cjs) disable JavaScript and exercise
keyboard selection, print and host-provided input capabilities at
320 CSS pixels and enlarged text. Chromium
also emulates increased contrast. The [forced colour tests](tests/forced-colours.cjs)
check the screen and print variables in all three engines with and without
JavaScript. They compare the computed backgrounds of `html` and `body`
with each print palette, including white for Light. With forced colours
enabled, browsers that adjust colours use the system canvas as the
reference. Browser emulation cannot replace real touch and assistive technology.

The [page format tests](tests/page-format.cjs) use the keyboard to select
every palette and orientation before and after a screen change. Chromium
produces an in-memory PDF for each combination. The tests measure the sheet
and all four margins at 100% and check independent drawing and label sizes.

To check an existing host, use an offline copy of its page with the same
labels, scripts and styles. Swap only the token sheet and add the root
attribute. Repeat each screen and print choice with scripts enabled and
disabled. Compare all 27 colour variables and the body's computed background
against the host. For Light print without forced colours,
`getComputedStyle(document.documentElement).backgroundColor` and
`getComputedStyle(document.body).backgroundColor` should both report
`rgb(255, 255, 255)`. Return to System on screen with forced colours active
and check that `--flieder-canvas` reads `Canvas` again. Check any host-specific
chart or illustration rules separately.
