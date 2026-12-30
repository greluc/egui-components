"""Compare portable and print masters with their common drawing source."""

import argparse
from math import isclose
from pathlib import Path
import tempfile
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from pypdf import PdfReader
from reportlab.lib.units import mm

import calibrated
import draw_odf
import layouts
import paper
from scene import INK, Label, LIME, ROOT, TOKENS, VIOLET, WHITE
import svg


def check_pdf(path, page, *, rendered=False):
    document = PdfReader(path)
    assert len(document.pages) == 1, path
    printed = document.pages[0]
    assert abs(float(printed.mediabox.width)/mm - page.width) < 0.01, path
    assert abs(float(printed.mediabox.height)/mm - page.height) < 0.01, path
    text = " ".join(printed.extract_text().split())
    labels = [item.text for item in page.items if isinstance(item, Label)]
    if rendered:
        for label in labels:
            assert label in text, (path, label)
    else:
        assert text == " ".join(labels), (path, "text order", text)
        assert document.metadata.subject == page.description, path
    return printed


def check_editions(page, base, work):
    paper.write_editions(page, work / base.name)
    dark = TOKENS["modes"]["dark"]
    canvas, text, accent = (dark[role]["$value"]["hex"] for role in ("canvas", "text", "accent"))
    drawings = []
    for suffix in (".pdf", "-light.pdf"):
        path = base.with_name(base.name + suffix)
        assert path.read_bytes() == (work / path.name).read_bytes(), path
        ops = check_pdf(path, page).get_contents().operations
        scale = [args for args, op in ops if op == b"cm"]
        assert scale[0] == [1, 0, 0, 1, 0, 0] and len(scale) == 2, path
        assert all(isclose(a, b, abs_tol=0.000001)
                   for a, b in zip(scale[1], (mm, 0, 0, mm, 0, 0), strict=True)), path
        assert all(op != b"Do" for _, op in ops), (path, "expected vector drawing")
        geometry = [(args, op) for args, op in ops if op in (b"m", b"l", b"c", b"w", b"re", b"Tm")]
        colours = ["#" + bytes(round(float(v) * 255) for v in args).hex().upper()
                   for args, op in ops if op == b"rg"]
        expected = {canvas, text, accent} if suffix == ".pdf" else {INK}
        assert set(colours) == expected | {LIME, VIOLET, WHITE}, path
        if suffix == ".pdf":
            assert colours[0] == canvas, path
            assert geometry.pop(0) == ([0, 0, page.width, page.height], b"re"), path
        drawings.append(geometry)
    assert drawings[0] == drawings[1], (base, "screen and paper geometry differ")


def check_odf(path, page, schema_dir):
    with ZipFile(path) as archive:
        assert archive.namelist()[0] == "mimetype", path
        assert archive.getinfo("mimetype").compress_type == 0, path
        mime = draw_odf.MIME + ("-template" if path.suffix == ".otg" else "")
        assert archive.read("mimetype").decode() == mime, path
        content = ET.fromstring(archive.read("content.xml"))
        labels = [span.text for span in content.iterfind(".//text:span", draw_odf.NS)]
        assert labels == [item.text for item in page.items if isinstance(item, Label)], path
        if schema_dir:
            from lxml import etree

            for part in ("META-INF/manifest.xml", "styles.xml", "content.xml"):
                kind = "manifest-" if part.endswith("manifest.xml") else ""
                rules = schema_dir / f"OpenDocument-v1.3-{kind}schema.rng"
                schema = etree.RelaxNG(etree.parse(str(rules)))
                schema.assertValid(etree.fromstring(archive.read(part)))


def check_svg(path, page):
    root = ET.parse(path).getroot()
    assert root.get("viewBox") == f"0 0 {page.width} {page.height}", path
    assert root.find(f"{{{svg.SVG}}}desc").text == page.description, path
    groups = [node.get("id") for node in root.findall(f"{{{svg.SVG}}}g")]
    assert groups.index("BRAND") < groups.index("FIELDS"), path
    attr = f"{{{svg.FREECAD}}}editable"
    actual = [(node.get(attr), "".join(node.itertext())) for node in root.iter() if attr in node.attrib]
    expected = [(item.field, item.text) for item in page.items if isinstance(item, Label) and item.field]
    assert len(dict(actual)) == len(actual), path
    assert sorted(actual) == sorted(expected), path


def verify(page, work, args):
    base = ROOT / "drawings" / page.path
    native = ".odg" if base.name.endswith("-example") else ".otg"
    check_editions(page, base, work)
    for suffix, writer in ((".svg", svg), (native, draw_odf)):
        file = base.with_suffix(suffix)
        draft = work / file.name
        writer.write(page, draft)
        if suffix == native:
            with ZipFile(draft) as new, ZipFile(file) as old:
                assert old.namelist() == new.namelist(), file
                assert all(old.read(k) == new.read(k) for k in old.namelist()), file
            check_odf(file, page, args.schemas)
        else:
            assert file.read_bytes() == draft.read_bytes(), file
            check_svg(file, page)
    if args.rendered:
        check_pdf(args.rendered / page.path.with_suffix(".pdf"), page, rendered=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--schemas", type=Path)
    parser.add_argument("--rendered", type=Path)
    options = parser.parse_args()
    paper.load_faces()
    with tempfile.TemporaryDirectory() as output:
        proofs = Path(output) / "calibrated"
        calibrated.build(proofs)
        for proof in proofs.glob("*.pdf"):
            assert proof.read_bytes() == (ROOT / "drawings/calibrated" / proof.name).read_bytes(), proof
        for sheet in layouts.sheets():
            verify(sheet, Path(output), options)
            print(sheet.name, "passed")
