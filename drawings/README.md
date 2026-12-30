# Technical drawings

Open the dark PDF for screen review. Choose the light PDF marked **paper**
for a physical proof. Both editions use identical coordinates and dimensions.

Use a blank sheet for new work. Open a completed example to inspect layer
names, symbols, alignment, caption sizes and the issue record. These
training examples are deliberately unapproved and unissued. They do not
specify a buildable product or an electrical installation.

| Format | Mechanical | Circuit | Connections |
| --- | --- | --- | --- |
| A4 portrait SVG / TechDraw | [Template](a4/mechanical.svg) · [Example](a4/mechanical-example.svg) | [Template](a4/circuit.svg) · [Example](a4/circuit-example.svg) | [Template](a4/connectors.svg) · [Example](a4/connectors-example.svg) |
| A4 portrait DXF | [Template](a4/mechanical.dxf) · [Example](a4/mechanical-example.dxf) | [Template](a4/circuit.dxf) · [Example](a4/circuit-example.dxf) | [Template](a4/connectors.dxf) · [Example](a4/connectors-example.dxf) |
| A4 portrait Draw | [Template](a4/mechanical.otg) · [Example](a4/mechanical-example.odg) | [Template](a4/circuit.otg) · [Example](a4/circuit-example.odg) | [Template](a4/connectors.otg) · [Example](a4/connectors-example.odg) |
| A4 portrait PDF | [Template](a4/mechanical.pdf) · [Example](a4/mechanical-example.pdf) | [Template](a4/circuit.pdf) · [Example](a4/circuit-example.pdf) | [Template](a4/connectors.pdf) · [Example](a4/connectors-example.pdf) |
| A4 portrait PDF · paper | [Template](a4/mechanical-light.pdf) · [Example](a4/mechanical-example-light.pdf) | [Template](a4/circuit-light.pdf) · [Example](a4/circuit-example-light.pdf) | [Template](a4/connectors-light.pdf) · [Example](a4/connectors-example-light.pdf) |
| A4 landscape SVG / TechDraw | [Template](a4-landscape/mechanical.svg) · [Example](a4-landscape/mechanical-example.svg) | [Template](a4-landscape/circuit.svg) · [Example](a4-landscape/circuit-example.svg) | [Template](a4-landscape/connectors.svg) · [Example](a4-landscape/connectors-example.svg) |
| A4 landscape DXF | [Template](a4-landscape/mechanical.dxf) · [Example](a4-landscape/mechanical-example.dxf) | [Template](a4-landscape/circuit.dxf) · [Example](a4-landscape/circuit-example.dxf) | [Template](a4-landscape/connectors.dxf) · [Example](a4-landscape/connectors-example.dxf) |
| A4 landscape Draw | [Template](a4-landscape/mechanical.otg) · [Example](a4-landscape/mechanical-example.odg) | [Template](a4-landscape/circuit.otg) · [Example](a4-landscape/circuit-example.odg) | [Template](a4-landscape/connectors.otg) · [Example](a4-landscape/connectors-example.odg) |
| A4 landscape PDF | [Template](a4-landscape/mechanical.pdf) · [Example](a4-landscape/mechanical-example.pdf) | [Template](a4-landscape/circuit.pdf) · [Example](a4-landscape/circuit-example.pdf) | [Template](a4-landscape/connectors.pdf) · [Example](a4-landscape/connectors-example.pdf) |
| A4 landscape PDF · paper | [Template](a4-landscape/mechanical-light.pdf) · [Example](a4-landscape/mechanical-example-light.pdf) | [Template](a4-landscape/circuit-light.pdf) · [Example](a4-landscape/circuit-example-light.pdf) | [Template](a4-landscape/connectors-light.pdf) · [Example](a4-landscape/connectors-example-light.pdf) |
| A3 SVG / TechDraw | [Template](a3/mechanical.svg) · [Example](a3/mechanical-example.svg) | [Template](a3/circuit.svg) · [Example](a3/circuit-example.svg) | [Template](a3/connectors.svg) · [Example](a3/connectors-example.svg) |
| A3 DXF | [Template](a3/mechanical.dxf) · [Example](a3/mechanical-example.dxf) | [Template](a3/circuit.dxf) · [Example](a3/circuit-example.dxf) | [Template](a3/connectors.dxf) · [Example](a3/connectors-example.dxf) |
| A3 Draw | [Template](a3/mechanical.otg) · [Example](a3/mechanical-example.odg) | [Template](a3/circuit.otg) · [Example](a3/circuit-example.odg) | [Template](a3/connectors.otg) · [Example](a3/connectors-example.odg) |
| A3 PDF | [Template](a3/mechanical.pdf) · [Example](a3/mechanical-example.pdf) | [Template](a3/circuit.pdf) · [Example](a3/circuit-example.pdf) | [Template](a3/connectors.pdf) · [Example](a3/connectors-example.pdf) |
| A3 PDF · paper | [Template](a3/mechanical-light.pdf) · [Example](a3/mechanical-example-light.pdf) | [Template](a3/circuit-light.pdf) · [Example](a3/circuit-example-light.pdf) | [Template](a3/connectors-light.pdf) · [Example](a3/connectors-example-light.pdf) |

## Calibrated sheets

For a single title above a calibrated drawing or full-size template,
use [`SHEET_TITLE`](../crates/flieder-design/src/document/sheet_title.rs)
or `sheetTitle` in the [print tokens](../tokens/document-layout.json).
The 14 mm strip includes a 30 pt line of 20 pt Noto Sans SemiBold and
a 3 mm gap. These occupy 13.5833 mm. Leave the remaining 0.4167 mm
as tolerance. Measure the translated title alongside the scale before
placing either. If it wraps, ask for a short sheet title and keep the
full name in the document metadata. Use the ordinary document title for
reports and lists.

Keep the drawing origin, reference marks and scale fixed. Reserve the
legend and page number once. A legend already included in the figure
budget follows the drawing directly. Keep the existing CAD title block
in the lower right of the engineering masters.

The calibration proofs use 15 mm margins, a 12 mm footer and a 5 mm
legend row. The field is 180 × 236 mm in portrait and 267 × 149 mm in
landscape. Print at actual size. Measure the square from line centre to
line centre on both axes. Both lengths must be 100 mm. The small ticks
are 10 mm apart, with the axes crossing at the centre of the square.
The reference outline is 0.5 mm wide and the fine lines are 0.25 mm.

| A4 proof | Portrait | Landscape |
| --- | --- | --- |
| Light | [Light portrait](calibrated/portrait-light.pdf) | [Light landscape](calibrated/landscape-light.pdf) |
| Dark | [Dark portrait](calibrated/portrait-dark.pdf) | [Dark landscape](calibrated/landscape-dark.pdf) |
| Light high contrast | [Light contrast portrait](calibrated/portrait-light-contrast.pdf) | [Light contrast landscape](calibrated/landscape-light-contrast.pdf) |
| Dark high contrast | [Dark contrast portrait](calibrated/portrait-dark-contrast.pdf) | [Dark contrast landscape](calibrated/landscape-dark-contrast.pdf) |

## Sheet and issue control

A4 is available in portrait at 210 × 297 mm and landscape at
297 × 210 mm. A3 is landscape at 420 × 297 mm. Keep
20 mm on the binding side and 10 mm on the other edges. The lower right
title block is 180 × 45 mm. Drawing coordinates use a top-left origin in
millimetres. Keep one scale designation per view. A scale of 1∶1 applies
to the training plate only. Mark diagrams NTS for “not to scale”.

On A4 landscape the binding edge stays on the left. The title block
starts at (107, 155) mm. The right column takes the geometry notes,
symbol key or terminal schedule. The plate and circuit move upwards as
units. The mating faces keep their coordinates, key positions and pin
order. Use the landscape SVG or Draw template as a starting point for
another wide view and update the [text equivalent](#what-the-examples-communicate)
when editing its geometry.

Use the same reference on the sheet, in a parts list and in the related
[technical reference](../documents/technical/template.md). Record the
project, descriptive title, identifier, revision, owner, author, reviewer,
approver, issue date, status, units, scale, language and sheet number.
Keep a dated revision log with the issued set. State what changed and
who checked the affected views. Increment the revision on every issued
change and retain the prior issued copy.

Keep fine lines at 0.25 mm and principal outlines at 0.5 mm in these
masters. Screen PDFs use the [design D tokens](../tokens/flieder.tokens.json)
for text, accent and canvas. Use #F7F9FC lines and #BD75FF labels on #10181E.
The light proofs and editable paper masters use black lines and #3C1F66
labels on white. Keep the sender white and the drawing title lime
(#B2EC5E) on the #3C1F66 field. Preserve technical line colours.
Let interactive viewers honour the host's accessible canvas colours and
provide a linked text alternative. Preserve the engineering coordinates in RTL.

## What the examples communicate

- **DEMO-M01** shows a 100 × 60 mm rectangle in front view. A circle
  of diameter 20 mm is centred at 50 mm from the left and 30 mm from the
  top. There is no material, thickness or tolerance specification.
- **DEMO-E01** shows a fictional, unpowered contact diagram. Path A runs
  from J1.1 through open contact S1 to J2.1. B links J1.2 to J2.2 and C
  links J1.3 to J2.3. Hollow circles mark terminals. A break and angled
  line denote the open contact. A solid path denotes a connection.
- **DEMO-E02** shows J1 and J2 from their mating side. The key is at the
  top. Pins 1, 2 and 3 run from left to right on both faces. The schedule
  names each endpoint and its path. No electrical ratings or wiring
  instructions follow from these diagrams.

Use the device manufacturer's authoritative drawing to determine the view,
numbering and orientation of a real connector. Keep symbols, reference
designations, paths, units and terminal identifiers consistent across the
diagram, schedule and descriptive text. Use the project's approved
engineering symbol library. The illustrative line key belongs to these
diagrams. [Tabler](../icons/README.md) applies to UI commands.

## Edit, generate and verify

- [FreeCAD TechDraw](TechDraw.md) uses the SVG as an editable page
  template. Generate native FCStd documents on demand.
- [DXF](DXF.md) stores geometry on separate layers with editable block
  attributes. Dimension values are annotations. Recalculate them after edits.
- In LibreOffice Draw, open the OTG to create an editable drawing. Use the
  layer tabs for frame, fields, geometry and notes. Edit text directly in
  the named frames and check font substitutions. Save a working ODG.
- Print the `-light.pdf` at actual size, with automatic fitting disabled. Check
  the frame offsets and plate with a ruler on the intended printer.
  Supply the equivalent text with the issued file. The reference PDFs
  are dimensioned print proofs without a PDF/UA claim.

Use Python 3.12 and the [pinned dependencies](requirements.txt) in a
separate build environment. Set the temporary directory first.
Edit [the sheet composition](layouts.py) or [the figures](figures.py)
and rebuild from the repository root. The generator replaces all masters.

```powershell
python -m pip install -r drawings/requirements.txt
python -B drawings/build.py drawings
python -B drawings/calibrated.py drawings/calibrated
python -B drawings/test_layouts.py
python -B drawings/check.py
python -B drawings/test_dxf.py
python -B -m drawings.test_proofs
```

For ODF validation add `--schemas DIRECTORY` to `check.py` with the
[OASIS ODF 1.3](https://docs.oasis-open.org/office/OpenDocument/v1.3/os/)
schema and manifest RNG files. To check a Draw render, export each sheet
to PDF preserving `a4/`, `a4-landscape/` and `a3/` under a new folder.
Pass `--rendered FOLDER` to compare text and page dimensions. The last
test command needs Poppler's `pdftoppm` on the executable search path.
It reads the PDF colour operators and measures the calibration and A4 landscape
renders at 254 dpi, ten pixels per millimetre.

## Verification and limits

- On Windows x86-64 all 18 Draw packages passed ODF 1.3 validation
  and rendered in LibreOffice Draw 26.2.4.2 with Noto Sans. The
  [TechDraw](TechDraw.md#evidence-and-limits) and [DXF](DXF.md)
  checks use the same three paper geometries. Rebuilding the screen
  editions preserves all 72 print proofs and editable masters byte for byte.
- All 18 screen and paper pairs have matching vector paths and text
  anchors. Checks cover the media, crop and trim boxes, extracted text
  order, field values and viewing directions. The lowest text contrast
  was 9.53∶1. The lowest line contrast against the canvas was 17.00∶1.
  These are rounded results. Tests compare unrounded values.
- Each A4 landscape sheet carries its description in the SVG, Draw page
  and PDF subject. Both PDFs embed the Noto Sans fonts and request
  printing at actual size. The rendered plate measured 1,000 × 600 pixels
  at 254 dpi. The frame edges were within one raster pixel of the nominal
  offsets. A viewer can override the print setting.
- Physical printers, assistive reading order in native readers and the
  receiving editor's font substitutions remain to be checked. Keep a
  dimensioned paper proof with the issue record.

## Engineering references

The ISO scope statements cover [sheet layout](https://www.iso.org/standard/29017.html),
[title fields](https://www.iso.org/standard/35446.html), [scales](https://www.iso.org/standard/11500.html),
[lines](https://www.iso.org/standard/83355.html) and
[dimensions](https://www.iso.org/standard/64007.html). For electrotechnical
work check [IEC 61082-1](https://webstore.iec.ch/en/publication/4469),
[IEC 61666](https://webstore.iec.ch/en/publication/5705) and
[IEC 60617](https://std.iec.ch/iec60617) with the applicable amendments.
The layout and symbols are Flieder examples. Confirm the full standards,
project conventions, professional review and local approval process before
issue. No normative symbol database is reproduced.
