"""Title blocks, issue records and discipline-specific sheet layouts."""

from figures import circuit, connectors, mechanical
from scene import Box, Sheet, VIOLET, WHITE

SIZES = {"a4": (210, 297), "a3": (420, 297)}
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
    x = page.width - 190
    y = page.height - 55
    page.items.append(Box("BRAND", VIOLET, x, y, 180, 12))
    page.label("BRAND", x + 4, y + 8, "greluc", 5.2, True, WHITE)
    page.label("FIELDS", x + 40, y + 8, title if example else "[Drawing title]",
               5.2, True, WHITE, "Title")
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
    page.outline("FRAME", x, y, 180, 45)


def sheet(size, kind, example):
    name = f"{size}-{kind}" + ("-example" if example else "")
    page = Sheet(name, *SIZES[size])
    width = page.width - 30
    page.outline("FRAME", 20, 10, width, page.height - 20)
    heading, _, _, draw = DISCIPLINES[kind]
    page.label("FRAME", 28, 24, heading, 5, True, VIOLET)
    page.label("FIELDS", page.width - 78, 24,
               "Example only" if example else "[Project reference]", 4, True, key="Project")
    page.line("FRAME", 28, 30, page.width - 18, 30)
    page.description = f"{size.upper()} {heading.lower()} with a revision block."
    draw(page, 20 + width / 2, example)
    title_block(page, kind, example, size)
    return page


def sheets():
    for size in SIZES:
        for kind in DISCIPLINES:
            for example in (False, True):
                yield sheet(size, kind, example)
