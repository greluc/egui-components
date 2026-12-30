"""DrawingML placeholders, editable tables and picture frames."""

from model import FAMILY, SEMIBOLD, TYPE, Role, columns, node, typography

EMU_PER_POINT = 12700
DRAWING = "http://schemas.openxmlformats.org/drawingml/2006/main"


def fill(parent, colour):
    """Use one of the exported opaque sRGB roles."""
    node(node(parent, "a:solidFill"), "a:srgbClr", val=colour.removeprefix("#"))


def position(parent, box, tag="a:xfrm"):
    """Set the transform in English Metric Units."""
    transform = node(parent, tag)
    node(transform, "a:off", x=box.x * EMU_PER_POINT, y=box.y * EMU_PER_POINT)
    node(transform, "a:ext", cx=box.width * EMU_PER_POINT, cy=box.height * EMU_PER_POINT)


def paragraph(parent, style, text="", lang="en-GB", level=None):
    """Style both the layout defaults and individual language runs."""
    size, face, colour = style
    p = node(parent, "a:p") if level is None else parent
    props = node(p, level or "a:pPr", algn="l", marL=0, indent=0)
    node(props, "a:buNone")
    defaults = node(props, "a:defRPr", lang=lang, sz=size * 100)
    fill(defaults, colour)
    node(defaults, "a:latin", typeface=face)
    if level is None:
        run = node(p, "a:r")
        node(run, "a:rPr", lang=lang)
        node(run, "a:t").text = text


def placeholder(tree, slot, index, shape, kind):
    """Match the slide instance and its layout by placeholder index."""
    item = node(tree, "p:" + shape[0].lower() + shape[1:])
    properties = node(item, f"p:nv{shape}Pr")
    info = node(properties, "p:cNvPr", id=index + 2, name=slot.role + " " + str(index + 1))
    if shape != "Sp":
        info.set("descr", slot.text)
    node(properties, f"p:cNv{shape}Pr")
    node(node(properties, "p:nvPr"), "p:ph", type=kind, idx=index)
    return item


def picture(tree, slot, index, image):
    """Embed the screenshot with alternative text and keep it replaceable."""
    item = placeholder(tree, slot, index, "Pic", "pic")
    blip = node(item, "p:blipFill")
    node(blip, "a:blip", {"r:embed": "rId2"})
    node(node(blip, "a:stretch"), "a:fillRect")
    props = node(item, "p:spPr")
    position(props, slot.box.contain(image))
    node(node(props, "a:prstGeom", prst="rect"), "a:avLst")


def table(tree, slot, index, palette):
    """Build a native table with an identified header row."""
    frame = placeholder(tree, slot, index, "GraphicFrame", "tbl")
    position(frame, slot.box, "p:xfrm")
    data = node(node(frame, "a:graphic"), "a:graphicData", uri=DRAWING.removesuffix("/main") + "/table")
    grid = node(data, "a:tbl")
    node(grid, "a:tblPr", firstRow=1)
    tracks = node(grid, "a:tblGrid")
    for width in columns(slot.box.width):
        node(tracks, "a:gridCol", w=width * EMU_PER_POINT)
    for number, row in enumerate(slot.rows):
        tr = node(grid, "a:tr", h=slot.box.height * EMU_PER_POINT // len(slot.rows))
        ink = palette["text" if number else "secondary"]
        for value in row:
            cell = node(tr, "a:tc")
            text = node(cell, "a:txBody")
            node(text, "a:bodyPr")
            paragraph(text, (18, FAMILY if number else SEMIBOLD, ink), value)
            props = node(cell, "a:tcPr", anchor="ctr", marL=12 * EMU_PER_POINT)
            for side in ("a:lnL", "a:lnR", "a:lnT"):
                node(node(props, side), "a:noFill")
            fill(node(props, "a:lnB", w=EMU_PER_POINT), palette["divider"])
            fill(props, palette["panel" if number else "control"])


def draw(tree, page, palette, image=None):
    """Draw a reusable layout or its populated example."""
    for index, slot in enumerate(page.slots):
        if image and slot.role == Role.PICTURE:
            picture(tree, slot, index, image)
            continue
        if image and slot.role == Role.TABLE:
            table(tree, slot, index, palette)
            continue
        kind = {Role.PICTURE: "pic", Role.TABLE: "tbl"}.get(slot.role, "body" if index else "title")
        shape = placeholder(tree, slot, index, "Sp", kind)
        props = node(shape, "p:spPr")
        if not image:
            position(props, slot.box)
            node(node(props, "a:prstGeom", prst="rect"), "a:avLst")
            node(props, "a:noFill")
        if slot.role not in TYPE:
            continue
        body = node(shape, "p:txBody")
        node(body, "a:bodyPr", lIns=0, rIns=0, bIns=0, tIns=0, anchor="t")
        style = typography(page, slot, palette)
        paragraph(node(body, "a:lstStyle"), style, level="a:lvl1pPr")
        lines = slot.text.splitlines() if image else [slot.role.capitalize()]
        for line in lines:
            paragraph(body, style, line, slot.language)
