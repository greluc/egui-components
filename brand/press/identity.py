"""Print specimens for the core identity, typesetting and information design."""

from xml.etree import ElementTree

from reportlab.graphics.shapes import _renderPath
from reportlab.graphics.svgpath import SvgPath
from reportlab.lib.colors import HexColor

from .page import FIELD, HEIGHT, HIGHLIGHT, ICONS, MARGIN, MEASURE, MODES
from .page import REGULAR, RULE, STRONG, WHITE, width


def names(page, y):
    """Place the two full signatures at matching optical heights."""
    page.field(MARGIN, y, MEASURE, 113, FIELD)
    for column, (name, label, size) in enumerate([
        ("greluc", "Personal", 161), ("lucwerk", "Projects", 205)
    ]):
        centre = MARGIN + (column + 0.5) * MEASURE / 2
        page.artwork(f"{name}/logo-on-violet.png", centre - size / 2, y + 16, size)
        page.label(centre - width(label) / 2, y + 91, label, 12, WHITE)
    return 113


def clearance(page, y):
    """Use one type size as the spacing unit around the sender text."""
    em = 40
    x = MARGIN + 70
    text_width = width("greluc", em, STRONG)
    page.field(MARGIN, y, MEASURE, 154, page.colours.tint)
    page.field(x, y + 57, text_width, em, page.colours.background)
    page.label(x, y + 88, "greluc", em, page.colours.heading, STRONG)
    page.canvas.setDash(2, 2)
    left, right = x - em, x + text_width + em
    for side in (left, right):
        page.rule(side, y + 17, side, y + 137, page.colours.accent)
    for edge in (17, 137):
        page.rule(left, y + edge, right, y + edge, page.colours.accent)
    page.canvas.setDash()
    page.rule(x + text_width, y + 77, right, y + 77, page.colours.heading)
    page.rule(x + text_width, y + 71, x + text_width, y + 83, page.colours.heading)
    page.rule(right, y + 71, right, y + 83, page.colours.heading)
    page.label(right + 35, y + 69, "1 em", 22, page.colours.heading, STRONG)
    page.label(right + 35, y + 94, "One sender type size", 12, page.colours.muted)
    return 154


def brand_pair(page, y):
    """Pair the two brand surfaces with their approved foreground."""
    split = round(MEASURE * 0.60)
    for x, w, fill, ink, usage in [
        (MARGIN, split, FIELD, WHITE, "Covers"),
        (MARGIN + split, MEASURE - split, HIGHLIGHT, FIELD, "Marks and actions"),
    ]:
        page.field(x, y, w, 134, fill)
        page.label(x + 18, y + 39, usage, 14, ink)
        page.label(x + 18, y + 106, fill, 25, ink, STRONG)
    return 134


def modes(page, y):
    """Show the actual links and body colours on each mode’s canvas."""
    half = MEASURE / 2
    labels = [("light", "Light"), ("dark", "Dark"), ("light-contrast", "Light high contrast"),
              ("dark-contrast", "Dark high contrast")]
    for index, (key, label) in enumerate(labels):
        x, top = MARGIN + index % 2 * half, y + index // 2 * 81
        palette = MODES[key]
        page.field(x, top, half, 81, palette["canvas"])
        page.label(x + 14, top + 29, label, 15, palette["text"], STRONG)
        page.label(x + 14, top + 57, "Read", 12, palette["accent"])
        page.rule(x + 14, top + 60, x + 14 + width("Read"), top + 60, palette["accent"])
        page.label(x + 59, top + 57, palette["accent"], 12, palette["text"])
        page.label(x + 158, top + 57, palette["canvas"], 12, palette["text"])
    frame = MODES["light"]["border"]
    for edge in (MARGIN, MARGIN + MEASURE):
        page.rule(edge, y, edge, y + 162, frame, RULE)
    for edge in (y, y + 162):
        page.rule(MARGIN, edge, MARGIN + MEASURE, edge, frame, RULE)
    return 162


def hierarchy(page, y):
    """Set one short task in the three desktop roles."""
    page.field(MARGIN, y, MEASURE, 132, page.colours.tint)
    for baseline, name, sentence, size, face in [
        (40, "Heading  20", "Review the report", 20, STRONG),
        (77, "Body  14", "Two changes need your attention.", 14, REGULAR),
        (107, "Supporting  12", "Draft 3, saved at 10.24", 12, REGULAR),
    ]:
        page.label(MARGIN + 16, y + baseline, name, 12, page.colours.muted)
        page.label(MARGIN + 155, y + baseline, sentence, size, page.colours.text, face)
    return 132


def intervals(page, y):
    """Compare multiples of a common spacing unit at one scale."""
    page.field(MARGIN, y, MEASURE, 132, page.colours.tint)
    for index, size in enumerate((4, 8, 16, 32)):
        top = y + 16 + index * 27
        page.label(MARGIN + 16, top + 12, str(size), 12, page.colours.heading, STRONG)
        page.field(MARGIN + 54, top, size * 12, 12, page.colours.accent)
    return 132


def outline(page, x, y, name, size, ink=None):
    """Render a distributed Tabler outline on its native top-left SVG grid."""
    root = ElementTree.parse(ICONS / f"{name}.svg").getroot()
    if root.attrib["viewBox"] != "0 0 24 24":
        raise ValueError(f"{name} needs a 24-unit view box")
    canvas = page.canvas
    canvas.saveState()
    canvas.translate(x, HEIGHT - y)
    canvas.scale(size / 24, -size / 24)
    canvas.setLineCap(1)
    canvas.setLineJoin(1)
    canvas.setLineWidth(float(root.attrib["stroke-width"]))
    canvas.setStrokeColor(HexColor(ink or page.colours.heading))
    target = canvas.beginPath()
    for path in root:
        if path.get("stroke") != "none":
            source = SvgPath(path.attrib["d"])
            _renderPath(source, (target.moveTo, target.lineTo, target.curveTo, target.close))
    canvas.drawPath(target, stroke=1, fill=0)
    canvas.restoreState()


def icons(page, y):
    """Pair the source SVGs with visible meanings."""
    page.field(MARGIN, y, MEASURE, 113, page.colours.tint)
    for index, (key, label) in enumerate([("moon", "Dark mode"), ("sun", "Light mode"),
                                        ("circle-check", "Success"), ("alert-triangle", "Warning")]):
        x = MARGIN + MEASURE / 4 * (index + 0.5)
        outline(page, x - 17, y + 20, key, 34)
        page.label(x - width(label, 12, STRONG) / 2, y + 87, label, 12, page.colours.heading, STRONG)
    return 113


def chart(page, y):
    """Draw the illustrative counts on one zero-based scale."""
    rows = [("Approved", 8), ("Need changes", 3), ("Waiting", 1)]
    page.label(MARGIN, y + 20, "Eight of twelve pages are approved", 16, page.colours.heading, STRONG)
    for index, (label, count) in enumerate(rows):
        top = y + 40 + index * 30
        page.label(MARGIN, top + 14, label, 12, page.colours.text)
        page.field(MARGIN + 116, top, count * 41, 18, page.colours.accent if index == 0 else page.colours.muted)
        page.label(MARGIN + 125 + count * 41, top + 14, str(count), 12, page.colours.heading, STRONG)
    return 124
