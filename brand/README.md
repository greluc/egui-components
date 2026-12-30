# greluc and LucWerk brand handbook

Use [the artwork collection](marks/README.md) to choose between the personal
greluc signature and the LucWerk project mark. The [web gallery](../web/index.html#marks)
shows both in context. Keep personal correspondence in live text.

[Open the dark handbook](greluc.pdf) for the default screen edition. Choose
[the light A4 edition](greluc-light.pdf) for ordinary printing or
[read the Markdown](handbook.md) for reflow. Both PDFs share a manuscript,
chapter links, placement diagrams and colour specimens. Their page colours
are fixed. Interactive surfaces follow the system when it gives a preference
and use dark otherwise. Forced system colours take priority.

The [spacing and tables example](handbook.md#spacing-and-tables) on page 24
shows the [portable print rules](../documents/README.md#spacing-and-tables).
Page 32 shows the [calibrated title rule](../drawings/README.md#calibrated-sheets).
Use the [shared values](../tokens/document-layout.json) in a host renderer.

| Start here | Use it to |
| --- | --- |
| [Identity and language](handbook.md#identity-and-language) | Choose the sender, place the mark and write in German or British English. |
| [Visual system](handbook.md#visual-system) | Pair violet and lime, set type and check the meaning of icons, images and charts. |
| [Interaction](handbook.md#interaction) | Adapt a task to available space, input, motion and writing direction. |
| [Applications](handbook.md#applications) | Prepare correspondence, presentations, technical references, user guides and drawings. |
| [Stewardship](handbook.md#stewardship) | Plan a migration, review an exception and check the finished work. |

Read the [design guidance](../docs/design/README.md) for implementation details.
For a working example, open the [web gallery](../web/index.html) or the
[HTML presentation](../presentations/index.html). Use the
[signature instructions](../email/README.md) with the [dark](../email/signature.html),
[light](../email/signature-light.html) or [plain text](../email/signature.txt) template.

Compare the [technical reference and user guide](handbook.md#references-and-user-guides)
for the same task before choosing a [document template](../documents/README.md).
Read [drawings and connections](handbook.md#drawings-and-connections) alongside the
[training sheets](../drawings/README.md) for mechanical drawings, circuit diagrams and
connector overviews. Keep each diagram and its instructions on the same revision.

## Edit the manuscript

Maintain [handbook.md](handbook.md). Use one line per paragraph and a blank line
between blocks. Its first three blocks set the cover. Each second-level heading
starts a chapter. Each third-level heading opens one page with a lead paragraph.
Use levels four to six in order for subsections. All headings, including the
contents title, use the `document-heading` token on paper. Set the title
on both violet covers in the lime `brand.highlight`. Use `document-link`
for underlined contents entries and source links. Put one descriptive HTTPS link per line in
the final block of an article. Links identify the guidance consulted. The specific
palette, measures, examples and release decisions belong to greluc.

For articles listed in `FIGURES` in [build.py](build.py), the first block quote
describes the specimen. This text is also the PDF alternative. Other block quotes
are writing samples. Wrap each German sample line in
`<span lang="de-DE">…</span>`. Keep the map in step with any title changes.
The cover and attribution page use the [distributed artwork](marks/README.md).
Specimens read the [portable tokens](../tokens/flieder.tokens.json),
[signature](../email/signature.txt), [Tabler outlines](../crates/flieder-egui/assets/tabler/) and
[training schedule](../drawings/a4/connectors-example.svg).
Preserve the [Tabler notice](../crates/flieder-egui/assets/tabler/LICENSE) and
[Noto Sans licence](../crates/flieder-egui/assets/noto-sans/OFL.txt) with their assets.

## Build and review both PDFs

Use Python 3.12 in a separate environment. Run from the repository root.
After installing the [pinned packages](requirements.txt) the build runs offline.
The output path names the dark edition. The same run writes a second file
with `-light` before the extension. The verifier takes the dark file path and
checks the pair. Use a task-specific temporary path to compare draft editions
with the distributed files.

```powershell
python -m pip install -r brand/requirements.txt
python -B brand/test_marks.py
python -B brand/build.py brand/greluc.pdf
python -B brand/check.py brand/greluc.pdf
```

The artwork tests compare SVG outlines across colour variants, check the
component shapes and palette, and verify PNG dimensions. After replacing
any artwork, update the matching exports and rebuild both PDFs. The PDF
check compares the embedded pixels and transparency with the supplied files.

The build checks glyph coverage, line widths and page fit. The verifier compares
the text, source links, examples and navigation with the manuscript and local
assets. It checks embedded Unicode fonts, tags, language changes and the
connection between links and their annotations. It also checks the actual
page fills, signature colours, text and stroke contrast and identical text across
both editions. The [design D example](handbook.md#one-selection-across-views)
uses the edition’s primary action, navigation cue, local selection and inspector
edge. The cover retains the deep violet field. The drawing specimen uses light
linework on screen and black on paper.

Render every page, for example with Poppler and a task-specific temporary path.

```powershell
pdftoppm -r 120 -png brand/greluc.pdf (Join-Path $env:TEMP 'handbook')
pdftoppm -r 120 -png brand/greluc-light.pdf (Join-Path $env:TEMP 'handbook-light')
```

Review the diagrams, reading order, link targets and type at actual size.
Check keyboard navigation and a screen reader in the intended reader software.
Proof the printed copy on the target paper. The automated checks alone establish
neither PDF/UA conformance nor successful use with assistive technology.
