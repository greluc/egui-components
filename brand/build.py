"""Typeset the tagged greluc screen and print editions from the maintained manuscript."""

import argparse
from dataclasses import dataclass
from io import BytesIO
from pathlib import Path
import re

from reportlab.pdfbase.pdfdoc import PDFString
from reportlab.pdfgen.canvas import Canvas

from press import applications, engineering, identity, workspace
from press.page import HEIGHT, HIGHLIGHT, ICONS, LAYOUT, MARGIN, MEASURE, WHITE, Edition, editions
from press.page import REGULAR, RULE, STRONG, WIDTH, Page, load_faces, width
from press.structure import marked, tag_pdf

FIGURES = {
    "Names and attribution": identity.names,
    "Sender and clear space": identity.clearance,
    "Violet and lime": identity.brand_pair,
    "Four modes": identity.modes,
    "Type and reading": identity.hierarchy,
    "Alignment and space": identity.intervals,
    "Icons with a purpose": identity.icons,
    "Charts people can check": identity.chart,
    "One selection across views": workspace.collection,
    "Space follows the task": applications.panes,
    "Shared edges": applications.shared_edges,
    "Input and focus": applications.targets,
    "A review page": applications.review,
    "Reports and letters": applications.letter,
    "Spacing and tables": applications.review_table,
    "Email signature": applications.signature,
    "Social and small formats": applications.social,
    "Presentations": applications.slides,
    "Drawings and connections": engineering.connections,
}


@dataclass(frozen=True)
class Article:
    """One print page and its location in the handbook."""

    chapter: str
    title: str
    body: list[str]
    page: int


def manuscript():
    """Split chapter and article headings, preserving source and licence order."""
    source = Path(__file__).with_name("handbook.md").read_text(encoding="utf-8")
    front, *sections = re.split(r"^## ", source, flags=re.MULTILINE)
    chapters = {}
    number = 3
    for section in sections:
        name, *texts = re.split(r"^### ", section, flags=re.MULTILINE)
        articles = []
        for text in texts:
            title, *body = text.strip().split("\n\n")
            articles.append(Article(name.strip(), title.strip(), body, number))
            number += 1
        chapters[name.strip()] = articles
    notice = (ICONS / "LICENSE").read_text(encoding="utf-8")
    licence = Article("Credits", "Icon licence", notice.strip().split("\n\n"), number)
    chapters[licence.chapter] = [licence]
    return front.strip().split("\n\n"), chapters


def cover(canvas, edition, front):
    """Show the personal and project marks in use on the cover."""
    sender, title, description = front
    page = Page(canvas, edition, "cover", title)
    with marked(page, "Figure", description=sender.removeprefix("# ")):
        page.artwork("greluc/logo-on-violet.png", MARGIN, 48, 132)
    page.paragraph(141, title, size=54, face=STRONG, role="H1")
    page.paragraph(228, description, size=19, leading=27, ink=WHITE)
    caption = "Illustration of the greluc notebook and a board with the LucWerk symbol."
    image_top = 305
    with marked(page, "Figure", description=caption):
        height = page.artwork("workbench.png", MARGIN, image_top, MEASURE)
    page.paragraph(image_top + height + 12, caption, ink=WHITE, role="Artifact")
    with marked(page, "Artifact"):
        page.rule(MARGIN, 741, WIDTH - MARGIN, 741, HIGHLIGHT)
    page.paragraph(764, "Flieder", size=14, face=STRONG, ink=WHITE)
    canvas.showPage()
    return page.marks


def contents(canvas, edition, chapters):
    """Link the contents to each article in column reading order."""
    page = Page(canvas, edition, "contents", "Contents")
    page.paragraph(48, "Contents", size=32, face=STRONG, role="H2")
    column = MEASURE / 2 + 8
    for side in range(2):
        x = MARGIN + side * column
        y = 110
        for chapter, articles in list(chapters.items())[3 * side:3 * (side + 1)]:
            with marked(page, "H3"):
                page.label(x, y + 15, chapter, 15, page.document_heading, STRONG, column - 8)
            y += 38
            for article in articles:
                with marked(page, "Link"):
                    page.label(x, y, f"{article.page:02d}", 12, page.colours.link, STRONG)
                    page.label(x + 27, y, article.title, ink=page.colours.link, limit=column - 41)
                    page.rule(x + 27, y + 3, x + 27 + width(article.title), y + 3, page.colours.link, RULE)
                    bounds = (x, HEIGHT - y - 5, x + column - 9, HEIGHT - y + 14)
                    canvas.linkRect(article.title, str(article.page), bounds, relative=0, thickness=0)
                y += 24
            y += 16
        if y > 766:
            raise ValueError(f"Contents column {side + 1} exceeds its allocation")
    page.finish()
    return page.marks


def references(page, links):
    """Provide one line of descriptive, visibly underlined reference links."""
    x = MARGIN
    for label, url in links:
        length = width(label)
        with marked(page, "Link"):
            page.label(x, 733, label, 12, page.colours.link, limit=WIDTH - MARGIN - x)
            page.rule(x, 736, x + length, 736, page.colours.link, RULE)
            page.canvas.linkURL(url, (x, HEIGHT - 740, x + length, HEIGHT - 718), Contents=PDFString(label))
        x += length + 19


def example(page, y, block):
    """Preserve paragraph-level language changes in translated samples."""
    start = y
    for line in block.splitlines():
        if line == ">":
            y += 3
            continue
        copy = line.removeprefix("> ")
        german = re.fullmatch(r'<span lang="de-DE">(.+)</span>', copy)
        text, language = (german[1], "de-DE") if german else (copy, "en-GB")
        y = page.paragraph(y, text, indent=18, language=language)
    with marked(page, "Artifact"):
        page.rule(MARGIN + 1, start, MARGIN + 1, y - 2, page.colours.accent, 2)
    return y


def article_page(canvas, edition, article, first):
    """Set the article and fail if it exceeds the print grid."""
    if first:
        chapter_key = f"chapter-{article.page}"
        canvas.bookmarkPage(chapter_key)
        canvas.addOutlineEntry(article.chapter, chapter_key, 0)
    page = Page(canvas, edition, str(article.page), article.title, 1)
    if article.page != page.number:
        raise ValueError(f"Incorrect order for {article.title}")
    page.paragraph(42, article.chapter, size=13, face=STRONG, ink=page.document_heading,
                   role="H2" if first else "Artifact")
    y = page.paragraph(76, article.title, size=29, leading=37, face=STRONG, role="H3")
    lead, *body = article.body
    title_gap = LAYOUT["headings"]["title"]["after"]
    y = page.paragraph(y + title_gap, lead, size=15, leading=22, ink=page.colours.muted)
    links = []
    figure = FIGURES.get(article.title)
    gap = 21
    for block in body:
        if block.startswith("["):
            for line in block.splitlines():
                match = re.fullmatch(r"\[(.+?)\]\((https://.+)\)", line)
                if not match:
                    raise ValueError(f"Invalid source link {line}")
                links.append(match.groups())
            continue
        if heading := re.fullmatch(r"(#{4,6}) (.+)", block):
            depth = len(heading[1])
            size = {4: 15, 5: 13.5, 6: 12}[depth]
            spacing = LAYOUT["headings"][f"h{depth}"]
            y = page.paragraph(y + spacing["before"], heading[2], size=size, leading=16,
                               face=STRONG, role=f"H{depth}")
            gap = spacing["after"]
            continue
        y += gap
        gap = 11
        if block.startswith("> ") and figure:
            with marked(page, "Figure", description=block[2:]):
                y += figure(page, y)
            y = page.paragraph(y + 10, block[2:], ink=page.colours.muted, leading=17, role="Artifact")
            figure = None
        elif block.startswith("> "):
            y = example(page, y, block)
        else:
            y = page.paragraph(y, block)
    if y > (715 if links else 746) or figure:
        raise ValueError(f"Check layout or missing specimen, page {article.page}, end at {y}")
    references(page, links)
    page.finish()
    return page.marks


def build(mode="dark"):
    """Compose the complete book before publishing any output."""
    edition = Edition(mode)
    load_faces()
    stream = BytesIO()
    canvas = Canvas(stream, pagesize=(WIDTH, HEIGHT), invariant=1, pdfVersion=(1, 7),
                    initialFontName=REGULAR, lang="en-GB")
    canvas.setTitle(f"greluc | Brand handbook | {mode.capitalize()}")
    canvas.setAuthor("greluc")
    canvas.setCreator("Flieder")
    front, chapters = manuscript()
    canvas.setSubject(front[2])
    pages = [cover(canvas, edition, front), contents(canvas, edition, chapters)]
    for articles in chapters.values():
        for index, article in enumerate(articles):
            pages.append(article_page(canvas, edition, article, first=index == 0))
    canvas.save()
    return tag_pdf(stream, pages)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    rendered = {path: build(mode) for path, mode in editions(args.output)}
    for path, data in rendered.items():
        path.write_bytes(data)
