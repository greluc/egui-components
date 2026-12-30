"""Single-page calibration proofs with a full-size figure and a separate legend."""

import argparse
import json
from pathlib import Path

from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics

import paper
from scene import Circle, INK, Label, ROOT, Sheet, TOKENS, VIOLET
from sheet_sizes import A4_LANDSCAPE, SIZES

TITLE = json.loads((ROOT / "tokens/document-layout.json").read_text(encoding="utf-8"))["sheetTitle"]
MARGIN = 15
FOOTER = 12
LEGEND = 5
SIDE = 100
BODY = 12 / mm


def heading(page, text):
    """Fit one measured title and the scale within the reserved strip."""
    line = TITLE["lineHeightPt"] / mm
    if line + TITLE["gapMm"] > TITLE["reservedMm"]:
        raise ValueError("The title would displace the drawing")
    ascent, descent = pdfmetrics.getAscentDescent("SemiBold", TITLE["sizePt"] / mm)
    baseline = MARGIN + (line + ascent + descent) / 2
    title = Label("Title", VIOLET, MARGIN, baseline, TITLE["sizePt"] / mm, text, True)
    scale_width = pdfmetrics.stringWidth("1:1", "SemiBold", BODY)
    scale = Label("Scale", INK, page.width - MARGIN - scale_width, baseline, BODY, "1:1", True)
    if title.x + paper.width(title) + TITLE["gapMm"] > scale.x:
        raise ValueError("Choose a shorter single-line title")
    page.items.extend((title, scale))


def reference(page, middle):
    """Place a square with axis ticks and dimension lines in true millimetres."""
    centre = page.width / 2
    half = SIDE / 2
    x, y = centre - half, middle - half
    page.outline("Reference", x, y, SIDE, SIDE)
    for offset in range(10, SIDE, 10):
        for edge, sign in ((0, 1), (SIDE, -1)):
            page.line("Ticks", x + offset, y + edge, x + offset, y + edge + sign * 2)
            page.line("Ticks", x + edge, y + offset, x + edge + sign * 2, y + offset)
    page.line("Axes", x - 5, middle, x + SIDE + 5, middle, ink=VIOLET)
    page.line("Axes", centre, y - 5, centre, y + SIDE + 5, ink=VIOLET)
    page.items.append(Circle("Axes", VIOLET, centre, middle, 5, 0.25))
    for end in (0, SIDE):
        page.line("Dimension", x + end, y - 12, x + end, y - 3)
        page.line("Dimension", x + SIDE + 3, y + end, x + SIDE + 12, y + end)
    page.line("Dimension", x, y - 9, x + SIDE, y - 9)
    page.line("Dimension", x + SIDE + 9, y, x + SIDE + 9, y + SIDE)
    page.label("Dimension", centre - 8, y - 12, "100 mm", BODY, True)
    page.label("Dimension", x + SIDE + 12, middle + 1, "100 mm", BODY, True)
    page.label("Note", x, y + SIDE + 12, "Check both sides between the line centres.", BODY)


def specimen(orientation, size):
    """Reserve the legend and page number before placing the largest possible field."""
    page = Sheet(Path(orientation), *size)
    page.description = ("Print at 100%. The square measures 100 mm in each direction. "
                        "The edge marks are 10 mm apart. The axes cross at the centre.")
    heading(page, "Calibration sheet")
    top = MARGIN + TITLE["reservedMm"]
    bottom = page.height - MARGIN - FOOTER - LEGEND
    page.outline("Figure", MARGIN, top, page.width - 2 * MARGIN, bottom - top, 0.25)
    reference(page, (top + bottom) / 2)
    for x, label, colour, weight in ((MARGIN, "Reference", INK, 0.5),
                                      (MARGIN + 45, "Centre", VIOLET, 0.25)):
        page.line("Legend", x, bottom + LEGEND / 2, x + 8, bottom + LEGEND / 2, weight, colour)
        page.label("Legend", x + 10, bottom + 4, label, BODY)
    base = page.height - MARGIN - 2
    page.label("Footer", MARGIN, base, "greluc", BODY, True)
    page.label("Footer", MARGIN + 22, base, "Print at 100% on A4. Turn off page fitting.", BODY)
    page.label("Footer", page.width - MARGIN - 24, base, "Page 1 of 1", BODY)
    return page


def build(folder):
    """Render the same measured field in each publication mode."""
    paper.load_faces()
    folder.mkdir(parents=True, exist_ok=True)
    for name, sheet in (("portrait", "a4"), ("landscape", A4_LANDSCAPE)):
        page = specimen(name, SIZES[sheet])
        for mode, colours in TOKENS["modes"].items():
            inks = {INK: colours["text"]["$value"]["hex"],
                    VIOLET: colours["document-heading"]["$value"]["hex"]}
            background = "panel" if mode.startswith("light") else "canvas"
            paper.write(page, folder / f"{name}-{mode}.pdf", inks,
                        colours[background]["$value"]["hex"], actual_size=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    build(parser.parse_args().output)
