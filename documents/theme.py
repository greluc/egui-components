"""DrawingML theme for new Word content, including inserted shapes and links."""

from model import FONT, STRONG
from pack import add, root


def theme(palette):
    """Offer lime, violet and their supporting colours on the native theme palette."""
    node = root("a:theme", {"a": "http://schemas.openxmlformats.org/drawingml/2006/main"})
    node.set("name", "Flieder")
    elements = add(node, "a:themeElements")
    colours = add(elements, "a:clrScheme", name="Flieder")
    for slot, role in (
        ("dk1", "text"), ("lt1", "paper"), ("dk2", "secondary"), ("lt2", "control"),
        ("accent1", "field"), ("accent2", "highlight"), ("accent3", "accent"),
        ("accent4", "selection"), ("accent5", "border"), ("accent6", "secondary"),
        ("hlink", "document-link"), ("folHlink", "document-link"),
    ):
        add(add(colours, "a:" + slot), "a:srgbClr", val=palette[role][1:])
    fonts = add(elements, "a:fontScheme", name="Flieder")
    for name, face in (("majorFont", STRONG), ("minorFont", FONT)):
        group = add(fonts, "a:" + name)
        for script in ("latin", "ea", "cs"):
            add(group, "a:" + script, typeface=face if script == "latin" else "")
    matrix = add(elements, "a:fmtScheme", name="Flieder")
    fills = add(matrix, "a:fillStyleLst")
    lines = add(matrix, "a:lnStyleLst")
    effects = add(matrix, "a:effectStyleLst")
    backgrounds = add(matrix, "a:bgFillStyleLst")
    for points in (1, 2, 3):
        line = add(lines, "a:ln", w=points * 12700)
        for container in (fills, line, backgrounds):
            add(add(container, "a:solidFill"), "a:schemeClr", val="phClr")
        add(add(effects, "a:effectStyle"), "a:effectLst")
    return node
