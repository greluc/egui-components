"""Check PDF contrast and native-size print renders with Poppler."""

from pathlib import Path
import subprocess
import tempfile
import unittest

from PIL import Image
from pypdf import PdfReader

from brand.press.contrast import Surface, ratio, rgb

ROOT = Path(__file__).resolve().parent
PIXELS_PER_MM = 10
DPI = round(25.4 * PIXELS_PER_MM)
RASTER_TOLERANCE_MM = 1 / PIXELS_PER_MM + 1e-6


def colours(page):
    """Match each label to the last opaque rectangle under its baseline."""
    paper = "#FFFFFF"
    backgrounds = []
    for args, op in page.get_contents().operations:
        if op == b"rg":
            ink = rgb(args)
        elif op == b"RG":
            stroke = rgb(args)
        elif op == b"re":
            x, y, width, height = args
            if (x, y) == (0, 0):
                paper = ink
            else:
                backgrounds.append(Surface(ink, x, y, x + width, y + height))
        elif op == b"Tm":
            anchor = args[-2:]
        elif op == b"Tj":
            back = next((field.colour for field in reversed(backgrounds)
                         if field.contains(*anchor)), paper)
            yield ink, back, 4.5
        elif op == b"S":
            yield stroke, paper, 3.0


def centre(image, x, y, *, vertical):
    """Measure one 0.5 mm rule at a clear crossing of the probe line."""
    samples = []
    background = image.getpixel((0, 0))
    for delta in range(-4, 5):
        px = x * PIXELS_PER_MM + (delta if vertical else 0)
        py = y * PIXELS_PER_MM + (0 if vertical else delta)
        colour = image.getpixel((px, py))
        if abs(colour[0] - background[0]) > 128:
            samples.append(px if vertical else py)
    if not samples:
        raise ValueError(f"No rule at ({x}, {y}) mm")
    return sum(samples) / len(samples) / PIXELS_PER_MM


def check_calibration(case, path, width, height):
    """Measure the title clearance, maximum field and reference axes on the printed page."""
    reader = PdfReader(path)
    page, = reader.pages
    case.assertEqual(reader.root_object["/ViewerPreferences"]["/PrintScaling"], "/None")
    text = page.extract_text().splitlines()
    case.assertEqual(text[0], "Calibration sheet 1:1")
    case.assertEqual(text.count("100 mm"), 2)
    case.assertIn("Reference Centre", text)
    case.assertTrue(text[-1].endswith("Page 1 of 1"))
    face, size = next(args for args, op in page.get_contents().operations if op == b"Tf")
    case.assertAlmostEqual(float(size) * 72 / 25.4, 20, places=4)
    case.assertIn("SemiBold", page["/Resources"]["/Font"][face]["/BaseFont"])
    for ink, back, limit in colours(page):
        case.assertGreaterEqual(ratio(ink, back), limit)
    with tempfile.TemporaryDirectory() as output:
        prefix = Path(output) / "sheet"
        subprocess.run(["pdftoppm", "-r", str(DPI), "-singlefile", "-png",
                        str(path), str(prefix)], check=True)
        with Image.open(prefix.with_suffix(".png")) as image:
            check_field(case, image, width, height)


def check_field(case, image, width, height):
    """Probe between the 10 mm ticks so they cannot bias the line centres."""
    def span(x, y, length, vertical):
        axis = centre(image, x, y, vertical=vertical)
        last = centre(image, x + length if vertical else x,
                      y if vertical else y + length, vertical=vertical)
        case.assertAlmostEqual(last - axis, length, delta=RASTER_TOLERANCE_MM)

    for pixels, length in zip(image.size, (width, height), strict=True):
        case.assertAlmostEqual(pixels / PIXELS_PER_MM, length, delta=RASTER_TOLERANCE_MM)
    top = 15 + 14
    bottom = height - 15 - 12 - 5
    gap = image.crop((15 * PIXELS_PER_MM, (top - 3) * PIXELS_PER_MM,
                      (width - 15) * PIXELS_PER_MM, top * PIXELS_PER_MM - 2))
    case.assertEqual(gap.getcolors(), [(gap.width * gap.height, image.getpixel((0, 0)))])
    span(15, top + 3, width - 30, True)
    span(20, top, bottom - top, False)
    left, start = (width - 100) / 2, (top + bottom - 100) / 2
    span(left, start + 25, 100, True)
    span(left + 25, start, 100, False)


class Proofs(unittest.TestCase):
    def test_painted_contrast(self):
        paths = list(ROOT.glob("a*/*.pdf"))
        self.assertEqual(len(paths), 36)
        for path in paths:
            with self.subTest(path=path):
                page, = PdfReader(path).pages
                pairs = list(colours(page))
                self.assertEqual({limit for _, _, limit in pairs}, {3.0, 4.5})
                for ink, back, limit in pairs:
                    self.assertGreaterEqual(ratio(ink, back), limit, (ink, back))

    def test_calibrated_sheets(self):
        for orientation, size in (("portrait", (210, 297)), ("landscape", (297, 210))):
            for mode in ("light", "dark", "light-contrast", "dark-contrast"):
                path = ROOT / "calibrated" / f"{orientation}-{mode}.pdf"
                with self.subTest(path=path):
                    check_calibration(self, path, *size)

    def test_actual_size(self):
        paths = list((ROOT / "a4-landscape").glob("*.pdf"))
        self.assertEqual(len(paths), 12)
        with tempfile.TemporaryDirectory() as output:
            prefix = Path(output) / "proof"
            for path in paths:
                with self.subTest(path=path):
                    subprocess.run(["pdftoppm", "-r", str(DPI), "-singlefile", "-png",
                                    str(path), str(prefix)], check=True)
                    with Image.open(prefix.with_suffix(".png")) as image:
                        self.assertAlmostEqual(image.width / PIXELS_PER_MM, 297, delta=RASTER_TOLERANCE_MM)
                        self.assertAlmostEqual(image.height / PIXELS_PER_MM, 210, delta=RASTER_TOLERANCE_MM)
                        for x in (20, 287):
                            self.assertAlmostEqual(centre(image, x, 100, vertical=True), x, delta=RASTER_TOLERANCE_MM)
                        for y in (10, 200):
                            self.assertAlmostEqual(centre(image, 90, y, vertical=False), y, delta=RASTER_TOLERANCE_MM)
                        if path.stem.startswith("mechanical-example"):
                            width = centre(image, 160, 82, vertical=True) - centre(image, 60, 82, vertical=True)
                            height = centre(image, 90, 126, vertical=False) - centre(image, 90, 66, vertical=False)
                            self.assertAlmostEqual(width, 100, delta=RASTER_TOLERANCE_MM)
                            self.assertAlmostEqual(height, 60, delta=RASTER_TOLERANCE_MM)


if __name__ == "__main__":
    unittest.main()
