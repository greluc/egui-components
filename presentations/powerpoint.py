"""PresentationML template package with one slide master and eight custom layouts."""

from drawing import DRAWING, EMU_PER_POINT, draw, fill, paragraph
from model import FAMILY, HEIGHT, SEMIBOLD, WIDTH, Role, node

OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PACKAGE = "http://schemas.openxmlformats.org/package/2006"
PRESENTATION = "http://schemas.openxmlformats.org/presentationml/2006/main"
NAMESPACES = {"xmlns:a": DRAWING, "xmlns:p": PRESENTATION, "xmlns:r": OFFICE}
MIME = "application/vnd.openxmlformats-officedocument."
MASTER_ID = 1 << 31


def relationships(*links):
    """Assign part-local relationship IDs in declaration order."""
    root = node(None, "Relationships", xmlns=PACKAGE + "/relationships")
    for i, (kind, target) in enumerate(links, 1):
        node(root, "Relationship", Id=f"rId{i}", Type=f"{OFFICE}/{kind}", Target=target)
    return root


def theme(palette):
    """Expose editable theme colours and faces for newly inserted objects."""
    root = node(None, "a:theme", {"xmlns:a": DRAWING}, name="Flieder")
    elements = node(root, "a:themeElements")
    colours = node(elements, "a:clrScheme", name="Flieder")
    for key, role in (
        ("dk1", "text"), ("lt1", "canvas"), ("dk2", "secondary"), ("lt2", "panel"),
        ("accent1", "accent"), ("accent2", "accent-fill"), ("accent3", "highlight"),
        ("accent4", "secondary"), ("accent5", "border"), ("accent6", "selection"),
        ("hlink", "accent"), ("folHlink", "accent"),
    ):
        node(node(colours, "a:" + key), "a:srgbClr", val=palette[role][1:])
    fonts = node(elements, "a:fontScheme", name=FAMILY)
    for role, name in (("a:majorFont", SEMIBOLD), ("a:minorFont", FAMILY)):
        font = node(fonts, role)
        node(font, "a:latin", typeface=name)
        node(font, "a:ea", typeface="")
        node(font, "a:cs", typeface="")
    styles = node(elements, "a:fmtScheme", name="Flieder")
    fills = node(styles, "a:fillStyleLst")
    lines = node(styles, "a:lnStyleLst")
    effects = node(styles, "a:effectStyleLst")
    grounds = node(styles, "a:bgFillStyleLst")
    for weight in (1, 2, 3):
        for parent in (fills, grounds, node(lines, "a:ln", w=weight * EMU_PER_POINT)):
            node(node(parent, "a:solidFill"), "a:schemeClr", val="phClr")
        node(node(effects, "a:effectStyle"), "a:effectLst")
    return root


def canvas(root, name, colour):
    """Create the background and required root group."""
    content = node(root, "p:cSld", name=name)
    if colour:
        fill(node(node(content, "p:bg"), "p:bgPr"), colour)
    tree = node(content, "p:spTree")
    group = node(tree, "p:nvGrpSpPr")
    node(group, "p:cNvPr", id=1, name="")
    node(group, "p:cNvGrpSpPr")
    node(group, "p:nvPr")
    node(tree, "p:grpSpPr")
    return tree


def master(count, palette):
    """Give inserted slides the shared type scale and colour map."""
    root = node(None, "p:sldMaster", NAMESPACES, preserve=1)
    canvas(root, "Flieder", palette["canvas"])
    mapping = {f"accent{i}": f"accent{i}" for i in range(1, 7)}
    node(root, "p:clrMap", mapping, bg1="lt1", tx1="dk1", bg2="lt2", tx2="dk2",
         hlink="hlink", folHlink="folHlink")
    layouts = node(root, "p:sldLayoutIdLst")
    for index in range(1, count + 1):
        node(layouts, "p:sldLayoutId", {"r:id": f"rId{index}"}, id=MASTER_ID + index)
    styles = node(root, "p:txStyles")
    for kind, size, face in (("title", 32, SEMIBOLD), ("body", 24, FAMILY), ("other", 18, FAMILY)):
        paragraph(node(styles, f"p:{kind}Style"), (size, face, palette["text"]), level="a:lvl1pPr")
    return root


def render(pages, palette, image, *, template):
    """Return all related parts including the template-specific content type."""
    types = node(None, "Types", xmlns=PACKAGE + "/content-types")
    node(types, "Default", Extension="rels", ContentType="application/vnd.openxmlformats-package.relationships+xml")
    node(types, "Default", Extension="png", ContentType="image/png")
    parts = {
        "[Content_Types].xml": types,
        "_rels/.rels": relationships(("officeDocument", "ppt/presentation.xml")),
        "ppt/media/review.png": image,
    }

    def add(name, kind, value):
        node(types, "Override", PartName=f"/ppt/{name}.xml", ContentType=f"{MIME}{kind}+xml")
        parts[f"ppt/{name}.xml"] = value

    presentation = node(None, "p:presentation", NAMESPACES)
    kind = "template" if template else "presentation"
    add("presentation", f"presentationml.{kind}.main", presentation)
    add("theme/theme1", "theme", theme(palette))
    add("slideMasters/slideMaster1", "presentationml.slideMaster", master(len(pages), palette))
    node(node(presentation, "p:sldMasterIdLst"), "p:sldMasterId", {"r:id": "rId1"}, id=MASTER_ID)
    slide_ids = node(presentation, "p:sldIdLst")
    node(presentation, "p:sldSz", cx=WIDTH * EMU_PER_POINT, cy=HEIGHT * EMU_PER_POINT)
    node(presentation, "p:notesSz", cx=HEIGHT * EMU_PER_POINT, cy=WIDTH * EMU_PER_POINT)
    master_links = []
    slide_links = [("slideMaster", "slideMasters/slideMaster1.xml")]
    for number, page in enumerate(pages, 1):
        name = f"slideLayout{number}"
        slide = f"slide{number}"
        node(slide_ids, "p:sldId", {"r:id": f"rId{number + 1}"}, id=255 + number)
        layout_link = ("slideLayout", f"../slideLayouts/{name}.xml")
        slide_links.append(("slide", f"slides/{slide}.xml"))
        master_links.append(layout_link)
        parts[f"ppt/slideLayouts/_rels/{name}.xml.rels"] = relationships(
            ("slideMaster", "../slideMasters/slideMaster1.xml")
        )
        links = [layout_link]
        if any(slot.role == Role.PICTURE for slot in page.slots):
            links.append(("image", "../media/review.png"))
        parts[f"ppt/slides/_rels/{slide}.xml.rels"] = relationships(*links)
        layout = node(None, "p:sldLayout", NAMESPACES, type="cust", preserve=1)
        example = node(None, "p:sld", NAMESPACES)
        colour = palette["field"] if page.field else None
        draw(canvas(layout, "Flieder " + page.name.title(), colour), page, palette)
        draw(canvas(example, page.slots[0].text, None), page, palette, image)
        add(f"slideLayouts/{name}", "presentationml.slideLayout", layout)
        add(f"slides/{slide}", "presentationml.slide", example)
    parts["ppt/_rels/presentation.xml.rels"] = relationships(*slide_links)
    parts["ppt/slideMasters/_rels/slideMaster1.xml.rels"] = relationships(
        *master_links, ("theme", "../theme/theme1.xml")
    )
    return parts
