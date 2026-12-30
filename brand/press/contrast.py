"""Check sRGB text against the last painted surface in the generated PDF."""

from dataclasses import dataclass

from .page import FIELD, MODES, ROOT


def luminance(colour):
    """Apply the sRGB transfer curve in WCAG 2.2 relative luminance."""
    def linear(channel):
        v = channel / 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4

    r, g, b = map(linear, bytes.fromhex(colour[1:]))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(a, b):
    """Compare foreground and background before rounding."""
    dark, light = sorted((luminance(a), luminance(b)))
    return (light + 0.05) / (dark + 0.05)


@dataclass(frozen=True)
class Surface:
    """Bounds of one opaque fill in PDF user space."""

    colour: str
    left: float
    bottom: float
    right: float
    top: float

    def contains(self, x, y):
        """Locate the label's baseline start inside a rectangular field."""
        return self.left <= x <= self.right and self.bottom <= y <= self.top


def rgb(args):
    """Recover the eight-bit sRGB channels from ReportLab's decimal operands."""
    return "#" + bytes(round(v * 255) for v in args).hex().upper()


def paints(page):
    """Trace unrotated type, rules and opaque fields in ReportLab drawing order."""
    origin = (0, 0)
    transforms = []
    figure = False
    for args, op in page.get_contents().operations:
        if op == b"rg":
            ink = rgb(args)
        elif op == b"RG":
            stroke = rgb(args)
        elif op == b"q":
            transforms.append(origin)
        elif op == b"Q":
            origin = transforms.pop()
        elif op == b"cm":
            origin = args[-2:]
        elif op == b"n":
            points = []
        elif op in (b"m", b"l", b"c"):
            points.extend(zip(args[::2], args[1::2], strict=True))
        elif op in (b"f*", b"S"):
            xs, ys = zip(*points)
            if op == b"f*":
                yield Surface(ink, min(xs), min(ys), max(xs), max(ys))
            else:
                # The only translated paths are icons on a uniform specimen panel.
                midpoint = ((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2)
                yield (stroke, origin if any(origin) else midpoint, figure, False)
        elif op == b"Tm":
            anchor = args[-2:]
        elif op == b"BDC":
            figure = args[0] == "/Figure"
        elif op == b"EMC":
            figure = False
        elif op == b"Tj":
            yield (ink, anchor, figure, True)


def signature(mode, sample):
    """Check all three signature lines against the resolved palette and HTML."""
    palette = MODES[mode]
    sender = palette["accent"] if mode == "dark" else FIELD
    expected = [palette["text"], sender, palette["accent"]]
    assert sample == [(c, palette["panel"]) for c in expected], (mode, sample)
    filename = "signature.html" if mode == "dark" else "signature-light.html"
    html = (ROOT / "email" / filename).read_text(encoding="utf-8")
    for foreground, background in sample:
        assert f"color:{foreground};background-color:{background}" in html, mode


def verify_colours(page, mode, title):
    """Compare every text anchor and rule with its immediate background."""
    palette = MODES[mode]
    paper = palette["canvas"] if mode == "dark" else palette["panel"]
    expected = FIELD if page.page_number == 0 else paper
    surfaces = []
    sample = []
    rules = set()
    runs = 0
    for mark in paints(page):
        if isinstance(mark, Surface):
            surfaces.append(mark)
            continue
        ink, (x, y), figure, text = mark
        background = next(s.colour for s in reversed(surfaces) if s.contains(x, y))
        threshold = 4.5 if text else 3.0
        if figure and not text:
            rules.add((ink, background))
        if figure and text:
            sample.append((ink, background))
            if title == "Four modes" and background in ("#FFFFFF", "#000000"):
                threshold = 7.0
        assert ratio(ink, background) >= threshold, (mode, title, x, y, ink, background)
        runs += int(text)
    sheet = surfaces[0]
    assert sheet.colour == expected and sheet.contains(0, 0), (mode, title, sheet)
    assert sheet.contains(page.mediabox.width - 1, page.mediabox.height - 1), title
    if title in ("A review page", "One selection across views"):
        assert (palette["on-accent"], palette["accent-fill"]) in sample, (mode, title)
    if title == "One selection across views":
        assert (palette["nav-marker"], palette["header"]) in rules, mode
        for role in ("selection", "panel"):
            assert (palette["marker"], palette[role]) in rules, (mode, role)
    if title == "Email signature":
        signature(mode, sample)
    return runs
