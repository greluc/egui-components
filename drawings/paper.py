"""Vector screen and paper editions with dimensioned page boxes and embedded type."""

from reportlab.lib.colors import HexColor
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas

from scene import Box, Circle, INK, Label, Line, ROOT, TOKENS, VIOLET


def load_faces():
    for weight in ("Regular", "SemiBold"):
        face = ROOT / "crates/flieder-egui/assets/noto-sans" / f"NotoSans-{weight}.ttf"
        pdfmetrics.registerFont(TTFont(weight, str(face)))


def width(item):
    return pdfmetrics.stringWidth(item.text, "SemiBold" if item.bold else "Regular", item.size)


def write_editions(page, base):
    dark = TOKENS["modes"]["dark"]
    inks = {INK: dark["text"]["$value"]["hex"], VIOLET: dark["accent"]["$value"]["hex"]}
    write(page, base.with_suffix(".pdf"), inks, dark["canvas"]["$value"]["hex"])
    write(page, base.with_name(base.name + "-light.pdf"), {}, None)


def write(page, path, inks, background, *, actual_size=False):
    actual_size = actual_size or page.a4_landscape
    options = dict(initialFontName="Regular", pdfVersion=(1, 6)) if actual_size else {}
    pdf = Canvas(str(path), pagesize=(page.width*mm, page.height*mm), invariant=True,
                 lang="en-GB", **options)
    if actual_size:
        pdf.setViewerPreference("PrintScaling", "None")
    pdf.setAuthor("greluc")
    pdf.setTitle(page.name.replace("-", " ").capitalize())
    pdf.setSubject(page.description)
    pdf.scale(mm, mm)
    if background:
        pdf.setFillColor(HexColor(background))
        pdf.rect(0, 0, page.width, page.height, fill=1, stroke=0)
    for item in page.items:
        ink = item.ink if isinstance(item, Box) else inks.get(item.ink, item.ink)
        pdf.setFillColor(HexColor(ink))
        pdf.setStrokeColor(HexColor(ink))
        if isinstance(item, (Line, Circle)):
            pdf.setLineWidth(item.stroke)
        match item:
            case Line():
                pdf.line(item.x1, page.height-item.y1, item.x2, page.height-item.y2)
            case Circle():
                pdf.circle(item.cx, page.height-item.cy, item.r)
            case Box():
                pdf.rect(item.x, page.height-item.y-item.height, item.width, item.height, fill=1, stroke=0)
            case Label():
                pdf.setFont("SemiBold" if item.bold else "Regular", item.size)
                pdf.drawString(item.x, page.height-item.y, item.text)
            case _:
                raise TypeError(item)
    pdf.showPage()
    pdf.save()
