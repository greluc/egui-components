"""Paper-space drawing primitives. Coordinates are millimetres from the upper left."""

from dataclasses import dataclass, field
import json
from pathlib import Path

from sheet_sizes import A4_LANDSCAPE

ROOT = Path(__file__).resolve().parents[1]
TOKENS = json.loads((ROOT / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))
INK = TOKENS["modes"]["light-contrast"]["text"]["$value"]["hex"]
LIME = TOKENS["brand"]["highlight"]["$value"]["hex"]
VIOLET = TOKENS["brand"]["field"]["$value"]["hex"]
WHITE = TOKENS["brand"]["on-field"]["$value"]["hex"]


@dataclass(frozen=True)
class Mark:
    layer: str
    ink: str


@dataclass(frozen=True)
class Line(Mark):
    x1: float
    y1: float
    x2: float
    y2: float
    stroke: float


@dataclass(frozen=True)
class Circle(Mark):
    cx: float
    cy: float
    r: float
    stroke: float


@dataclass(frozen=True)
class Label(Mark):
    x: float
    y: float
    size: float
    text: str
    bold: bool = False
    field: str = ""


@dataclass(frozen=True)
class Box(Mark):
    x: float
    y: float
    width: float
    height: float


@dataclass
class Sheet:
    path: Path
    width: float
    height: float
    items: list[Line | Circle | Label | Box] = field(default_factory=list)
    description: str = ""

    @property
    def name(self):
        return "-".join(self.path.parts)

    @property
    def a4_landscape(self):
        return self.path.parent.name == A4_LANDSCAPE

    def line(self, layer, x1, y1, x2, y2, stroke=0.25, ink=INK):
        self.items.append(Line(layer, ink, x1, y1, x2, y2, stroke))

    def outline(self, layer, x, y, w, h, stroke=0.5):
        points = [(x, y), (x+w, y), (x+w, y+h), (x, y+h), (x, y)]
        for start, end in zip(points, points[1:]):
            self.line(layer, *start, *end, stroke)

    def label(self, layer, x, y, text, size=3.5, bold=False, ink=INK, key=""):
        self.items.append(Label(layer, ink, x, y, size, text, bold, key))
