# greluc brand handbook

[Read the handbook in Markdown](handbook.md) or [open the illustrated A4 edition](greluc.pdf).
Use Markdown for reflow and the PDF for the colour specimens, placement diagrams
and print proofs. The contents and bookmarks lead straight to each topic.

| Start here | Use it to |
| --- | --- |
| [Identity and language](handbook.md#identity-and-language) | Place an approved mark or the greluc sender and write in German or British English. |
| [Visual system](handbook.md#visual-system) | Choose a violet, set type and check the meaning of icons, images and charts. |
| [Interaction](handbook.md#interaction) | Adapt a task to available space, input, motion and writing direction. |
| [Applications](handbook.md#applications) | Prepare correspondence, presentations, technical references, user guides and drawings. |
| [Stewardship](handbook.md#stewardship) | Plan a migration, review an exception and check the finished work. |

Read the [design guidance](../docs/design/README.md) for implementation details.
For a working example, open the [web gallery](../web/index.html) or the
[HTML presentation](../presentations/index.html). Use the
[signature instructions](../email/README.md) with the [HTML](../email/signature.html)
or [plain text](../email/signature.txt) template.

Compare the [technical reference and user guide](handbook.md#references-and-user-guides)
for the same task before choosing a [document template](../documents/README.md).
Read [drawings and connections](handbook.md#drawings-and-connections) alongside the
[training sheets](../drawings/README.md) for mechanical drawings, circuit diagrams and
connector overviews. Keep each diagram and its instructions on the same revision.

## Edit the manuscript

Maintain [handbook.md](handbook.md). Use one line per paragraph and a blank line
between blocks. Its first three blocks set the cover. Each second-level heading
starts a chapter. Each third-level heading opens one page with a lead paragraph.
Fourth-level headings divide the page. Put one descriptive HTTPS link per line in
the final block of an article. Links identify the guidance consulted. The specific
palette, measures, examples and release decisions belong to greluc.

For articles listed in `FIGURES` in [build.py](build.py), the first block quote
describes the specimen. This text is also the PDF alternative. Other block quotes
are writing samples. Wrap each German sample line in
`<span lang="de-DE">…</span>`. Keep the map in step with any title changes.
Specimens read the [portable tokens](../tokens/flieder.tokens.json),
[signature](../email/signature.txt), [Tabler outlines](../icons/tabler/) and
[training schedule](../drawings/a4/connectors-example.svg).
Preserve the [Tabler notice](../icons/tabler/LICENSE) and
[Noto Sans licence](../crates/flieder-egui/assets/noto-sans/OFL.txt) with their assets.

## Build and review the PDF

Use Python 3.12 in a separate environment. Run from the repository root.
After installing the [pinned packages](requirements.txt) the build runs offline.
Use an output path in a dedicated temporary directory when comparing a draft
with the distributed file.

```powershell
python -m pip install -r brand/requirements.txt
python -B brand/build.py brand/greluc.pdf
python -B brand/check.py brand/greluc.pdf
```

The build checks glyph coverage, line widths and page fit. The verifier compares
the text, source links, examples and navigation with the manuscript and local
assets. It checks embedded Unicode fonts, tags, language changes and the
connection between links and their annotations.

Render every page, for example with Poppler and a task-specific temporary path.

```powershell
pdftoppm -r 120 -png brand/greluc.pdf (Join-Path $env:TEMP 'handbook')
```

Review the diagrams, reading order, link targets and type at actual size.
Check keyboard navigation and a screen reader in the intended reader software.
Proof the printed copy on the target paper. The automated checks alone establish
neither PDF/UA conformance nor successful use with assistive technology.
