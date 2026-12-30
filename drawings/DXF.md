# Editable drawing exchange

Choose A4 portrait, A4 landscape or A3 landscape. Each file opens in model
space. One drawing unit is one millimetre. The accompanying paper layout
shows the same geometry through a 1∶1 viewport. Circuit diagrams and
connection schedules are schematic. The viewport scale does not give
the devices physical dimensions.

| Sheet | Blank | Example |
| --- | --- | --- |
| A4 portrait mechanical | [Frame](a4/mechanical.dxf) | [Plate](a4/mechanical-example.dxf) |
| A4 portrait circuit | [Frame and symbol key](a4/circuit.dxf) | [Contact paths](a4/circuit-example.dxf) |
| A4 portrait connectors | [Schedule](a4/connectors.dxf) | [Mating faces](a4/connectors-example.dxf) |
| A4 landscape mechanical | [Frame](a4-landscape/mechanical.dxf) | [Plate](a4-landscape/mechanical-example.dxf) |
| A4 landscape circuit | [Frame and symbol key](a4-landscape/circuit.dxf) | [Contact paths](a4-landscape/circuit-example.dxf) |
| A4 landscape connectors | [Schedule](a4-landscape/connectors.dxf) | [Mating faces](a4-landscape/connectors-example.dxf) |
| A3 mechanical | [Frame](a3/mechanical.dxf) | [Plate](a3/mechanical-example.dxf) |
| A3 circuit | [Frame and symbol key](a3/circuit.dxf) | [Contact paths](a3/circuit-example.dxf) |
| A3 connectors | [Schedule](a3/connectors.dxf) | [Mating faces](a3/connectors-example.dxf) |

## Edit and print

1. Open a copy in a CAD editor that supports DXF block attributes.
   Make the two [Noto Sans faces](../crates/flieder-egui/assets/noto-sans/)
   available to the editor. DXF references the font files by name.
2. Select the `FLIEDER_FIELDS` block on `FIELDS`. Edit the attribute
   values on the insertion. Keep the block intact. Change `Project`,
   `Title`, `Identifier`, `Revision` and the issue record. For connector
   sheets complete `Direction`, `Path1` through `Via3`, and `Related`.
   Check the values against the source design and the available widths.
3. Edit geometry on the relevant layer. `FRAME`, `BRAND` and `FIELDS`
   separate the page furniture. Mechanical work uses `OUTLINE`, `CENTRE`
   and `DIM`. Circuits and connections use `SYMBOL`, `PATH`, `SCHEDULE`
   and `NOTES` as needed. Dimensions, terminals and symbols are plain
   drawing entities. Recheck dimension labels after geometry changes.
4. Save, reopen and inspect a plot preview with lineweights enabled.
   Use actual size and the matching sheet orientation. The frame starts
   20 mm from the left and 10 mm from the other edges. For the mechanical
   example, measure the 100 × 60 mm rectangle and Ø 20 mm circle. Use
   the sibling `-light.pdf` as a visual reference for the plot.

## Format contract

The [writer](dxf.py) emits UTF-8 text DXF for AutoCAD 2010. The
[header](https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-DXF/files/GUID-A85E8E67-27CD-4C59-BE61-4DC9FADBE74A.htm)
sets `$ACADVER` to `AC1024` and `$INSUNITS` to 4. Model coordinates run
upwards from the lower left. A mark at `(x, y)` in the paper scene
lands at `(x, page height − y)`. Text positions refer to the baseline.
The Noto Sans capitals measure 714 units per 1,000 em in both faces.

[Entity codes](https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-DXF/files/GUID-3610039E-27D1-4E23-B6D3-7E60B22BB5BD.htm)
carry the source layer, lineweight in hundredths of a millimetre and
true colour for violet, lime and white. Black uses adaptive colour index 7
for CAD's dark or light model background. Keep the paper preview white
and verify any local colour or plot-style overrides. `VIEWPORTS` is
non-printing and contains no drawing marks.

[ATTDEF](https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-DXF/files/GUID-F0EA099B-6F88-4BCC-BEC7-247BA64838A4.htm)
defines each named field. A single
[INSERT with ATTRIB records](https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-DXF/files/GUID-28FA4CFB-9D5E-4880-9F11-36C97578252F.htm)
keeps the text editable without duplicate visible labels. The
[viewport](https://ezdxf.readthedocs.io/en/stable/tutorials/psp_viewports.html)
shows the model without copying geometry to paper space.

## Regeneration and checks

Install the [pinned DXF build requirements](requirements-dxf.txt) in the
drawing build environment. The full sheet generator also needs ReportLab
for PDFs. The distributed DXF files need no Python installation.

```text
python -m pip install -r drawings/requirements-dxf.txt
python -B drawings/build.py drawings
python -B drawings/test_dxf.py
```

Run the last two commands as separate processes. The writer emits fixed
template metadata and orders the DXF classes consistently. Keep issue
dates and revision information in the editable fields. The
[tests](test_dxf.py) regenerate each sheet and compare it with the checked-in
file. They run the ezdxf audit, check layer visibility and print settings,
compare coordinates, colours, styles, weights and editable values with
the source, then change a Unicode title and read it back. They use actual
font outlines to check unkerned label bounds against the paper, each
other and horizontal and vertical rules.

An independent check uses FreeCAD's native C++ DXF importer. In the
[FreeCAD Python environment](TechDraw.md#generate-and-verify-native-copies)
run the following command.

```powershell
& "$bin\python.exe" -B drawings/check_dxf_freecad.py
```

All 18 files passed the ezdxf 1.4.5 checks and the FreeCAD 26.3
Windows import check. Each frame started at (20, 10) mm. The opposite
corner was (200, 287) mm for A4 portrait, (287, 200) mm for A4
landscape and (410, 287) mm for A3 landscape.
It does not establish support for editing every attribute in a
particular CAD editor. Check font substitution, plot settings and
attribute handling in the receiving product. For native FreeCAD
page editing, use the [TechDraw SVG templates](TechDraw.md).
