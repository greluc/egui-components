"""Check the published handbook against its manuscript and accessible reading order."""

import re
import sys
from io import BytesIO
from pathlib import Path

from PIL import Image
from pypdf import PdfReader
from reportlab.pdfgen.canvas import Canvas

from build import Article, article_page
from press.contrast import verify_colours
from press.engineering import schedule
from press.page import FIELD, HIGHLIGHT, ICONS, MODES, ROOT, Edition, dimension, editions, load_faces


def check_subsections(mode):
    """Exercise all supported manuscript levels even in editions with shallow sections."""
    load_faces()
    stream = BytesIO()
    canvas = Canvas(stream)
    canvas.showPage()
    sample = Article("Chapter", "Article", ["Lead", "#### Group", "##### Part", "###### Detail"], 2)
    marks = article_page(canvas, Edition(mode), sample, first=True)
    canvas.save()
    assert [mark.role for mark in marks] == ["H2", "H3", "P", "H4", "H5", "H6"]
    verify_colours(PdfReader(stream).pages[1], mode, sample.title)


def check_page(page, expected, parent_tree):
    """Check page structure, embedded faces and linked annotations."""
    assert expected in " ".join(page.extract_text().split()), expected
    assert page["/Tabs"] == "/S", expected
    tags = parent_tree[page["/StructParents"]]
    codes = re.findall(rb"/MCID\s+(\d+)", page.get_contents().get_data())
    assert list(map(int, codes)) == list(range(len(tags))), expected
    for index, tag in enumerate(tags):
        node = tag.get_object()
        assert node["/Pg"].indirect_reference == page.indirect_reference, expected
        if node["/S"] == "/Figure":
            assert node["/Alt"].strip(), expected
        if node["/S"] == "/Link":
            assert node["/K"][0] == index, expected
        else:
            assert node["/K"] == index, expected
    for ref in page.get("/Annots", []):
        link = ref.get_object()
        target = parent_tree[link["/StructParent"]].get_object()
        assert target["/S"] == "/Link" and target["/K"][1]["/Obj"].indirect_reference == ref, expected
    for ref in page["/Resources"]["/Font"].values():
        face = ref.get_object()
        assert face["/FontDescriptor"]["/FontFile2"].get_data(), expected
        assert face["/ToUnicode"].get_data() and "NotoSans" in face["/BaseFont"], expected


def check_navigation(reader, source, titles):
    """Check the outline and each contents link against its actual destination."""
    chapters = re.findall(r"^## (.+)$", source, re.MULTILINE)
    main = [item.title for item in reader.outline if not isinstance(item, list)]
    assert main == ["Brand handbook", "Contents", *chapters, "Credits"]
    sub = [entry for group in reader.outline if isinstance(group, list) for entry in group]
    links = reader.pages[1]["/Annots"]
    targets = zip(titles, reader.pages[2:], links, sub, strict=True)
    for title, page, ref, bookmark in targets:
        link = ref.get_object()
        assert link["/Contents"] == title == bookmark.title, title
        assert link["/Dest"][0] == page.indirect_reference, title
        assert bookmark["/Page"].indirect_reference == page.indirect_reference, title


def check_text(reader, source):
    """Catch missing copy even where headings and page counts still match."""
    articles = re.split(r"^### ", source, flags=re.MULTILINE)[1:]
    for article, page in zip(articles, reader.pages[2:-1], strict=True):
        visible = " ".join(page.extract_text().split())
        for line in article.splitlines():
            if line.startswith(("## ", "[")) or line == ">":
                continue
            copy = re.sub(r"^#{4,6} ", "", line).removeprefix("> ")
            copy = copy.removeprefix('<span lang="de-DE">').removesuffix("</span>")
            assert copy in visible, copy


def check_artwork(reader, titles):
    """Match the cover scene and both tagged identities to the distributed PNGs."""
    for title, files in (
        ("Brand handbook", ("greluc/logo-on-violet.png", "workbench.png")),
        ("Names and attribution", ("greluc/logo-on-violet.png", "lucwerk/logo-on-violet.png")),
    ):
        page = reader.pages[titles.index(title)]
        images = page["/Resources"].get("/XObject", {})
        drawn = [images[args[0]] for args, op in page.get_contents().operations if op == b"Do"]
        for image, file in zip(drawn, files, strict=True):
            with Image.open(ROOT / "brand/marks" / file) as source:
                assert (image["/Width"], image["/Height"]) == source.size, file
                assert image.get_data() == source.convert("RGB").tobytes(), file
                if "A" in source.getbands():
                    assert image["/SMask"].get_data() == source.getchannel("A").tobytes(), file


def check_examples(reader, elements):
    """Keep the text equivalents in sync with the distributed assets."""
    alternatives = [node["/Alt"] for node in elements if node["/S"] == "/Figure"]
    assert "greluc" in alternatives
    assert any("greluc" in text and "LucWerk" in text and "lime" in text for text in alternatives)
    for palette in MODES.values():
        pair = f"{palette['accent']} on {palette['canvas']}"
        assert any(pair in text for text in alternatives), pair
    assert any(FIELD in text and HIGHLIGHT in text for text in alternatives)
    inventory = next(text for text in alternatives if "Camera 01" in text)
    assert "Table" in inventory and "desk" in inventory
    example = next(text for page in reader.pages if "Camera 01" in (text := page.extract_text()))
    specimen = " ".join(example.split()).partition(inventory)[0]
    for item in ("Camera 01", "Desk"):
        assert specimen.count(item) == 2, item
    for name in ("compact", "comfortable", "touch"):
        pair = f"{dimension('target', name)} and {dimension('gap', name)}"
        assert any(pair in text for text in alternatives), name
    sender = (ROOT / "email/signature.txt").read_text(encoding="utf-8").splitlines()
    assert any(", ".join(sender) in text for text in alternatives)
    title, paths = schedule()
    drawing = next(text for text in alternatives if "DEMO-E02" in text)
    assert "training only" in drawing and "open contact S1" in drawing
    extract = next(page for page in reader.pages if "DEMO-E02" in page.extract_text())
    visible = " ".join(extract.extract_text().split())
    assert " ".join(title.split()) in visible
    for path, start, end, via in paths:
        assert f"{start} to {end}" in drawing
        assert all(cell in visible for cell in (path, start, end, via))
    notice = (ICONS / "LICENSE").read_text(encoding="utf-8")
    assert " ".join(notice.split()) in " ".join(reader.pages[-1].extract_text().split())


def check(path, mode):
    """Validate chapters, language changes and all manuscript links."""
    check_subsections(mode)
    source = Path(__file__).with_name("handbook.md").read_text(encoding="utf-8")
    headings = re.findall(r"^### (.+)$", source, re.MULTILINE)
    reader = PdfReader(path, strict=True)
    root = reader.root_object
    assert root["/Lang"] == "en-GB" and root["/MarkInfo"]["/Marked"]
    assert reader.outline and reader.metadata.title
    tree = root["/StructTreeRoot"]["/ParentTree"]["/Nums"]
    parent_tree = dict(zip(tree[::2], tree[1::2], strict=True))
    pages = ["Brand handbook", "Contents", *headings, "Icon licence"]
    check_navigation(reader, source, pages[2:])
    check_text(reader, source)
    lines = 0
    for page, title in zip(reader.pages, pages, strict=True):
        check_page(page, title, parent_tree)
        lines += verify_colours(page, mode, title)
    elements = [ref.get_object() for page in reader.pages
                for ref in parent_tree[page["/StructParents"]]]
    for level in range(4, 7):
        labels = re.findall(r"^" + "#" * level + r" (.+)$", source, re.MULTILINE)
        assert sum(node["/S"] == f"/H{level}" for node in elements) == len(labels), level
    assert parent_tree[reader.pages[1]["/StructParents"]][0].get_object()["/S"] == "/H2"
    check_artwork(reader, pages)
    check_examples(reader, elements)
    translations = sum(node.get("/Lang") == "de-DE" for node in elements)
    assert translations == source.count('<span lang="de-DE">') > 0
    links = [ref.get_object()["/A"]["/URI"] for page in reader.pages
             for ref in page.get("/Annots", []) if "/A" in ref.get_object()]
    assert sorted(links) == sorted(re.findall(r"\]\((https://[^)]+)\)", source))
    print(f"{mode}: {len(pages)} pages, {len(links)} source links, {lines} text runs checked")
    return [p.extract_text() for p in reader.pages]


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run verification with Python assertions enabled")
    primary = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("greluc.pdf")
    dark, light = [check(path, mode) for path, mode in editions(primary)]
    assert dark == light, "The editions differ in content"
