"""Check the downloadable identities against the common palette and original outlines."""

import json
from pathlib import Path
import struct
import unittest
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
MARKS = ROOT / "brand/marks"
BRAND = json.loads((ROOT / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))["brand"]
FIELD = BRAND["field"]["$value"]["hex"]
WHITE = BRAND["on-field"]["$value"]["hex"]
LIME = BRAND["highlight"]["$value"]["hex"]
# Main shape, detail and lettering in drawing order.
COMMON_INKS = {
    "on-light": (FIELD, FIELD, FIELD),
    "on-violet": (WHITE, LIME, WHITE),
    "black": ("#000000",) * 3,
    "white": (WHITE,) * 3,
}
INKS = {
    "greluc": {**COMMON_INKS, "on-dark": (LIME, WHITE, WHITE)},
    "LucWerk": {**COMMON_INKS, "on-dark": (WHITE, LIME, WHITE)},
}


def outlines(svg):
    """Compare the geometry independently of foreground colour."""
    return [(part.tag, {k: v for k, v in part.items() if k != "fill"}) for part in svg.iter()]


def png_size(file):
    """Read the dimensions from the PNG header."""
    with file.open("rb") as stream:
        magic, width, height = struct.unpack(">16sII", stream.read(24))
    if magic != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR":
        raise ValueError(f"Expected a PNG header in {file}")
    return width, height


class IdentityTests(unittest.TestCase):
    """Keep the supplied variants usable without installed fonts or a network."""

    def artwork(self, name, filename, inks):
        """Read a self-contained, named SVG with the expected inks."""
        file = MARKS / name.lower() / filename
        svg = ElementTree.parse(file).getroot()
        self.assertEqual(svg.get("role"), "img")
        self.assertEqual(svg.get("aria-label"), name)
        self.assertEqual(svg.findtext("{*}title"), name)
        self.assertEqual(svg.get("viewBox"), f"0 0 {svg.attrib['width']} {svg.attrib['height']}")
        self.assertEqual([e.get("fill") for e in svg.iter() if "fill" in e.attrib], inks)
        for element in svg.iter():
            self.assertIn(element.tag.split("}")[-1], {"svg", "title", "g", "path", "circle"})
        return svg

    def test_components_and_variants(self):
        for name, variants in INKS.items():
            wordmark = self.artwork(name, "wordmark.svg", [FIELD])
            originals = {}
            for variant, (main, detail, lettering) in variants.items():
                with self.subTest(name=name, variant=variant):
                    inks = [main, detail]
                    symbol = self.artwork(name, f"symbol-{variant}.svg", inks)
                    logo = self.artwork(name, f"logo-{variant}.svg", inks + [lettering])
                    for key, svg in (("symbol", symbol), ("logo", logo)):
                        shape = outlines(svg)
                        self.assertEqual(shape, originals.setdefault(key, shape))
                    parts = list(logo.find("{*}g"))
                    self.assertEqual(outlines(parts[-1][0]), outlines(wordmark.find("{*}g")[0]))
                    self.assertEqual([outlines(p) for p in parts[:-1]],
                                     [outlines(p) for p in symbol.find("{*}g")])

    def test_lucwerk_contours(self):
        """Keep L and W separate, with one continuous outline per letter at both sizes."""
        for prefix, size in (("symbol", 112), ("symbol-16", 16)):
            original = None
            for variant, (left, right, _) in INKS["LucWerk"].items():
                with self.subTest(variant=variant, size=size):
                    svg = self.artwork("LucWerk", f"{prefix}-{variant}.svg", [left, right])
                    self.assertEqual(svg.get("viewBox"), f"0 0 {size} {size}")
                    letters = svg.findall(".//{*}path")
                    self.assertEqual(len(letters), 2)
                    for letter in letters:
                        self.assertRegex(letter.attrib["d"], r"^M[\d. HVL]+Z$")
                    if original is None:
                        original = outlines(svg)
                    self.assertEqual(outlines(svg), original)

    def test_raster_exports(self):
        self.assertEqual(png_size(MARKS / "workbench.png"), (1536, 1024))
        for name in INKS:
            folder = MARKS / name.lower()
            self.assertEqual(png_size(folder / "profile.png"), (512, 512))
            for variant in ("on-light", "on-dark", "on-violet"):
                file = folder / f"logo-{variant}.png"
                width, height = png_size(file)
                svg = ElementTree.parse(file.with_suffix(".svg")).getroot()
                self.assertEqual(width, 2000)
                self.assertAlmostEqual(height, width * int(svg.get("height")) / int(svg.get("width")), delta=1)


if __name__ == "__main__":
    unittest.main()
