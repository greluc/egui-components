"""Check editable packages, print assets and their correspondence to Markdown."""

import argparse
from io import BytesIO
from pathlib import Path
from zipfile import ZIP_STORED, ZipFile

from lxml import etree as xml
from pypdf import PdfReader

from model import COLUMN_MM, FAMILIES, MODES, PAGE_MM, ROOT, Paragraph, Table, colours, read
from pack import write
import word
import writer


def check_word(package, template, title):
    """Check template type, native document structure and the running field."""
    kind = b"template" if template else b"document"
    types = package.read("[Content_Types].xml")
    assert b"wordprocessingml." + kind + b".main+xml" in types
    part = xml.fromstring(package.read("word/document.xml"))
    ns = word.SPACES
    body = part.find("w:body", ns)
    assert body.find("w:p[2]/w:r/w:t", ns).text == title
    assert body.find("w:tbl/w:tr/w:trPr/w:tblHeader", ns) is not None
    styles = xml.fromstring(package.read("word/styles.xml"))
    assert len(styles.findall(".//w:outlineLvl", ns)) == 2
    footer = xml.fromstring(package.read("word/footer1.xml"))
    assert footer.find(".//w:fldSimple", ns).get(f"{{{word.WORD}}}instr") == "PAGE"


def check_writer(package, template, title):
    """Check ODF MIME ordering, headings, table header group and page number."""
    first = package.infolist()[0]
    assert first.filename == "mimetype" and first.compress_type == ZIP_STORED
    mime = b"application/vnd.oasis.opendocument.text"
    assert package.read(first) == (mime + b"-template" if template else mime)
    part = xml.fromstring(package.read("content.xml"))
    ns = writer.SPACES
    assert part.find(".//office:text/text:p[2]", ns).text == title
    assert part.find(".//text:h", ns) is not None
    assert part.find(".//table:table-header-rows", ns) is not None
    styles = xml.fromstring(package.read("styles.xml"))
    assert styles.find(".//style:footer/text:p/text:page-number", ns) is not None


def check_office(path, source, palette, template):
    """Compare every XML part with a fresh in-memory build."""
    is_word = path.suffix in (".dotx", ".docx")
    format_module = word if is_word else writer
    memory = BytesIO()
    write(memory, format_module.parts(source, palette, template))
    with ZipFile(path) as package, ZipFile(memory) as fresh:
        assert package.testzip() is None
        assert package.namelist() == fresh.namelist(), path
        for part in package.namelist():
            assert package.read(part) == fresh.read(part), (path, part)
            if part.endswith((".xml", ".rels")):
                xml.fromstring(package.read(part))
        verify = check_word if is_word else check_writer
        verify(package, template, source.title)


def semantic_roles(item):
    """Walk structure elements in reading order, skipping marked content indices."""
    node = item.get_object()
    if not isinstance(node, dict):
        return
    if "/S" in node:
        yield node["/S"]
    children = node.get("/K", [])
    for child in children if isinstance(children, list) else [children]:
        yield from semantic_roles(child)


def check_pdf(path, source, palette):
    """Check the final PDF text, semantic structure, embedded fonts and actual fills."""
    pdf = PdfReader(path, strict=True)
    root = pdf.root_object
    assert root["/Lang"] == "en-GB" and root["/MarkInfo"]["/Marked"], path
    assert pdf.metadata.title == source.title and len(pdf.pages) == 1, path
    roles = list(semantic_roles(root["/StructTreeRoot"]))
    assert roles.count("/TH") == len(COLUMN_MM) and "/H2" in roles, path
    steps = sum(isinstance(b, Paragraph) and b.role == "Step" for b in source.blocks)
    assert roles.count("/LI") == steps, path
    headings = [p.text for p in source.blocks if isinstance(p, Paragraph) and p.role == "Heading1"]
    assert headings == [e.title for e in pdf.outline if not isinstance(e, list)], path
    page = pdf.pages[0]
    for size, mm in zip((page.mediabox.width, page.mediabox.height), PAGE_MM, strict=True):
        assert abs(float(size) - mm * 72 / 25.4) < 0.1, path
    text = " ".join(page.extract_text().split())
    assert text.startswith(f"greluc {source.date}") and text.endswith("Page 1"), path
    assert " ".join(source.footer.split()) in text, path
    for block in source.blocks:
        if isinstance(block, Table):
            for row in block.rows:
                assert " ".join(row) in text, (path, row)
        else:
            assert block.text in text, (path, block.text)
    faces = [f.get_object() for f in page["/Resources"]["/Font"].values()]
    assert {str(f["/BaseFont"]).split("+")[-1] for f in faces} == {
        "NotoSans-Regular", "NotoSans-SemiBold"
    }, path
    for face in faces:
        assert face["/ToUnicode"].get_data() and face["/FontDescriptor"]["/FontFile2"].get_data()
    fills = ["#" + bytes(round(float(v) * 255) for v in args).hex().upper()
             for args, op in page.get_contents().operations if op == b"rg"]
    assert fills[0] == palette["paper"], path
    for role in ("text", "heading", "field", "on-field", "secondary"):
        assert palette[role] in fills, (path, role)


def check(folder):
    """Check all families, modes, templates and worked examples."""
    if not __debug__:
        raise RuntimeError("Run verification with Python assertions enabled")
    count = 0
    for family in FAMILIES:
        for mode in MODES:
            palette = colours(mode)
            for template in (True, False):
                source = read(family, template)
                kind = "flieder" if template else "example"
                base = folder / family / f"{kind}-{mode}"
                for ext in (".dotx", ".ott") if template else (".docx", ".odt"):
                    check_office(base.with_suffix(ext), source, palette, template)
                check_pdf(base.with_suffix(".pdf"), source, palette)
                count += 1
    print(f"{2 * count} Office files and {count} tagged PDF files checked")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, nargs="?", default=ROOT)
    check(parser.parse_args().folder)
