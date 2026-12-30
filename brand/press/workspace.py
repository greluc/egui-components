"""One inventory selection in the workspace, view and detail hierarchy."""

from .applications import command
from .identity import outline
from .page import MARGIN, MEASURE, REGULAR, STRONG, dimension, width

INSET = 12
START = MARGIN + INSET
END = MARGIN + MEASURE - INSET
DETAIL = 208
GAP = 20
SPAN = END - START - DETAIL - GAP
TAB = dimension("controls", "comfortable", "panel-tab", "visual")
ROW = dimension("controls", "comfortable", "table-row", "visual")
PANEL = TAB + 4 * ROW
HEAD = 120


def heading(page, y):
    """Show the product, the active workspace and the task."""
    colours = page.colours
    page.field(MARGIN, y, MEASURE, 36, colours.header)
    page.label(START, y + 23, "Studio", 14, colours.text, STRONG)
    outline(page, START + 68, y + 10, "layers-subtract", 16, colours.muted)
    page.label(START + 89, y + 23, "Plan", 12, colours.muted)
    active = START + 140
    outline(page, active + 8, y + 10, "layout-grid", 16, colours.text)
    page.label(active + 30, y + 23, "Manage", 12, colours.text, STRONG)
    weight = dimension("shape", "tab-workspace")
    line = y + 36 - weight / 2
    page.rule(active, line, active + 86, line, colours.navigation, weight)
    page.label(END - width("Offline"), y + 23, "Offline", 12, colours.muted)
    page.rule(START, y + 56, START + 20, y + 56, colours.marker, 2)
    page.label(START + 28, y + 60, "MANAGE   /   STUDIO", 12, colours.marker, STRONG)
    page.label(START, y + 101, "Equipment", dimension("type", "ui-title"), colours.text, STRONG)
    command(page, END, y + 68, "Compare", align_end=True)


def table(page, y):
    """Set the local tab marker below the selected view and highlight one row."""
    colours = page.colours
    page.field(START, y, SPAN, PANEL, colours.panel)
    x = START
    for label in ("Images", "Table", "Data sheet"):
        active = label == "Table"
        face = STRONG if active else REGULAR
        span = width(label, 12, face) + 2 * INSET
        if active:
            page.field(x, y, span, TAB, colours.selection)
            weight = dimension("shape", "tab-panel")
            line = y + TAB - weight / 2
            page.rule(x, line, x + span, line, colours.marker, weight)
        page.label(x + INSET, y + TAB / 2 + 4, label, 12, colours.text if active else colours.muted, face)
        x += span
    rows = (("Item", "Location"), ("Camera 01", "Desk"), ("Lens 02", "Bag"), ("Tripod 03", "Shelf"))
    for index, (item, location) in enumerate(rows):
        top = y + TAB + index * ROW
        if index == 1:
            page.field(START, top, SPAN, ROW, colours.selection)
            page.field(START, top, dimension("shape", "row-marker"), ROW, colours.marker)
        ink = colours.text if index else colours.muted
        page.label(START + INSET, top + 20, item, 12, ink, STRONG if index < 2 else REGULAR)
        page.label(START + SPAN / 2, top + 20, location, 12, ink, REGULAR if index else STRONG)


def inspector(page, y):
    """Repeat the active item under the inspector's top edge."""
    colours = page.colours
    left = END - DETAIL
    page.field(left, y, DETAIL, PANEL, colours.panel)
    weight = dimension("shape", "inspector")
    line = y + weight / 2
    page.rule(left, line, END, line, colours.marker, weight)
    inner = left + 24
    page.label(inner, y + 34, "CAMERA", 12, colours.marker, STRONG)
    page.label(inner, y + 70, "Camera 01", dimension("type", "ui-detail"), colours.text, STRONG, DETAIL - 48)
    page.label(inner, y + 104, "Location", 12, colours.muted)
    page.label(inner, y + 127, "Desk", 14, colours.text, STRONG)


def collection(page, y):
    """Compose the inventory as selectable vector text on a screen canvas."""
    height = HEAD + PANEL + INSET
    page.field(MARGIN, y, MEASURE, height, page.colours.canvas)
    heading(page, y)
    table(page, y + HEAD)
    inspector(page, y + HEAD)
    return height
