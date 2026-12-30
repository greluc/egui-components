"""A training extract from the distributed connector schedule."""

from xml.etree import ElementTree

from .page import FIELD, HEIGHT, HIGHLIGHT, MARGIN, MEASURE, MODES, ROOT, RULE, STRONG, width

EDITABLE = "{http://www.freecad.org/wiki/index.php?title=Svg_Namespace}editable"
BLACK = MODES["light-contrast"]["text"]
COLUMNS = ("Path", "From", "To", "Via")


def schedule():
    """Read the three illustrative paths and their issue metadata from TechDraw."""
    root = ElementTree.parse(ROOT / "drawings/a4/connectors-example.svg").getroot()
    fields = {item.attrib[EDITABLE]: "".join(item.itertext()) for item in root.iter()
              if EDITABLE in item.attrib}
    title = "    /    ".join((fields["Identifier"], "Revision " + fields["Revision"],
                             fields["Status"], fields["Scale"]))
    paths = [[fields[f"{key}{pin}"] for key in COLUMNS] for pin in range(1, 4)]
    return title, paths


def mating_face(page, x, y, line):
    """Show the J1 face with its key up and the numbers running left to right."""
    w, h = 132, 60
    page.label(x, y + 15, "J1   Mating face", 12, page.colours.heading, STRONG)
    top = y + 35
    for side in (x, x + w):
        page.rule(side, top, side, top + h, line)
    for edge in (top, top + h):
        page.rule(x, edge, x + w, edge, line)
    for end in (x + 56, x + 76):
        page.rule(end, top - 8, end, top, line)
    page.rule(x + 56, top - 8, x + 76, top - 8, line)
    for pin in range(1, 4):
        centre = x + w / 2 + (pin - 2) * 38
        page.canvas.circle(centre, HEIGHT - top - 21, 4, stroke=1, fill=0)
        page.label(centre - width(str(pin)) / 2, top + 46, str(pin), 12, line)


def connections(page, y):
    """Set one labelled connector beside the complete schedule in live type."""
    title, paths = schedule()
    line = page.colours.text if page.colours.mode == "dark" else BLACK
    page.field(MARGIN, y, MEASURE, 32, FIELD)
    page.label(MARGIN + 12, y + 21, title, 12, HIGHLIGHT, STRONG)
    mating_face(page, MARGIN + 12, y + 43, line)
    start = MARGIN + 166
    for row, values in enumerate((COLUMNS, *paths)):
        baseline = y + 58 + 26 * row
        x = start
        for cell, measure in zip(values, (62, 70, 70, 110), strict=True):
            if row:
                page.label(x, baseline, cell, 12, line, limit=measure - 6)
            else:
                page.label(x, baseline, cell, 12, page.colours.heading, STRONG, measure - 6)
            x += measure
        page.rule(start, baseline + 7, MARGIN + MEASURE - 12, baseline + 7, line, RULE)
    return 150
