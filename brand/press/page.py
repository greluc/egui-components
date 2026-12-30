"""Handbook page geometry in print points measured from the top left."""

import json
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.lib.utils import ImageReader
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont

from .structure import marked

ROOT = Path(__file__).resolve().parents[2]
ICONS = ROOT / "crates" / "flieder-egui" / "assets" / "tabler"
WIDTH, HEIGHT = A4
MARGIN = 52
MEASURE = WIDTH - 2 * MARGIN
REGULAR = "NotoRegular"
STRONG = "NotoSemiBold"


LAYOUT = json.loads((ROOT / "tokens/document-layout.json").read_text(encoding="utf-8"))
RULE = LAYOUT["table"]["rule"]
TOKENS = json.loads((ROOT / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))


def dimension(*path):
    """Read an unscaled logical length for the reference specimens."""
    token = TOKENS
    for name in path:
        token = token[name]
    return token["$value"]["value"]


def read_colours():
    """Load resolved sRGB values from the portable design tokens."""

    def colours(group):
        return {key: value["$value"]["hex"] for key, value in group.items()
                if not key.startswith("$")}

    return colours(TOKENS["brand"]), {key: colours(value) for key, value in TOKENS["modes"].items()
                                      if not key.startswith("$")}


BRAND, MODES = read_colours()
FIELD = BRAND["field"]
WHITE = BRAND["on-field"]
HIGHLIGHT = BRAND["highlight"]


class Edition:
    """Map the screen or print surface to named inks and backgrounds."""

    def __init__(self, mode):
        if mode not in ("dark", "light"):
            raise ValueError(f"Unknown handbook edition: {mode}")
        self.mode = mode
        palette = MODES[mode]
        dark = mode == "dark"
        self.text = palette["text"]
        self.muted = palette["secondary"]
        self.accent = palette["accent"]
        self.link = palette["document-link"]
        self.action = palette["accent-fill"]
        self.on_action = palette["on-accent"]
        self.navigation = palette["nav-marker"]
        self.marker = palette["marker"]
        self.selection = palette["selection"]
        self.header = palette["header"]
        self.canvas = palette["canvas"]
        self.heading = self.accent if dark else FIELD
        self.panel = palette["panel"]
        self.control = palette["control"]
        self.primary_edge = palette["primary-edge"]
        self.border = palette["border"]
        self.background = self.canvas if dark else self.panel
        self.tint = self.panel if dark else self.canvas


def editions(output):
    """Keep the supplied filename for dark and add a sibling for routine printing."""
    return ((output, "dark"), (output.with_stem(output.stem + "-light"), "light"))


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

    def __init__(self, canvas, edition, key, title, level=0):
        self.colours = edition
        self.document_heading = HIGHLIGHT if key == "cover" else MODES[edition.mode]["document-heading"]
        self.canvas = canvas
        self.marks = []
        self.number = canvas.getPageNumber()
        canvas.bookmarkPage(key)
        canvas.addOutlineEntry(title, key, level)
        with marked(self, "Artifact"):
            self.field(0, 0, WIDTH, HEIGHT, FIELD if key == "cover" else edition.background)

    def label(self, x, baseline, text, size=12, ink=None, face=REGULAR, limit=None):
        """Draw a line inside its allocated width."""
        length = width(text, size, face)
        if length > (WIDTH - x if limit is None else limit) or not size <= baseline < HEIGHT:
            raise ValueError(f"Page {self.number}, out of bounds at ({x}, {baseline}): {text}")
        self.canvas.setFillColor(HexColor(ink or self.colours.text))
        self.canvas.setFont(face, size)
        self.canvas.drawString(x, HEIGHT - baseline, text)

    def paragraph(self, y, text, *, size=12, leading=18, ink=None, face=REGULAR,
                  indent=0, role="P", language=None, measure=MEASURE):
        """Set a marked paragraph and return the next available top edge."""
        if role in ("H1", "H2", "H3", "H4", "H5", "H6"):
            ink = self.document_heading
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

    def artwork(self, file, x, y, width):
        """Scale a supplied image to its intended width without changing the aspect ratio."""
        image = ImageReader(str(ROOT / "brand/marks" / file))
        pixels, rows = image.getSize()
        height = width * rows / pixels
        self.canvas.drawImage(image, x, HEIGHT - y - height, width, height, mask="auto")
        return height

    def finish(self):
        """Set the running matter apart from the article text."""
        with marked(self, "Artifact"):
            self.rule(MARGIN, 764, WIDTH - MARGIN, 764, self.colours.border, RULE)
            self.label(MARGIN, 793, "greluc", 13, self.colours.heading, STRONG)
            self.label(MARGIN + 61, 793, "Brand handbook", 12, self.colours.muted)
            self.label(WIDTH - MARGIN - 18, 793, f"{self.number:02d}", 12, self.colours.heading, STRONG)
        self.canvas.showPage()
