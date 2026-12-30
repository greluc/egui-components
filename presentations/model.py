"""Shared slide geometry in typographic points and content from the HTML example."""

import json
from dataclasses import dataclass
from enum import StrEnum
from pathlib import Path
from struct import unpack
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parent
WIDTH, HEIGHT = 960, 540
FAMILY = "Noto Sans"
MONO = "Consolas"
SEMIBOLD = FAMILY + " SemiBold"


class Role(StrEnum):
    """Style keys shared by the browser and both template formats."""

    DISPLAY = "display"
    HEADING = "heading"
    LEAD = "lead"
    NUMBER = "number"
    LABEL = "label"
    SIGNATURE = "signature"
    BODY = "body"
    CODE = "code"
    CAPTION = "caption"
    TABLE = "table"
    PICTURE = "img"


# Points, font face and foreground role on a standard page.
TYPE = {
    Role.DISPLAY: (42, SEMIBOLD, "text"),
    Role.HEADING: (32, SEMIBOLD, "text"),
    Role.NUMBER: (88, SEMIBOLD, "accent"),
    Role.SIGNATURE: (21, SEMIBOLD, "text"),
    Role.LABEL: (21, SEMIBOLD, "accent"),
    Role.LEAD: (36, SEMIBOLD, "accent"),
    Role.BODY: (24, FAMILY, "text"),
    Role.CAPTION: (18, FAMILY, "secondary"),
    Role.CODE: (20, MONO, "text"),
}


@dataclass(frozen=True)
class Box:
    """Frame in the 16:9 master."""

    x: int
    y: int
    width: int
    height: int

    def contain(self, png):
        """Centre the entire image without stretching it."""
        width, height = unpack(">II", png[16:24])
        scale = min(self.width / width, self.height / height)
        fitted = round(scale * width), round(scale * height)
        return Box(self.x + (self.width - fitted[0]) // 2, self.y + (self.height - fitted[1]) // 2, *fitted)


@dataclass(frozen=True)
class Slot:
    """An editable placeholder and its example value."""

    role: Role
    box: Box
    text: str
    language: str
    rows: tuple = ()

    @classmethod
    def read(cls, element, language):
        """Read a text, picture or table placeholder."""
        role = Role(element.get("class", element.tag))
        box = Box(*map(int, element.attrib["data-box"].split()))
        if min(box.x, box.y) < 0 or box.x + box.width > WIDTH or box.y + box.height > HEIGHT:
            raise ValueError(f"{role} lies outside the slide")
        rows = tuple(tuple(cell.text for cell in row) for row in element.findall(".//tr"))
        text = element.get("alt") or element.get("aria-label") or "".join(element.itertext())
        return cls(role, box, text, element.get("lang", language), rows)


@dataclass(frozen=True)
class Layout:
    """A named layout with a unique title, followed by its content in reading order."""

    name: str
    slots: tuple[Slot, ...]

    @property
    def field(self):
        """Use a full-page brand surface on opening and closing slides."""
        return self.name in ("title", "closing")


def typography(page, slot, palette):
    """Resolve the foreground colour of the master or page frame."""
    size, face, key = TYPE[slot.role]
    if page.field:
        key = "highlight" if slot.role == Role.DISPLAY else "on-field"
    return size, face, palette[key]


def source():
    """Read the semantic HTML and the design core's four exported palettes."""
    html = ET.parse(ROOT / "index.html")
    pages = []
    for section in html.findall("body/main/section"):
        lang = section.get("lang", html.getroot().attrib["lang"])
        pages.append(Layout(section.attrib["id"], tuple(Slot.read(slot, lang) for slot in section)))
    tokens = json.loads((ROOT.parent / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))
    preview = html.find(".//img")
    images = {mode: ROOT / preview.get(f"data-{mode}", preview.attrib["src"]) for mode in tokens["modes"]}
    return pages, tokens, images


def palette(tokens, mode):
    """Use the mode canvas in place of large violet areas in high contrast."""
    colours = {k: v["$value"]["hex"] for k, v in (tokens["brand"] | tokens["modes"][mode]).items()}
    colours["header"], colours["on-header"] = colours["field"], colours["on-field"]
    if mode.endswith("-contrast"):
        colours["field"], colours["on-field"] = colours["canvas"], colours["text"]
        colours["header"], colours["on-header"] = colours["text"], colours["canvas"]
        colours["highlight"] = colours["text"]
    return colours


def columns(width):
    """Give the longest labels almost half the table width."""
    first = round(.48 * width)
    last = round(.2 * width)
    return first, width - first - last, last


def node(parent, tag, attributes=None, **extra):
    """Create an XML node with the package's original namespace prefixes."""
    attrs = {k: str(v) for k, v in ((attributes or {}) | extra).items()}
    return ET.Element(tag, attrs) if parent is None else ET.SubElement(parent, tag, attrs)
