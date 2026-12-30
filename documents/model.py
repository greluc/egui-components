"""Text, type and colour shared by both editable document formats."""

from dataclasses import dataclass, replace
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
LAYOUT = json.loads((ROOT.parent / "tokens/document-layout.json").read_text(encoding="utf-8"))
TABLE = LAYOUT["table"]
MODES = ("dark", "light", "dark-contrast", "light-contrast")
FAMILIES = {
    "report": ("Review report", 3),
    "technical": ("Technical reference", 1),
    "guide": ("User guide", 1),
}
SIDE_MM = 20
FONT = "Noto Sans"
STRONG = "Noto Sans SemiBold"


@dataclass(frozen=True)
class Style:
    """Named paragraph format in print points."""

    size: int
    leading: int
    ink: str = "text"
    face: str = FONT
    before: int = 0
    after: int = 0
    keep_next: bool = False
    level: int | None = None


def heading(size: int, leading: int, role: str, level: int | None = None) -> Style:
    """Keep the heading and start of its content together in both orientations."""
    return Style(size, leading, "document-heading", STRONG, **LAYOUT["headings"][role],
                 keep_next=True, level=level)


STYLES = {
    "Normal": Style(12, 18, after=6),
    "Sender": Style(16, 23, "sender", STRONG, after=16, keep_next=True),
    "Title": heading(29, 38, "title"),
    "Lead": Style(14, 21, "text", after=6),
    "TOCHeading": heading(18, 24, LAYOUT["contentsTitle"]),
    **{f"Heading{i}": heading(size, leading, f"h{i}", i)
       for i, (size, leading) in enumerate(((18, 24), (14, 20), (13, 19), (12, 18),
                                             (12, 18), (12, 18)), start=1)},
    "Step": Style(12, 18, after=3),
    "HeaderCell": Style(12, 18, TABLE["heading"], STRONG, keep_next=True),
    "BodyCell": Style(12, 18),
    "Footer": Style(12, 18, "secondary"),
}


@dataclass(frozen=True)
class Page:
    """Physical A4 sheet, including the binding edge and reusable table grid."""

    width_mm: int
    height_mm: int
    top_mm: int
    columns_mm: tuple[int, int, int]

    @property
    def text_mm(self) -> int:
        """Measure between the binding and outer margins."""
        return self.width_mm - 2 * SIDE_MM

    @property
    def landscape(self) -> bool:
        """Whether to use the landscape master in both editors."""
        return self.width_mm > self.height_mm

    @property
    def orientation(self) -> str:
        """Native Office orientation name."""
        return "landscape" if self.landscape else "portrait"

    @property
    def styles(self) -> dict[str, Style]:
        """Adjust space between blocks while retaining the body size and leading."""
        if not self.landscape:
            return STYLES
        return STYLES | {
            "Sender": replace(STYLES["Sender"], after=4),
            "Lead": replace(STYLES["Lead"], after=4),
            "Normal": replace(STYLES["Normal"], after=3),
        }


PORTRAIT = Page(210, 297, 20, (46, 40, 84))
LANDSCAPE = Page(297, 210, 15, (62, 52, 143))


@dataclass(frozen=True)
class Paragraph:
    """One editable piece of prose."""

    role: str
    text: str


@dataclass(frozen=True)
class Table:
    """Data rows including the repeating first row."""

    rows: list[list[str]]
    numeric: tuple[bool, ...]


@dataclass(frozen=True)
class Document:
    """One document with running matter and a single main reading order."""

    title: str
    date: str
    family: str
    revision: str
    blocks: list[Paragraph | Table]

    def sheets(self, landscape: bool) -> list[list[Paragraph | Table]]:
        """Open the last chapter of a wide specimen on a fresh page."""
        chapters = [i for i, block in enumerate(self.blocks)
                    if isinstance(block, Paragraph) and block.role == "Heading1"]
        if landscape and len(chapters) > 1:
            return [self.blocks[:chapters[-1]], self.blocks[chapters[-1]:]]
        return [self.blocks]

    @property
    def footer(self) -> str:
        """Align both print formats on one revision label."""
        return f"{self.family}    /    {self.revision}"


def read(family: str, template: bool) -> Document:
    """Read the supported Markdown subset and reject incomplete structures."""
    filename = "template.md" if template else "example.md"
    content = (ROOT / family / filename).read_text(encoding="utf-8").strip()
    title, lead, *body = content.split("\n\n")
    if not title.startswith("# ") or "\n" in title + lead:
        raise ValueError(f"{family} needs a title and a lead")
    blocks = [Paragraph("Title", title[2:]), Paragraph("Lead", lead)]
    for block in body:
        if block.startswith("|"):
            rows = [[cell.strip() for cell in row.strip("|").split("|")]
                    for row in block.splitlines()]
            if len(rows) < 3 or any(len(row) != len(PORTRAIT.columns_mm) for row in rows):
                raise ValueError(f"{family} needs a three-column table with a header and data")
            alignment = rows.pop(1)
            if not set(alignment) <= {"---", "---:"}:
                raise ValueError(block)
            blocks.append(Table(rows, tuple(mark == "---:" for mark in alignment)))
        elif block.startswith("1. "):
            for number, line in enumerate(block.splitlines(), start=1):
                prefix = f"{number}. "
                if not line.startswith(prefix):
                    raise ValueError(line)
                blocks.append(Paragraph("Step", line.removeprefix(prefix)))
        elif "\n" in block or re.match(r"^(#{4,}|# )", block):
            raise ValueError(block)
        elif block.startswith("## "):
            blocks.append(Paragraph("Heading1", block[3:]))
        elif block.startswith("### "):
            blocks.append(Paragraph("Heading2", block[4:]))
        else:
            blocks.append(Paragraph("Normal", block))
    kind, revision = FAMILIES[family]
    version = "Revision number" if template else f"Revision {revision}"
    date = "Issue date" if template else "4 March 2027"
    return Document(title[2:], date, kind, version, blocks)


def colours(mode: str) -> dict[str, str]:
    """Resolve paper, ink and accents from the portable token file."""
    path = ROOT.parent / "tokens/flieder.tokens.json"
    tokens = json.loads(path.read_text(encoding="utf-8"))
    roles = tokens["modes"][mode] | tokens["brand"]
    result = {k: v["$value"]["hex"] for k, v in roles.items() if not k.startswith("$")}
    dark = mode.startswith("dark")
    surfaces = TABLE["dark" if dark else "light"]
    result.update({name: result[role] for name, role in surfaces.items()})
    result["sender"] = result["accent"] if dark else result["field"]
    return result
