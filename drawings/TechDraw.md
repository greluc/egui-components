# FreeCAD TechDraw

Use the SVG templates in [A4 portrait](a4/),
[A4 landscape](a4-landscape/) or [A3 landscape](a3/).
A file ending in `-example.svg` also contains illustrative drawing
geometry. These are [page backgrounds](https://github.com/FreeCAD/FreeCAD-documentation/blob/main/wiki/TechDraw_Templates.md),
so choose a template without that suffix when adding your own views.

## Use a template

1. Make [Noto Sans Regular and SemiBold](../crates/flieder-egui/assets/noto-sans/)
   available to FreeCAD. Open your document and switch to TechDraw.
2. Choose **Insert Page Using Template** and select the SVG.
   Place the model views in the open area of the page.
3. Edit the marked fields, including the project reference, title, identifier,
   revision, author, status and approvals. For a connection schedule,
   also complete the direction, pin table and related drawing reference.
4. Save the document as `.FCStd`. Reopen it and check the scale, the title
   block, the font and any longer replacements before issuing a print.
   A page labelled NTS has no stated geometrical scale.

FreeCAD [stores edits on the template](https://github.com/FreeCAD/FreeCAD-documentation/blob/main/wiki/TechDraw_PageTemplate.md).
An example for the Python console with one page named `Page` follows.

```python
page = App.ActiveDocument.getObject("Page")
values = page.Template.EditableTexts
values["Title"] = "Prüfmaß Ø 20"
values["Revision"] = "B"
page.Template.EditableTexts = values
App.ActiveDocument.recompute()
```

When changing [the SVG writer](svg.py), keep one unique
`freecad:editable` attribute per field and the text in its `tspan`.
FreeCAD [substitutes the current values at render time](https://github.com/FreeCAD/FreeCAD/blob/26.3/src/Mod/TechDraw/App/DrawSVGTemplate.cpp).
The embedded source and the visible edited values can therefore differ.

## Generate and verify native copies

The optional [checker](techdraw.py) uses the FreeCAD Python modules.
Run it from the repository root with FreeCAD's bundled Python and an
isolated profile. Set `$FreeCAD` to the portable application directory
and `$work` to a writable scratch directory in a fresh PowerShell session.

```powershell
$bin = Join-Path $FreeCAD 'bin'
$env:PATH = "$bin;$env:PATH"
$env:PYTHONPATH = "$bin;$(Join-Path $FreeCAD 'lib')"
$env:FREECAD_USER_HOME = $work
$env:FREECAD_USER_DATA = Join-Path $work 'data'
$env:FREECAD_USER_TEMP = Join-Path $work 'temp'
$env:TEMP = $env:FREECAD_USER_TEMP
$env:TMP = $env:TEMP
New-Item $env:FREECAD_USER_DATA,$env:FREECAD_USER_TEMP -ItemType Directory -Force | Out-Null
& "$bin\python.exe" -B drawings/techdraw.py --out (Join-Path $work 'pages')
```

The output directory must be new. It receives the original native pages.
Omit `--out` to run only the checks. The command creates a temporary
document for each SVG, verifies its size and editable text, saves and
reopens it, changes every field in a copy, then saves and reopens that
copy. It verifies the original source remains unchanged.
[FreeCAD's startup settings](https://github.com/FreeCAD/FreeCAD-documentation/blob/main/wiki/Start_up_and_Configuration.md)
describe the user and temporary directories.

To check the [rendered SVG](https://github.com/FreeCAD/FreeCAD-documentation/blob/main/wiki/TechDraw_ExportPageSVG.md)
after editing, run the checker from inside a fresh FreeCAD GUI
session. Substitute the absolute path to the checkout.

```python
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, r"C:\path\to\flieder\drawings")
import techdraw
techdraw.run()
```

## Evidence and limits

Windows x86-64, [FreeCAD 26.3 portable](https://github.com/FreeCAD/FreeCAD/releases/tag/26.3).
The application read, saved, edited and reopened all 18 sheets.
A4 pages measured 210 × 297 mm in portrait and 297 × 210 mm in landscape.
A3 pages measured 420 × 297 mm.
Mechanical and circuit sheets each exposed 16 editable values and
connector sheets exposed 30. All 372 edited values were read back
through the property map and the individual field API. The GUI
check also verified those values in the exported SVG for each page.

The GUI ran in the FreeCAD application with Qt's offscreen platform.
The embedded Python interpreter is used for the non-GUI path only.
Offscreen OpenGL was unavailable. The checks cover 2D content and
persistence. Inspect the interactive editor, type rendering, print
and any inserted 3D views in the destination environment.
