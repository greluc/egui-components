"""OpenDocument Presentation templates with named styles, layout slots and masters."""

from model import FAMILY, HEIGHT, SEMIBOLD, TYPE, WIDTH, Role, columns, node, typography

MIME = "application/vnd.oasis.opendocument.presentation"
NS = "urn:oasis:names:tc:opendocument:xmlns:"
NAMESPACES = {
    "xmlns:" + prefix: NS + name + ":1.0"
    for prefix, name in (
        ("office", "office"), ("text", "text"), ("draw", "drawing"), ("style", "style"),
        ("table", "table"), ("presentation", "presentation"), ("fo", "xsl-fo-compatible"),
        ("svg", "svg-compatible"),
    )
}
NAMESPACES["xmlns:xlink"] = "http://www.w3.org/1999/xlink"
NAMESPACES["office:version"] = "1.3"


def geometry(box):
    """ODF and the template source use the same point coordinate system."""
    return {"svg:" + key: f"{value}pt" for key, value in vars(box).items()}


def classify(index, slot):
    """Match the page layout placeholder to its populated frame."""
    return {Role.TABLE: "table", Role.PICTURE: "graphic"}.get(slot.role, "text" if index else "title")


def style(parent, name, family):
    """Create a named style."""
    return node(parent, "style:style", {"style:name": name, "style:family": family})


def type_style(parent, size, face, colour, language):
    """Keep the text language and the selected face together."""
    lang, region = language.split("-")
    node(parent, "style:paragraph-properties", {"fo:text-align": "start", "fo:margin": "0pt"})
    node(parent, "style:text-properties", {
        "fo:font-family": face, "fo:font-size": f"{size}pt", "fo:color": colour,
        "fo:language": lang, "fo:country": region,
    })


def frame_style(parent, name, size, face, colour, language):
    """Define a reusable presentation style for the master and examples."""
    frame = style(parent, name, "presentation")
    node(frame, "style:graphic-properties", {
        "draw:fill": "none", "draw:stroke": "none", "fo:padding": "0pt",
        "draw:textarea-vertical-align": "top", "draw:auto-grow-height": "false",
    })
    type_style(frame, size, face, colour, language)


def master_name(page):
    """Group pages by background and text colour."""
    return "Cover" if page.field else "Content"


def style_name(page, slot):
    """Keep distinct proofing languages on a single master."""
    return f"{master_name(page)}-{slot.role}-{slot.language}"


def master(parent, named, page, palette):
    """Define the title and first outline level using Impress master style names."""
    name = master_name(page)
    root = node(parent, "style:master-page", {
        "style:name": name, "style:page-layout-name": "Wide", "draw:style-name": name,
    })
    body = next(slot for slot in page.slots if slot.role == Role.BODY)
    for slot, kind, suffix in ((page.slots[0], "title", "title"), (body, "outline", "outline1")):
        label = f"{name}-{suffix}"
        frame_style(named, label, *typography(page, slot, palette), slot.language)
        frame = node(root, "draw:frame", geometry(slot.box) | {
            "presentation:class": kind, "presentation:placeholder": "true",
            "draw:layer": "backgroundobjects", "presentation:style-name": label,
        })
        node(frame, "draw:text-box")


def styles(pages, palette):
    """Create the two masters and eight page layouts independently of sample content."""
    root = node(None, "office:document-styles", NAMESPACES)
    named = node(root, "office:styles")
    automatic = node(root, "office:automatic-styles")
    paper = node(automatic, "style:page-layout", {"style:name": "Wide"})
    node(paper, "style:page-layout-properties", {
        "fo:page-width": f"{WIDTH}pt", "fo:page-height": f"{HEIGHT}pt",
        "fo:margin": "0pt", "style:print-orientation": "landscape",
    })
    masters = node(root, "office:master-styles")
    layouts = {page.name: page for page in pages}
    for page in (layouts["title"], layouts["text"]):
        name = master_name(page)
        surface = style(automatic, name, "drawing-page")
        node(surface, "style:drawing-page-properties", {
            "draw:fill": "solid", "draw:fill-color": palette["field" if page.field else "canvas"],
        })
        master(masters, named, page, palette)
    for page in pages:
        layout = node(named, "style:presentation-page-layout", {"style:name": page.name})
        for i, slot in enumerate(page.slots):
            node(layout, "presentation:placeholder", geometry(slot.box) | {
                "presentation:object": classify(i, slot),
            })
    defined = set()
    for page in pages:
        for slot in page.slots:
            label = style_name(page, slot)
            if slot.role in TYPE and label not in defined:
                frame_style(named, label, *typography(page, slot, palette), slot.language)
                defined.add(label)
    return root


def table(parent, slot, automatic, palette):
    """Use table cells with real header structure and editable values."""
    grid = node(parent, "table:table", {"table:name": slot.text, "table:use-first-row-styles": "true"})
    for i, width in enumerate(columns(slot.box.width)):
        name = f"Column{i}"
        node(style(automatic, name, "table-column"), "style:table-column-properties", {
            "style:column-width": f"{width}pt",
        })
        node(grid, "table:table-column", {"table:style-name": name})
    node(style(automatic, "Row", "table-row"), "style:table-row-properties", {
        "style:row-height": f"{slot.box.height / len(slot.rows):g}pt",
    })
    for name, fill, ink, face in (("Header", "control", "secondary", SEMIBOLD), ("Value", "panel", "text", FAMILY)):
        cell = style(automatic, name, "table-cell")
        node(cell, "style:table-cell-properties", {
            "fo:background-color": palette[fill], "style:vertical-align": "middle",
            "fo:border-bottom": "1pt solid " + palette["divider"], "fo:padding": "12pt",
        })
        type_style(style(automatic, name + "Text", "paragraph"), 18, face, palette[ink], slot.language)
    for index, row in enumerate(slot.rows):
        name = "Value" if index else "Header"
        tr = node(grid, "table:table-row", {"table:style-name": "Row"})
        for value in row:
            td = node(tr, "table:table-cell", {"table:style-name": name, "office:value-type": "string"})
            node(td, "text:p", {"text:style-name": name + "Text"}).text = value


def content(pages, palette, image):
    """Populate an editable example for each layout in reading order."""
    root = node(None, "office:document-content", NAMESPACES)
    automatic = node(root, "office:automatic-styles")
    presentation = node(node(root, "office:body"), "office:presentation")
    styles = set()
    for page in pages:
        slide = node(presentation, "draw:page", {
            "draw:name": page.slots[0].text, "draw:master-page-name": master_name(page),
            "presentation:presentation-page-layout-name": page.name,
        })
        for i, slot in enumerate(page.slots):
            box = slot.box.contain(image) if slot.role == Role.PICTURE else slot.box
            frame = node(slide, "draw:frame", geometry(box) | {
                "presentation:class": classify(i, slot), "presentation:user-transformed": "true",
            })
            if slot.role == Role.TABLE:
                table(frame, slot, automatic, palette)
            elif slot.role == Role.PICTURE:
                node(frame, "draw:image", {"xlink:href": "Pictures/review.png", "xlink:type": "simple"})
                node(frame, "svg:desc").text = slot.text
            else:
                name = style_name(page, slot)
                frame.set("presentation:style-name", name)
                if name not in styles:
                    type_style(style(automatic, name, "paragraph"), *typography(page, slot, palette), slot.language)
                    styles.add(name)
                text = node(frame, "draw:text-box")
                for line in slot.text.splitlines():
                    p = node(text, "text:p", {"text:style-name": name})
                    indent = len(line) - len(line.lstrip(" "))
                    if indent:
                        node(p, "text:s", {"text:c": str(indent)}).tail = line[indent:]
                    else:
                        p.text = line
    return root


def render(pages, palette, image, *, template):
    """Assemble native ODF parts with their media types."""
    media_type = MIME + "-template" if template else MIME
    manifest = node(None, "manifest:manifest", {
        "xmlns:manifest": NS + "manifest:1.0", "manifest:version": "1.3",
    })
    for name, mime in (("/", media_type), ("content.xml", "text/xml"), ("styles.xml", "text/xml"),
                       ("Pictures/review.png", "image/png")):
        node(manifest, "manifest:file-entry", {"manifest:full-path": name, "manifest:media-type": mime})
    return {
        "mimetype": media_type,
        "META-INF/manifest.xml": manifest,
        "styles.xml": styles(pages, palette),
        "content.xml": content(pages, palette, image),
        "Pictures/review.png": image,
    }
