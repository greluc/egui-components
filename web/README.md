# Flieder for the web

Open the [local gallery](index.html). Change language and appearance while
editing a station guide. Clear the title to try the error path. Open a
preview, dismiss with Escape and check the return focus. The example runs
offline with no storage or submission to a server. Under **Templates and files**,
choose a publication and edition or paper size. Reports, technical references
and guides offer A4 portrait and landscape for Word, Writer and PDF. Drawings
also offer A3 landscape. Open the HTML articles in place to keep access to
the styles and fonts. Choose their print layout in the article. The gallery
links 263 downloads and six articles. Templates start in Dark independently
of the gallery's appearance.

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
  <title>Entwurf prüfen · greluc</title>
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
- Omit `data-density` or set it to `automatic` on the `flieder` element.
  A fine pointer alone gives Comfortable. Hybrid, coarse and unknown
  input use Touch. A fine pointer also enables explicit `compact` and
  `comfortable` settings on hybrid devices. Keep the saved choice if a
  pointer disconnects. Explicit `touch` works everywhere. See the
  [density contract](../docs/design/density.md) for role sizes.
- Match layout changes to content minima. The form stacks below 52.5rem
  and caps the workspace at 90rem. Place skip links before repeated controls,
  preserve browser zoom and use logical positions. Do not copy the forms
  stylesheet onto unrelated native range, file or colour pickers without
  checking their platform-specific hit areas.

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

## Reproduce the checks

The gallery runs offline without runtime packages. The [private test
manifest](tests/package.json) and [lockfile](tests/package-lock.json)
pin Playwright and axe-core for the gallery, articles and slides.

On Windows, set `$env:TEMP` to an empty task directory. Run these commands
from the repository root in PowerShell 7. The initial download needs
network access. In the same session, repeat the three Node commands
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
node web/tests/gallery.cjs &&
node documents/site/test_publications.cjs &&
node presentations/test_slides.cjs
```

Alternatively use matching preinstalled engines via `FLIEDER_CHROMIUM`,
`FLIEDER_FIREFOX` and `FLIEDER_WEBKIT` executable paths. Inspect the
[verification record](../docs/design/verification.md) for what the assertions
cover. The [radio tests](tests/radio.cjs) disable JavaScript, exercise
keyboard selection and print, and simulate fine, coarse, mixed and
absent pointer signals at 320 CSS pixels and enlarged text. Chromium
also emulates increased contrast and forced colours. Browser emulation
cannot replace real touch and assistive technology.
