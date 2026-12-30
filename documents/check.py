"""Check editable packages, print assets and their correspondence to Markdown."""

import argparse
from io import BytesIO
from pathlib import Path
from zipfile import ZIP_STORED, ZipFile

from lxml import etree as xml
from pypdf import PdfReader

from model import FAMILIES, LANDSCAPE, MODES, PORTRAIT, ROOT, Paragraph, colours, read
from pack import write
from proof import page_size, painted_type, reading_order, table_rules
import table_checks
import word
import writer


def check_word(package, template, source, page, palette):
    """Check template type, native document structure and the running field."""
    kind = b"template" if template else b"document"
    types = package.read("[Content_Types].xml")
    assert b"wordprocessingml." + kind + b".main+xml" in types
    part = xml.fromstring(package.read("word/document.xml"))
    ns = word.SPACES
    body = part.find("w:body", ns)
    assert body.find("w:p[2]/w:r/w:t", ns).text == source.title
    assert body.find("w:tbl/w:tr/w:trPr/w:tblHeader", ns) is not None
    styles = xml.fromstring(package.read("word/styles.xml"))
    table_checks.check_word(part, styles, source, palette)
    assert styles.xpath("//w:outlineLvl/@w:val", namespaces=ns) == [str(i) for i in range(6)]
    for name in ("Title", "TOCHeading", *(f"Heading{i}" for i in range(1, 7))):
        entry = styles.find(f"w:style[@w:styleId='{name}']", ns)
        assert entry.xpath("w:rPr/w:color/@w:val", namespaces=ns) == [palette["document-heading"][1:]], name
        spec = page.styles[name]
        assert entry.find("w:pPr/w:keepNext", ns) is not None, name
        spacing = entry.find("w:pPr/w:spacing", ns)
        for edge, points in (("before", spec.before), ("after", spec.after)):
            assert int(spacing.get(f"{{{word.WORD}}}{edge}")) == 20 * points, name
    for name in ("Hyperlink", "FollowedHyperlink"):
        entry = styles.find(f"w:style[@w:styleId='{name}']", ns)
        assert entry.xpath("w:rPr/w:color/@w:val", namespaces=ns) == [palette["document-link"][1:]], name
        assert entry.xpath("w:rPr/w:u/@w:val", namespaces=ns) == ["single"], name
    measure = word.twips(page.text_mm)
    width = f"{{{word.WORD}}}w"
    section = body.find("w:sectPr", ns)
    size = section.find("w:pgSz", ns)
    assert int(size.get(width)) == word.twips(page.width_mm)
    assert int(size.get(f"{{{word.WORD}}}h")) == word.twips(page.height_mm)
    assert size.get(f"{{{word.WORD}}}orient", "portrait") == page.orientation
    margins = section.find("w:pgMar", ns)
    for edge, mm in (("left", 20), ("right", 20), ("top", page.top_mm), ("footer", 10)):
        assert int(margins.get(f"{{{word.WORD}}}{edge}")) == word.twips(mm)
    grid = body.findall("w:tbl/w:tblGrid/w:gridCol", ns)
    assert abs(sum(int(col.get(width)) for col in grid) - measure) <= 1
    assert styles.xpath("//w:tabs/w:tab/@w:pos", namespaces=ns) == [str(measure)] * 2
    normal = styles.find("w:style[@w:styleId='Normal']", ns)
    assert normal.xpath("w:rPr/w:sz/@w:val", namespaces=ns) == ["24"]
    assert normal.xpath("w:pPr/w:spacing/@w:line", namespaces=ns) == ["360"]
    footer = xml.fromstring(package.read("word/footer1.xml"))
    assert footer.find(".//w:fldSimple", ns).get(f"{{{word.WORD}}}instr") == "PAGE"


def check_writer(package, template, source, page, palette):
    """Check ODF MIME ordering, headings, table header group and page number."""
    first = package.infolist()[0]
    assert first.filename == "mimetype" and first.compress_type == ZIP_STORED
    mime = b"application/vnd.oasis.opendocument.text"
    assert package.read(first) == (mime + b"-template" if template else mime)
    part = xml.fromstring(package.read("content.xml"))
    ns = writer.SPACES
    assert part.find(".//office:text/text:p[2]", ns).text == source.title
    assert part.find(".//text:h", ns) is not None
    assert part.find(".//table:table-header-rows", ns) is not None
    styles = xml.fromstring(package.read("styles.xml"))
    table_checks.check_writer(part, styles, source, palette)
    assert styles.find(".//style:footer/text:p/text:page-number", ns) is not None
    assert styles.xpath("//style:style/@style:default-outline-level", namespaces=ns) == [
        str(i) for i in range(1, 7)]
    for name in ("Title", "Contents Heading", *(f"Heading {i}" for i in range(1, 7))):
        entry = styles.find(f".//style:style[@style:display-name='{name}']", ns)
        assert entry.xpath("style:text-properties/@fo:color", namespaces=ns) == [
            palette["document-heading"]], name
        spec = page.styles[entry.get(f"{{{ns['style']}}}name")]
        props = entry.find("style:paragraph-properties", ns)
        assert props.get(f"{{{ns['fo']}}}keep-with-next") == "always", name
        for edge, points in (("top", spec.before), ("bottom", spec.after)):
            assert props.get(f"{{{ns['fo']}}}margin-{edge}") == f"{points}pt", name
    for name in ("Internet link", "Visited Internet Link"):
        entry = styles.find(f".//style:style[@style:display-name='{name}']", ns)
        assert entry.xpath("style:text-properties/@fo:color", namespaces=ns) == [palette["document-link"]], name
        assert entry.xpath("style:text-properties/@style:text-underline-style", namespaces=ns) == [
            "solid"], name
    layout = styles.find(".//style:page-layout-properties", ns)
    assert layout.get(f"{{{ns['style']}}}print-orientation") == page.orientation
    assert layout.get(f"{{{ns['fo']}}}page-width") == f"{page.width_mm}mm"
    assert layout.get(f"{{{ns['fo']}}}page-height") == f"{page.height_mm}mm"
    for edge, mm in (("left", 20), ("right", 20), ("top", page.top_mm), ("bottom", 10)):
        assert layout.get(f"{{{ns['fo']}}}margin-{edge}") == f"{mm}mm"
    columns = part.xpath("//style:table-column-properties/@style:column-width", namespaces=ns)
    assert sum(int(w.removesuffix("mm")) for w in columns) == page.text_mm
    tabs = styles.xpath("//style:tab-stop/@style:position", namespaces=ns)
    assert tabs == [f"{page.text_mm}mm"] * 2
    normal = styles.find(".//style:style[@style:name='Normal']", ns)
    assert normal.xpath("style:text-properties/@fo:font-size", namespaces=ns) == ["12pt"]
    assert normal.xpath("style:paragraph-properties/@style:line-height-at-least",
                        namespaces=ns) == ["18pt"]


def check_office(path, source, palette, template, page):
    """Compare every XML part with a fresh in-memory build."""
    is_word = path.suffix in (".dotx", ".docx")
    format_module = word if is_word else writer
    memory = BytesIO()
    write(memory, format_module.parts(source, palette, template, page))
    with ZipFile(path) as package, ZipFile(memory) as fresh:
        assert package.testzip() is None
        assert package.namelist() == fresh.namelist(), path
        for part in package.namelist():
            assert package.read(part) == fresh.read(part), (path, part)
            if part.endswith((".xml", ".rels")):
                xml.fromstring(package.read(part))
        if is_word:
            scheme = xml.fromstring(package.read("word/theme/theme1.xml"))
            for key, role in (("accent1", "field"), ("accent2", "highlight"), ("accent3", "accent"),
                              ("hlink", "document-link"), ("folHlink", "document-link")):
                colour = scheme.find(f".//{{*}}{key}/{{*}}srgbClr")
                assert colour.get("val") == palette[role][1:], (path, key)
        verify = check_word if is_word else check_writer
        verify(package, template, source, page, palette)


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


def check_pdf(path, source, palette, landscape):
    """Check the final PDF text, semantic structure, embedded fonts and actual fills."""
    pdf = PdfReader(path, strict=True)
    root = pdf.root_object
    assert root["/Lang"] == "en-GB" and root["/MarkInfo"]["/Marked"], path
    sheets = source.sheets(landscape)
    assert pdf.metadata.title == source.title and len(pdf.pages) == len(sheets), path
    roles = list(semantic_roles(root["/StructTreeRoot"]))
    assert roles.count("/TH") == 3 and "/H2" in roles, path
    steps = sum(isinstance(b, Paragraph) and b.role == "Step" for b in source.blocks)
    assert roles.count("/LI") == steps, path
    headings = [p.text for p in source.blocks if isinstance(p, Paragraph) and p.role == "Heading1"]
    assert headings == [e.title for e in pdf.outline if not isinstance(e, list)], path
    for number, (page, blocks) in enumerate(zip(pdf.pages, sheets, strict=True), start=1):
        page_size(page, landscape, path)
        reading_order(page, source, blocks, number, path)
        painted_type(page, palette, path)
        table_rules(page, blocks, palette, path)
        check_fonts(page, path)


def check_fonts(page, path):
    """Check that the two embedded faces provide Unicode text on each sheet."""
    faces = [f.get_object() for f in page["/Resources"]["/Font"].values()]
    assert {str(f["/BaseFont"]).split("+")[-1] for f in faces} == {
        "NotoSans-Regular", "NotoSans-SemiBold"
    }, path
    for face in faces:
        assert face["/ToUnicode"].get_data() and face["/FontDescriptor"]["/FontFile2"].get_data()


def check(folder):
    """Check all families, modes, templates and worked examples."""
    if not __debug__:
        raise RuntimeError("Run verification with Python assertions enabled")
    table_checks.check_mixed_columns()
    count = 0
    for family in FAMILIES:
        for mode in MODES:
            palette = colours(mode)
            assert len({palette["document-heading"], palette["text"], palette["document-link"]}) == 3, mode
            for template in (True, False):
                source = read(family, template)
                kind = "flieder" if template else "example"
                for suffix, page in (("", PORTRAIT), ("-landscape", LANDSCAPE)):
                    base = folder / family / f"{kind}-{mode}{suffix}"
                    for ext in (".dotx", ".ott") if template else (".docx", ".odt"):
                        check_office(base.with_suffix(ext), source, palette, template, page)
                    check_pdf(base.with_suffix(".pdf"), source, palette, bool(suffix))
                    count += 1
    print(f"{2 * count} Office files and {count} tagged PDF files checked")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, nargs="?", default=ROOT)
    check(parser.parse_args().folder)
