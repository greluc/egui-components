"""Handbook page geometry in print points measured from the top left."""

import json
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont

from .structure import marked

ROOT = Path(__file__).resolve().parents[2]
ICONS = ROOT / "icons" / "tabler"
WIDTH, HEIGHT = A4
MARGIN = 52
MEASURE = WIDTH - 2 * MARGIN
REGULAR = "NotoRegular"
STRONG = "NotoSemiBold"


TOKENS = json.loads((ROOT / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))


def dimension(group, name):
    """Read an unscaled logical length for the reference specimens."""
    return TOKENS[group][name]["$value"]["value"]


def read_colours():
    """Load resolved sRGB values from the portable design tokens."""

    def colours(group):
        return {key: value["$value"]["hex"] for key, value in group.items()
                if not key.startswith("$")}

    return colours(TOKENS["brand"]), {key: colours(value) for key, value in TOKENS["modes"].items()
                                      if not key.startswith("$")}


BRAND, MODES = read_colours()
LIGHT = MODES["light"]
FIELD = BRAND["field"]
PAPER = BRAND["on-field"]
ACCENT = LIGHT["accent-fill"]
INK = LIGHT["text"]
MUTED = LIGHT["secondary"]
TINT = LIGHT["canvas"]


def load_faces():
    """Use the two common faces and preserve their embedded Unicode maps."""
    folder = ROOT / "crates/flieder-egui/assets/noto-sans"
    for alias, weight in [(REGULAR, "Regular"), (STRONG, "SemiBold")]:
        pdfmetrics.registerFont(TTFont(alias, str(folder / f"NotoSans-{weight}.ttf")))


def width(text, size=12, face=REGULAR):
    """Return a line's advance, rejecting unavailable glyphs."""
    glyphs = pdfmetrics.getFont(face).face.charWidths
    if missing := {char for char in text if ord(char) not in glyphs}:
        raise ValueError(f"{face} lacks {missing}")
    return pdfmetrics.stringWidth(text, face, size)


def lines(text, size, face, measure):
    """Wrap a paragraph at normal word boundaries within its actual type measure."""
    line = ""
    for word in text.split():
        trial = f"{line} {word}".strip()
        if width(trial, size, face) > measure:
            if not line or width(word, size, face) > measure:
                raise ValueError(f"Unbreakable word {word}")
            yield line
            line = word
        else:
            line = trial
    if line:
        yield line


class Page:
    """A fixed sheet with a separate sequence of semantic blocks."""

    def __init__(self, canvas, key, title, level=0):
        self.canvas = canvas
        self.marks = []
        self.number = canvas.getPageNumber()
        canvas.bookmarkPage(key)
        canvas.addOutlineEntry(title, key, level)

    def label(self, x, baseline, text, size=12, ink=INK, face=REGULAR, limit=None):
        """Draw a line inside its allocated width."""
        length = width(text, size, face)
        if length > (WIDTH - x if limit is None else limit) or not size <= baseline < HEIGHT:
            raise ValueError(f"Page {self.number}, out of bounds at ({x}, {baseline}): {text}")
        self.canvas.setFillColor(HexColor(ink))
        self.canvas.setFont(face, size)
        self.canvas.drawString(x, HEIGHT - baseline, text)

    def paragraph(self, y, text, *, size=12, leading=18, ink=INK, face=REGULAR,
                  indent=0, role="P", language=None, measure=MEASURE):
        """Set a marked paragraph and return the next available top edge."""
        with marked(self, role, language):
            for line in lines(text, size, face, measure - indent):
                self.label(MARGIN + indent, y + size, line, size, ink, face, measure - indent)
                y += leading
        return y

    def rule(self, x, y, end_x, end_y, colour, weight=1):
        """Draw a rule at the specified endpoints."""
        self.canvas.setStrokeColor(HexColor(colour))
        self.canvas.setLineWidth(weight)
        self.canvas.line(x, HEIGHT - y, end_x, HEIGHT - end_y)

    def field(self, x, y, w, h, colour, radius=0):
        """Paint one flat surface."""
        self.canvas.setFillColor(HexColor(colour))
        self.canvas.roundRect(x, HEIGHT - y - h, w, h, radius, stroke=0, fill=1)

    def finish(self):
        """Set the running matter apart from the article text."""
        with marked(self, "Artifact"):
            self.rule(MARGIN, 764, WIDTH - MARGIN, 764, LIGHT["border"], 0.6)
            self.label(MARGIN, 793, "greluc", 13, FIELD, STRONG)
            self.label(MARGIN + 61, 793, "Brand handbook", 12, MUTED)
            self.label(WIDTH - MARGIN - 18, 793, f"{self.number:02d}", 12, FIELD, STRONG)
        self.canvas.showPage()
