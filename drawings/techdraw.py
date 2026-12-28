"""Validate SVG templates in FreeCAD and optionally keep unedited FCStd copies."""

import FreeCAD as App
import TechDraw

import argparse
from contextlib import chdir
from pathlib import Path
import shutil
import tempfile
from xml.etree import ElementTree as ET

EDITABLE = "{http://www.freecad.org/wiki/index.php?title=Svg_Namespace}editable"
EXPORTED = EDITABLE.replace("http://", "https://")
SIZES = {"a4": (210, 297), "a3": (420, 297)}


def fields(svg: Path) -> dict[str, str]:
    result = {}
    for element in ET.parse(svg).iter():
        name = element.get(EDITABLE) or element.get(EXPORTED)
        if name:
            if name in result:
                raise ValueError(f"{svg.name}: duplicate editable field {name}")
            result[name] = "".join(element.itertext()).strip()
    if not {"Title", "Identifier", "Revision"} <= result.keys():
        raise ValueError(f"{svg.name}: missing title block")
    return result


def verify(doc, expected, size):
    doc.recompute()
    page = doc.getObject("Page")
    template = page.Template
    if not page.isValid() or not template.isValid():
        raise ValueError(f"{doc.Label}: {page.State}, {template.State}")
    actual = (template.Width.Value, template.Height.Value)
    if actual != size or template.EditableTexts != expected:
        raise ValueError(f"{doc.Label}: {actual}, {template.EditableTexts}")
    # PageResult stores the source SVG. FreeCAD substitutes EditableTexts during rendering.
    if fields(Path(template.PageResult)).keys() != expected.keys():
        raise ValueError(f"{doc.Label}: missing embedded field definitions")
    for key, value in expected.items():
        if template.getEditFieldContent(key) != value:
            raise ValueError(f"{doc.Label}: incorrect content for field {key}")


def verify_rendered(doc, expected, output):
    import FreeCADGui as Gui
    import TechDrawGui

    Gui.activeDocument().getObject(doc.Page.Name).doubleClicked()
    Gui.updateGui()
    TechDrawGui.exportPageAsSvg(doc.Page, str(output))
    if fields(output) != expected:
        raise ValueError(f"{doc.Label}: incorrect values in exported SVG")


def check(source, work):
    size = SIZES[source.parent.name]
    original = source.read_bytes()
    expected = fields(source)
    target = work / f"{source.parent.name}-{source.stem}.FCStd"
    edited = work / f"{target.stem}-edited.FCStd"
    doc = App.newDocument("Flieder")
    try:
        doc.Label = target.stem
        page = doc.addObject("TechDraw::DrawPage", "Page")
        template = doc.addObject("TechDraw::DrawSVGTemplate", "Template")
        with chdir(source.parent):
            template.Template = source.name
        page.Template = template
        verify(doc, expected, size)
        doc.saveAs(str(target))
    finally:
        App.closeDocument(doc.Name)

    replacements = {key: f"F{index}" for index, key in enumerate(expected, 1)}
    replacements["Title"] = "Prüfmaß Ø 20"
    doc = App.openDocument(str(target))
    try:
        verify(doc, expected, size)
        doc.Page.Template.EditableTexts = replacements
        verify(doc, replacements, size)
        doc.saveAs(str(edited))
    finally:
        App.closeDocument(doc.Name)

    doc = App.openDocument(str(edited))
    try:
        verify(doc, replacements, size)
        if App.GuiUp:
            verify_rendered(doc, replacements, work / f"{target.stem}.svg")
    finally:
        App.closeDocument(doc.Name)
    if source.read_bytes() != original:
        raise ValueError(f"{source.name}: source modified")
    print(f"{target.name}  {len(expected)} fields  {size[0]} x {size[1]} mm")
    return target


def run(out=None):
    root = Path(__file__).resolve().parent
    print("FreeCAD", ".".join(App.Version()[:3]))
    with tempfile.TemporaryDirectory() as folder:
        copies = []
        for size in SIZES:
            sources = sorted((root / size).glob("*.svg"))
            if not sources:
                raise FileNotFoundError(f"No SVG sheets in {root / size}")
            copies.extend(check(source, Path(folder)) for source in sources)
        if out:
            out.mkdir()
            for source in copies:
                shutil.copyfile(source, out / source.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, help="new directory for the original FCStd pages")
    run(parser.parse_args().out)
