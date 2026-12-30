"""Title blocks, issue records and discipline-specific sheet layouts."""

from pathlib import Path

from figures import circuit, connectors, mechanical
from scene import Box, LIME, Sheet, VIOLET, WHITE
from sheet_sizes import BINDING, EDGE, SIZES

TITLE_WIDTH = 180
TITLE_HEIGHT = 45
DISCIPLINES = {
    "mechanical": ("Mechanical drawing", "Reference plate", "M01", mechanical),
    "circuit": ("Circuit diagram", "Contact paths", "E01", circuit),
    "connectors": ("Connection schedule", "Connector faces", "E02", connectors),
}


def row(page, x, y, cells):
    for width, label, key, value in cells:
        page.line("FRAME", x, y, x + width, y)
        page.line("FRAME", x, y, x, y + 11)
        page.label("FRAME", x + 2, y + 3.8, label, 2.8, True, VIOLET)
        page.label("FIELDS", x + 2, y + 8.9, value, key=key)
        x += width


def title_block(page, kind, example, size):
    _, title, number, _ = DISCIPLINES[kind]
    x = page.width - EDGE - TITLE_WIDTH
    y = page.height - EDGE - TITLE_HEIGHT
    page.items.append(Box("BRAND", VIOLET, x, y, TITLE_WIDTH, 12))
    page.label("BRAND", x + 4, y + 8, "greluc", 5.2, True, WHITE)
    page.label("FIELDS", x + 40, y + 8, title if example else "[Drawing title]",
               5.2, True, LIME, "Title")
    scale = "1:1" if kind == "mechanical" else "NTS"
    row(page, x, y + 12, [
        (66, "Drawing identifier", "Identifier", f"DEMO-{number}" if example else "[Identifier]"),
        (23, "Revision", "Revision", "A" if example else "[Rev]"),
        (46, "Status", "Status", "Training only" if example else "Draft"),
        (23, "Format", "Format", size.upper()),
        (22, "Sheet", "Sheet", "1 / 1"),
    ])
    row(page, x, y + 23, [
        (42, "Prepared by", "Author", "greluc" if example else "[Author]"),
        (47, "Checked by", "Reviewer", "Unreviewed"),
        (46, "Approved by", "Approver", "Unapproved"),
        (23, "Scale", "Scale", scale if example else "[Scale]"),
        (22, "Units", "Units", "mm" if kind == "mechanical" else "N/A"),
    ])
    row(page, x, y + 34, [
        (42, "Issue date", "IssueDate", "Unissued"),
        (47, "Owner", "Owner", "greluc"),
        (68, "Revision description", "Change", "Illustrative example" if example else "[Change]"),
        (23, "Language", "Language", "en-GB"),
    ])
    page.outline("FRAME", x, y, TITLE_WIDTH, TITLE_HEIGHT)


def sheet(size, kind, example):
    name = kind + ("-example" if example else "")
    page = Sheet(Path(size) / name, *SIZES[size])
    width = page.width - BINDING - EDGE
    page.outline("FRAME", BINDING, EDGE, width, page.height - 2*EDGE)
    heading, _, number, draw = DISCIPLINES[kind]
    page.label("FRAME", 28, 24, heading, 5, True, VIOLET)
    page.label("FIELDS", page.width - 78, 24,
               "Example only" if example else "[Project reference]", 4, True, key="Project")
    page.line("FRAME", 28, 30, page.width - 18, 30)
    paper = size.partition("-")[0]
    short = page.a4_landscape
    orientation = " landscape" if short else ""
    page.description = f"{paper.upper()}{orientation} {heading.lower()} with a revision block."
    if short and example:
        page.description += f" DEMO-{number}, revision A, training only."
    # The short sheet keeps the A4 drawing column and puts annotations on its right.
    column = SIZES["a4"][0] - BINDING - EDGE if short else width
    draw(page, BINDING + column / 2, example, short=short)
    title_block(page, kind, example, paper)
    return page


def sheets():
    for size in SIZES:
        for kind in DISCIPLINES:
            for example in (False, True):
                yield sheet(size, kind, example)
