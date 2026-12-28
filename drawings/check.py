"""Compare portable and print masters with their common drawing source."""

import argparse
from pathlib import Path
import tempfile
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from pypdf import PdfReader
from reportlab.lib.units import mm

import draw_odf
import layouts
import paper
from scene import Label, ROOT
import svg


def check_pdf(path, page):
    document = PdfReader(path)
    assert len(document.pages) == 1, path
    printed = document.pages[0]
    assert abs(float(printed.mediabox.width)/mm - page.width) < 0.01, path
    assert abs(float(printed.mediabox.height)/mm - page.height) < 0.01, path
    text = " ".join(printed.extract_text().split())
    for item in page.items:
        if isinstance(item, Label):
            assert item.text in text, (path, item.text)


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
    size, name = page.name.split("-", 1)
    native = ".odg" if name.endswith("-example") else ".otg"
    for suffix, writer in ((".svg", svg), (".pdf", paper), (native, draw_odf)):
        file = ROOT / "drawings" / size / (name + suffix)
        draft = work / file.name
        writer.write(page, draft)
        if suffix == native:
            with ZipFile(draft) as new, ZipFile(file) as old:
                assert old.namelist() == new.namelist(), file
                assert all(old.read(k) == new.read(k) for k in old.namelist()), file
            check_odf(file, page, args.schemas)
        else:
            assert file.read_bytes() == draft.read_bytes(), file
            if suffix == ".svg":
                check_svg(file, page)
            else:
                check_pdf(file, page)
    if args.rendered:
        check_pdf(args.rendered / size / (name + ".pdf"), page)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--schemas", type=Path)
    parser.add_argument("--rendered", type=Path)
    options = parser.parse_args()
    paper.load_faces()
    with tempfile.TemporaryDirectory() as output:
        for sheet in layouts.sheets():
            verify(sheet, Path(output), options)
            print(sheet.name, "passed")
