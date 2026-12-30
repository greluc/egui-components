"""Short tables in the printed handbook."""

from .page import FIELD, HIGHLIGHT, LAYOUT, MODES, REGULAR, RULE, STRONG, width


def table(page, x, y, rows, columns, numeric=()):
    """Align the header and data on one grid with subtle horizontal dividers."""
    spec = LAYOUT["table"]
    inset = spec["paddingX"]
    height = 18 + 2 * spec["paddingY"]
    palette = MODES[page.colours.mode]
    for index, row in enumerate(rows):
        top = y + index * height
        fill = page.colours.background if index % 2 else page.colours.tint
        page.field(x, top, sum(columns), height, fill if index else FIELD)
        if index > 1:
            page.field(x, top, sum(columns), RULE, palette[spec["divider"]])
        face, ink = (REGULAR, page.colours.text) if index else (STRONG, HIGHLIGHT)
        left = x + inset
        for column, (text, span) in enumerate(zip(row, columns, strict=True)):
            measure = span - 2 * inset
            offset = measure - width(text, 12, face) if column in numeric else 0
            page.label(left + offset, top + spec["paddingY"] + 13, text, 12, ink, face, measure)
            left += span
    return height * len(rows)
