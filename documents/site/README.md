# Read, print and reuse Flieder documents

Open an HTML edition directly in the checkout. The six articles work
offline and share [Flieder CSS](../../web/flieder.css), [tokens](../../web/tokens.css)
and local Noto Sans. Each template explains what to write. Each example
shows a completed document. The XML editions contain the same content
for publishing systems.

| Family | HTML template | HTML example | DocBook template | DocBook example |
| --- | --- | --- | --- | --- |
| Review report | [Report](report-template.html) | [Station guide review](report-example.html) | [Template XML](report-template.xml) | [Report XML](report-example.xml) |
| Technical reference | [Reference](technical-template.html) | [Draft preview interface](technical-example.html) | [Template XML](technical-template.xml) | [Reference XML](technical-example.xml) |
| User guide | [Guide](guide-template.html) | [Preview a draft](guide-example.html) | [Template XML](guide-template.xml) | [Guide XML](guide-example.xml) |

## Use an edition

The screen header uses the shared neutral header colour. The document
cover in Dark uses a lime title on violet. Light and high contrast covers
use the canvas. On paper, H1 to H6 and the contents title share
`--flieder-document-heading` on screen and in print. The violet shade follows
the current mode. Underlined contents links use `--flieder-document-link` and point
to the headings on the same page. Tab to **Skip to text**
for the main reading order. **System** follows the screen colour scheme and
increased contrast. Dark is the fallback without a colour scheme. Forced
colours take precedence. Without scripts the full text, section links
and browser print command still work. Controls start at the desktop
size of 36 CSS pixels, including in narrow windows. The shared
[Rust input adapter](../../web/README.md#resolve-control-size) confirms
touch before enabling 48 CSS pixels. If WebAssembly is unavailable or
blocked, links, appearance and print controls keep working at desktop size.

Choose **A4 portrait** (210 × 297 mm) or **A4 landscape** (297 × 210 mm)
in **Print layout**. This works from the keyboard, even without scripts.
Both layouts keep 20 mm side margins. Landscape uses 15 mm top and bottom
margins and a wider table. Screen text still reflows. The DocBook source
serves both layouts. Allow the browser to use CSS page size. If it ignores
named pages, set the orientation in the print dialogue or use the
[matching PDF](../README.md). Proof on A4 at actual size (100%).

**Print** and browser PDF output use Dark by default. An increased contrast
preference selects Dark high contrast. Choose a fixed mode in **Appearance**
to keep it on screen and in print. Enable background graphics for dark pages.
The stylesheet hides navigation and controls, keeps headings with the next
block and avoids breaks inside steps and table rows. Check pagination after
editing, especially with longer translations. See the
[W3C paged media](https://www.w3.org/TR/css-page-3/)
and [fragmentation](https://www.w3.org/TR/css-break-3/) specifications.

To distribute a single HTML file, use Python 3.11+ from the repository root.
Choose a new destination. The export includes both typefaces, their licence,
the CSS and the controls. The [browser bundle](../../web/input.js)
embeds the WebAssembly module, so readers need no separate download.
Keep the Markdown source for subsequent changes.

```text
python -B web/offline.py documents/site/guide-example.html path/to/guide.html
```

## Reuse headings and tables

For an existing page, load one token sheet and the three shared styles
in this order. The paths below start at the repository root.

1. [tokens-radio.css](../../web/tokens-radio.css) for [native print controls](../../web/print.html)
   or [tokens.css](../../web/tokens.css) for attribute selection
2. [flieder.css](../../web/flieder.css) for the base styles
3. [layout.css](layout.css) for the generated measurements
4. [publication.css](publication.css) for headings and tables

Apply `flieder` to the document container. Use one `h1` for the title,
including a title inside `main` without a cover. It leaves 14 pt before
the following paragraph. Use `h2` to `h6` for the first five chapter
levels and `role="heading" aria-level="7"` for the sixth. Mark a contents
heading with `class="contents-title"`.

The host chooses outer margins and column widths. For a full-width A4
document, use `body.flieder { margin: 0; }` to leave the side margins
to the named page. A 20 mm margin on each side leaves 170 mm in
portrait and 257 mm in landscape. Check two, three and six columns
in both orientations. With fixed layout and no column hints, the columns
share the available space equally. The table and odd body rows use
`--flieder-document-paper`. Even body rows use `--flieder-document-stripe`.
On white paper the Light stripe is `#F4F6F7`. Refresh the token sheet
and publication styles together. The palette resolves both colours for
the chosen screen and print modes independently.

Only the supplied article template adds [article.css](article.css)
after the shared styles. It controls the cover, navigation, page layout
and print selector. Its three-column proportions apply to
`class="article-table"`. When copying a complete article, include this
file and regenerate any offline bundle.

## Edit once

Edit [the report](../report/template.md), [technical reference](../technical/template.md)
or [user guide](../guide/template.md) and its companion example. Follow
[the document model](../model.py) for the Markdown subset and publication
metadata. Use a single title and lead paragraph. Place tables and steps
under a heading. Use two heading levels below the document title.

[The converter](docbook.py) generates a DocBook 5.2 article with sender,
edition, date, summary, nested sections, procedures and tables. Its XML
namespace is `http://docbook.org/ns/docbook`. A section's numbered
`xml:id` becomes the HTML heading ID. Section links can therefore change
when you insert or reorder headings. [The stylesheet](article.xsl)
renders the article during the build. It follows WAI guidance on
[page regions](https://www.w3.org/WAI/tutorials/page-structure/regions/),
[heading hierarchy](https://www.w3.org/WAI/tutorials/page-structure/headings/)
and [table headers](https://www.w3.org/WAI/tutorials/tables/).
The browser needs no XML or XSLT processor.

The article build uses Python 3.11+ and lxml. The browser test uses the
same Playwright engines and axe-core as the [web gallery](../../web/README.md).
Run the [Nu Html Checker with CSS validation](../../web/README.md#reproduce-the-checks)
on the articles and shared styles before browser testing.
The first command replaces the generated HTML and XML files. In Chromium,
the test switches orientation by keyboard and checks A4 dimensions and page
count for all six articles in both layouts. Portrait uses one page.
Landscape starts the last main section on the second sheet. The
[spacing and table contract](../README.md#spacing-and-tables) uses
[generated lengths](layout.css) in both orientations. The document title
occupies HTML h1. Chapter levels one to five use h2 to h6 and the sixth
uses the accessible heading role at level seven. Mark numeric columns
with `---:` in Markdown. The XML carries the right alignment and HTML
uses the `numeric` class, including on the column heading.

```text
python -B -m documents.site.build
python -B -m documents.site.build --check
python -B -m documents.site.test_site
node documents/site/test_publications.cjs
```

## Validate the XML

The [DocBook project](https://docbook.org/schemas/docbook/) publishes
the 5.2 standard and maintained schemas. Use both the 5.2.1
[RELAX NG grammar](https://cdn.docbook.org/schema/5.2.1/rng/docbook.rng)
and [Schematron assertions](https://cdn.docbook.org/schema/5.2.1/sch/docbook.sch)
for the [two parts of validation](https://tdg.docbook.org/tdg/5.2/ch03).
Keep validation tools and schemas outside the repository.

```text
python -B -m documents.site.build --check --rng path/to/docbook.rng
```

Run the assertions on all six XML files with an XSLT 2 capable Schematron
processor. The reference check uses
[SchXslt2](https://central.sonatype.com/artifact/name.dmaus.schxslt/schxslt2)
with Saxon-HE. Compile `docbook.sch` with `transpile.xsl`, apply the result
to each article and inspect the SVRL reports for failed assertions or
reported problems. These checks cover the XML contract. Before publishing,
verify language, reading order, links, input methods and text fit with
the intended readers and devices.
