"""Scale drawings of greluc applications on screen and paper."""

from .page import FIELD, HIGHLIGHT, LAYOUT, MARGIN, MEASURE, MODES, REGULAR, ROOT, RULE, STRONG, WHITE
from .page import dimension, width


def panes(page, y):
    """Keep the same detail while adding panes as available space grows."""
    start = MARGIN
    columns = [("Draft",), ("List", "Draft"), ("List", "Draft", "Notes")]
    unit = (MEASURE - 24) / 6
    for index, labels in enumerate(columns):
        for slot, label in enumerate(labels):
            x = start + slot * unit
            active = label == "Draft"
            page.field(x, y, unit, 88, page.colours.selection if active else page.colours.panel)
            if active:
                weight = dimension("shape", "tab-panel")
                line = y + 88 - weight / 2
                page.rule(x, line, x + unit, line, page.colours.marker, weight)
            ink = page.colours.text if active else page.colours.muted
            page.label(x + (unit - width(label)) / 2, y + 49, label, 12, ink)
        page.label(start, y + 111, ("Narrow", "Two panes", "Extra context")[index], 12, page.colours.muted)
        start += len(labels) * unit + 12
    return 117


def shared_edges(page, y):
    """Compare a single T junction with adjoining frames."""
    gap = 24
    span = (MEASURE - gap) / 2
    split = span * 0.4
    height = 88
    radius = dimension("shape", "radius")
    edge = page.colours.border

    def frame(x, top, length, depth):
        page.field(x, top, length, depth, edge, radius)
        page.field(x + 1, top + 1, length - 2, depth - 2, page.colours.tint, radius - 1)

    for index, title in enumerate(("One shared edge", "Avoid touching frames")):
        x = MARGIN + index * (span + gap)
        joint = x + split
        if index == 0:
            frame(x, y, span, height)
            page.rule(joint, y + 1, joint, y + height - 1, edge)
            page.rule(joint + 0.5, y + height / 2, x + span - 1, y + height / 2, edge)
        else:
            frame(x, y, split, height)
            for top in (y, y + height / 2):
                frame(joint, top, span - split, height / 2)
        page.label(x + 12, y + height / 2 + 4, "List")
        page.label(joint + 12, y + height / 4 + 4, "Preview")
        page.label(joint + 12, y + 3 * height / 4 + 4, "Details")
        page.label(x, y + height + 20, title, 12, page.colours.heading, STRONG)
    return height + 24


def targets(page, y):
    """Compare visible targets and gaps at the same scale."""
    page.field(MARGIN, y, MEASURE, 116, page.colours.tint)
    radius = dimension("shape", "radius")
    for index, name in enumerate(("compact", "comfortable", "touch")):
        size = dimension("target", name)
        gap = dimension("gap", name)
        centre = MARGIN + (index + 0.5) * MEASURE / 3
        for offset in (-size - gap / 2, gap / 2):
            page.field(centre + offset, y + 69 - size, size, size, page.colours.accent, radius)
        label = name.capitalize()
        page.label(centre - width(label, 12, STRONG) / 2, y + 96, label, 12, page.colours.heading, STRONG)
    return 116


def command(page, x, y, label, *, align_end=False):
    """Draw the main action in the current edition and return its width."""
    height = dimension("target", "comfortable")
    radius = dimension("shape", "radius")
    size = dimension("type", "ui-body")
    span = width(label, size, STRONG) + 32
    if align_end:
        x -= span
    page.field(x, y, span, height, page.colours.primary_edge, radius)
    page.field(x + 1, y + 1, span - 2, height - 2, page.colours.action, radius - 1)
    page.label(x + 16, y + height / 2 + 5, label, size, page.colours.on_action, STRONG)
    return span


def review(page, y):
    """Show a primary and secondary action in task order."""
    page.field(MARGIN, y, MEASURE, 147, page.colours.tint)
    x = MARGIN + 20
    page.label(x, y + 38, "Draft report", 20, page.colours.text, STRONG)
    page.label(x, y + 66, "Two changes need your attention.", 14)
    height = dimension("target", "comfortable")
    radius = dimension("shape", "radius")
    primary = command(page, x, y + 90, "Review changes")
    secondary = 103
    next_x = x + primary + dimension("gap", "comfortable")
    page.field(next_x, y + 90, secondary, height, page.colours.border, radius)
    page.field(next_x + 1, y + 91, secondary - 2, height - 2, page.colours.control, radius - 1)
    page.label(next_x + 16, y + 113, "Save draft", 14, page.colours.text, STRONG, secondary - 32)
    return 147


def letter(page, y):
    """Show the sender and request in a detail of a letter."""
    page.rule(MARGIN, y, MARGIN + MEASURE, y, page.colours.heading, 2)
    page.label(MARGIN, y + 34, "greluc", 16, page.colours.heading, STRONG)
    page.label(MARGIN + MEASURE - width("4 March 2027"), y + 34, "4 March 2027", 12, page.colours.muted)
    page.label(MARGIN, y + 77, "Review of the draft report", 18, page.document_heading, STRONG)
    page.label(MARGIN, y + 103, "Please check the two figures on page 3 by 8 March.", 12)
    page.rule(MARGIN, y + 130, MARGIN + MEASURE, y + 130, page.colours.border, RULE)
    page.label(MARGIN, y + 151, "Draft report     /     Revision 3     /     Page 1", 12, page.colours.muted)
    return 159


def review_table(page, y):
    """Show numeric alignment and the alternating paper surfaces at print size."""
    spec = LAYOUT["table"]
    inset = spec["paddingX"]
    height = 18 + 2 * spec["paddingY"]
    palette = MODES[page.colours.mode]
    rows = (("Status", "Pages", "Next step"), ("Approved", "8", "Keep the copy."),
            ("Changes needed", "3", "Check the directions."), ("Awaiting review", "1", "Check the map."))
    for index, (status, count, action) in enumerate(rows):
        top = y + index * height
        fill = page.colours.background if index % 2 else page.colours.tint
        page.field(MARGIN, top, MEASURE, height, fill if index else FIELD)
        if index > 1:
            page.field(MARGIN, top, MEASURE, RULE, palette[spec["divider"]])
        face, ink = (REGULAR, page.colours.text) if index else (STRONG, HIGHLIGHT)
        baseline = top + spec["paddingY"] + 13
        page.label(MARGIN + inset, baseline, status, 12, ink, face)
        edge = MARGIN + MEASURE / 2
        page.label(edge - inset - width(count, 12, face), baseline, count, 12, ink, face)
        page.label(edge + inset, baseline, action, 12, ink, face)
    return height * len(rows)


def signature(page, y):
    """Keep sender information selectable on a neutral reading surface."""
    person, sender, address = (ROOT / "email/signature.txt").read_text(encoding="utf-8").splitlines()
    page.field(MARGIN, y, MEASURE, 134, page.colours.control)
    x = MARGIN + 22
    page.field(x, y + 24, MEASURE - 44, 86, page.colours.panel)
    page.field(x, y + 24, 3, 86, HIGHLIGHT)
    page.label(x + 12, y + 48, person, 12, page.colours.text, STRONG)
    page.label(x + 12, y + 67, sender, 12, page.colours.heading, STRONG)
    page.label(x + 12, y + 86, address, 12, page.colours.accent)
    page.rule(x + 12, y + 90, x + 12 + width(address), y + 90, page.colours.accent)
    return 134


def social(page, y):
    """Compare a landscape composition and a separate square crop."""
    for x, w in [(MARGIN, MEASURE - 166), (MARGIN + MEASURE - 150, 150)]:
        page.field(x, y, w, 150, FIELD)
        page.label(x + 16, y + 29, "greluc", 12, WHITE, STRONG)
        page.label(x + 16, y + 89, "Review", 20, HIGHLIGHT, STRONG)
        page.label(x + 16, y + 116, "on the go", 20, WHITE, STRONG)
    return 150


def slides(page, y):
    """Keep matching type axes across two widescreen layouts."""
    w = (MEASURE - 14) / 2
    h = w * 9 / 16
    x = MARGIN + w + 14
    page.field(MARGIN, y, w, h, FIELD)
    page.label(MARGIN + 16, y + 28, "greluc", 12, WHITE, STRONG)
    page.label(MARGIN + 16, y + 84, "Weekly review", 21, HIGHLIGHT, STRONG)
    page.label(MARGIN + 16, y + 110, "4 March 2027", 12, WHITE)
    page.field(x, y, w, h, page.colours.tint)
    page.label(x + 16, y + 29, "Publication status", 16, page.colours.heading, STRONG)
    page.label(x + 16, y + 77, "8 of 12", 24, page.colours.accent, STRONG)
    page.label(x + 16, y + 105, "pages approved", 12, page.colours.text)
    return h
