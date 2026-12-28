"""Scale drawings of greluc applications on screen and paper."""

from .page import ACCENT, FIELD, INK, LIGHT, MARGIN, MEASURE, MUTED
from .page import PAPER, ROOT, STRONG, TINT, dimension, width


def panes(page, y):
    """Keep the same detail while adding panes as available space grows."""
    start = MARGIN
    columns = [("Draft",), ("List", "Draft"), ("List", "Draft", "Notes")]
    unit = (MEASURE - 24) / 6
    for index, labels in enumerate(columns):
        for slot, label in enumerate(labels):
            x = start + slot * unit
            active = label == "Draft"
            page.field(x, y, unit, 88, FIELD if active else LIGHT["control"])
            page.label(x + (unit - width(label)) / 2, y + 49, label, 12, PAPER if active else FIELD)
        page.label(start, y + 111, ("Narrow", "Two panes", "Extra context")[index], 12, MUTED)
        start += len(labels) * unit + 12
    return 117


def targets(page, y):
    """Compare visible targets and gaps at the same scale."""
    page.field(MARGIN, y, MEASURE, 116, TINT)
    radius = dimension("shape", "radius")
    for index, name in enumerate(("compact", "comfortable", "touch")):
        size = dimension("target", name)
        gap = dimension("gap", name)
        centre = MARGIN + (index + 0.5) * MEASURE / 3
        for offset in (-size - gap / 2, gap / 2):
            page.field(centre + offset, y + 69 - size, size, size, ACCENT, radius)
        label = name.capitalize()
        page.label(centre - width(label, 12, STRONG) / 2, y + 96, label, 12, FIELD, STRONG)
    return 116


def review(page, y):
    """Show a primary and secondary action in task order."""
    page.field(MARGIN, y, MEASURE, 147, TINT)
    x = MARGIN + 20
    page.label(x, y + 38, "Draft report", 20, INK, STRONG)
    page.label(x, y + 66, "Two changes need your attention.", 14)
    height = dimension("target", "comfortable")
    radius = dimension("shape", "radius")
    primary = 146
    secondary = 103
    next_x = x + primary + dimension("gap", "comfortable")
    page.field(x, y + 90, primary, height, ACCENT, radius)
    page.label(x + 16, y + 113, "Review changes", 14, PAPER, STRONG, primary - 32)
    page.field(next_x, y + 90, secondary, height, LIGHT["border"], radius)
    page.field(next_x + 1, y + 91, secondary - 2, height - 2, LIGHT["control"], radius - 1)
    page.label(next_x + 16, y + 113, "Save draft", 14, FIELD, STRONG, secondary - 32)
    return 147


def letter(page, y):
    """Show the sender and request in a detail of a letter."""
    page.rule(MARGIN, y, MARGIN + MEASURE, y, FIELD, 2)
    page.label(MARGIN, y + 34, "greluc", 16, FIELD, STRONG)
    page.label(MARGIN + MEASURE - width("4 March 2027"), y + 34, "4 March 2027", 12, MUTED)
    page.label(MARGIN, y + 77, "Review of the draft report", 18, INK, STRONG)
    page.label(MARGIN, y + 103, "Please check the two figures on page 3 by 8 March.", 12)
    page.rule(MARGIN, y + 130, MARGIN + MEASURE, y + 130, LIGHT["border"], 0.6)
    page.label(MARGIN, y + 151, "Draft report     /     Revision 3     /     Page 1", 12, MUTED)
    return 159


def signature(page, y):
    """Keep sender information selectable on a neutral reading surface."""
    person, sender, address = (ROOT / "email/signature.txt").read_text(encoding="utf-8").splitlines()
    page.field(MARGIN, y, MEASURE, 134, TINT)
    x = MARGIN + 22
    page.field(x, y + 24, MEASURE - 44, 86, PAPER)
    page.field(x, y + 24, 3, 86, FIELD)
    page.label(x + 12, y + 48, person, 12, INK, STRONG)
    page.label(x + 12, y + 67, sender, 12, FIELD, STRONG)
    page.label(x + 12, y + 86, address, 12, ACCENT)
    page.rule(x + 12, y + 90, x + 12 + width(address), y + 90, ACCENT)
    return 134


def social(page, y):
    """Compare a landscape composition and a separate square crop."""
    for x, w in [(MARGIN, MEASURE - 166), (MARGIN + MEASURE - 150, 150)]:
        page.field(x, y, w, 150, FIELD)
        page.label(x + 16, y + 29, "greluc", 12, PAPER, STRONG)
        page.label(x + 16, y + 89, "Review", 20, PAPER, STRONG)
        page.label(x + 16, y + 116, "on the go", 20, PAPER, STRONG)
    return 150


def slides(page, y):
    """Keep matching type axes across two widescreen layouts."""
    w = (MEASURE - 14) / 2
    h = w * 9 / 16
    x = MARGIN + w + 14
    page.field(MARGIN, y, w, h, FIELD)
    page.label(MARGIN + 16, y + 28, "greluc", 12, PAPER, STRONG)
    page.label(MARGIN + 16, y + 84, "Weekly review", 21, PAPER, STRONG)
    page.label(MARGIN + 16, y + 110, "4 March 2027", 12, PAPER)
    page.field(x, y, w, h, TINT)
    page.label(x + 16, y + 29, "Publication status", 16, FIELD, STRONG)
    page.label(x + 16, y + 77, "8 of 12", 24, ACCENT, STRONG)
    page.label(x + 16, y + 105, "pages approved", 12, INK)
    return h
