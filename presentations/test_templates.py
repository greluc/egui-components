"""Check the editability and structure of the published templates."""

import json
import unittest
from itertools import combinations, product
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_STORED, ZipFile

ROOT = Path(__file__).resolve().parent
MODES = ("dark", "light", "dark-contrast", "light-contrast")
LAYOUTS = ("title", "chapter", "text", "compare", "image", "data", "code", "closing")


def content(section):
    """Read both HTML and XML text runs."""
    return "".join(section.itertext()).strip()


class Templates(unittest.TestCase):
    """Check all four modes against the same source example."""

    def setUp(self):
        self.html = ET.parse(ROOT / "index.html")
        self.sections = self.html.findall("body/main/section")

    def test_default(self):
        self.assertEqual(self.html.getroot().get("data-print"), "dark")
        self.assertEqual(self.html.find(".//select[@id='mode']/option").get("value"), "system")
        self.assertEqual(self.html.find(".//img").get("src"), "review-dark.png")

    def test_browser(self):
        self.assertEqual(tuple(s.get("id") for s in self.sections), LAYOUTS)
        self.assertEqual(len(set(map(content, self.html.findall("body/main/section/h2")))), 7)
        self.assertEqual(len(self.html.findall("body/main/section/h1")), 1)
        self.assertTrue(self.html.findall(".//*[@lang='de-DE']"))
        self.assertTrue(self.html.find(".//img").get("alt"))
        self.assertEqual(len(self.html.findall(".//th[@scope='col']")), 3)
        for link in self.html.findall(".//*[@src]"):
            self.assertTrue((ROOT / link.get("src")).is_file())

    def test_action_size_uses_the_shared_policy(self):
        code = content(self.html.find(".//code"))
        css = (ROOT.parent / "web/flieder.css").read_text(encoding="utf-8")
        for axis in ("inline", "block"):
            rule = f"min-{axis}-size: var(--action);"
            self.assertIn(rule, code)
            self.assertIn(rule, css)

    def test_portable(self):
        from web.offline import export

        html = export(ROOT / "index.html")
        self.assertTrue(html == (ROOT / "standalone.html").read_text(encoding="utf-8"),
                        "Regenerate standalone.html with web/offline.py")
        self.assertIn("SIL OPEN FONT LICENSE", html)
        self.assertEqual(html.count("data:font/ttf;base64,"), 2)
        self.assertEqual(html.count("data:image/png;base64,"), 4)
        self.assertNotIn("<link ", html)
        self.assertNotIn("slides.js", html)
        adapter = (ROOT.parent / "web/input.js").read_text(encoding="utf-8")
        self.assertTrue("WebAssembly" in adapter, "The browser adapter must include the Wasm loader")
        self.assertEqual(html.count(adapter), 1, "Embed the input adapter once")
        self.assertLess(html.index("function fliederInput("), html.index("fliederInput(navigation)"))
        self.assertNotIn("../", html)

    def test_native_frames_do_not_overlap(self):
        for section in self.sections:
            frames = [tuple(map(int, el.get("data-box").split())) for el in section]
            for (x, y, w, h), (u, v, a, b) in combinations(frames, 2):
                self.assertTrue(x + w <= u or u + a <= x or y + h <= v or v + b <= y, section.get("id"))

    def test_values_match_tokens(self):
        tokens = json.loads((ROOT.parent / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))
        rows = self.html.findall(".//tbody/tr")
        for row, name in zip(rows, ("compact", "comfortable", "touch"), strict=True):
            self.assertEqual(content(row.find("th")), name.title())
            size = tokens["target"][name]["$value"]["value"]
            gap = tokens["gap"][name]["$value"]["value"]
            self.assertEqual(list(map(content, row.findall("td"))), [f"{size} × {size}", str(gap)])

    def test_theme_colours(self):
        tokens = json.loads((ROOT.parent / "tokens/flieder.tokens.json").read_text(encoding="utf-8"))
        brand = tokens["brand"]
        for mode, suffix in product(MODES, ("potx", "pptx")):
            path = ROOT / f"flieder-{mode}.{suffix}"
            with self.subTest(file=path.name), ZipFile(path) as package:
                theme = ET.fromstring(package.read("ppt/theme/theme1.xml"))
                palette = tokens["modes"][mode]
                roles = {"lt1": palette["canvas"], "dk1": palette["text"],
                         "accent1": palette["accent"], "accent2": brand["field"],
                         "accent3": brand["highlight"], "hlink": palette["accent"]}
                for key, role in roles.items():
                    colour = theme.find(f".//{{*}}{key}/{{*}}srgbClr")
                    self.assertEqual(colour.get("val"), role["$value"]["hex"].removeprefix("#"), key)

    def test_powerpoint(self):
        for mode, suffix in product(MODES, ("potx", "pptx")):
            path = ROOT / f"flieder-{mode}.{suffix}"
            with self.subTest(file=path.name), ZipFile(path) as package:
                kind = "template" if suffix == "potx" else "presentation"
                self.assertIn(f"presentationml.{kind}.main+xml".encode(), package.read("[Content_Types].xml"))
                self.assertEqual(package.read("ppt/media/review.png"), (ROOT / f"review-{mode}.png").read_bytes())
                master = ET.fromstring(package.read("ppt/slideMasters/slideMaster1.xml"))
                self.assertEqual(len(master.findall(".//{*}sldLayoutId")), len(LAYOUTS))
                for number, section in enumerate(self.sections, 1):
                    layout = ET.fromstring(package.read(f"ppt/slideLayouts/slideLayout{number}.xml"))
                    slide = ET.fromstring(package.read(f"ppt/slides/slide{number}.xml"))
                    self.assertIsNotNone(layout.find(".//{*}ph[@type='title']"))
                    self.assertEqual(len(layout.findall(".//{*}ph")), len(slide.findall(".//{*}ph")))
                    self.assertIn(content(section.find("*")), content(slide))
                    if section.get("id") == "image":
                        self.assertTrue(slide.find(".//{*}pic//{*}cNvPr").get("descr"))
                    if section.get("id") == "data":
                        self.assertEqual(len(slide.findall(".//{*}tbl/{*}tr")), 4)

    def test_impress(self):
        for mode, suffix in product(MODES, ("otp", "odp")):
            path = ROOT / f"flieder-{mode}.{suffix}"
            with self.subTest(file=path.name), ZipFile(path) as package:
                self.assertEqual(package.namelist()[0], "mimetype")
                self.assertEqual(package.getinfo("mimetype").compress_type, ZIP_STORED)
                mime = b"application/vnd.oasis.opendocument.presentation"
                self.assertEqual(package.read("mimetype"), mime + b"-template" if suffix == "otp" else mime)
                self.assertEqual(package.read("Pictures/review.png"), (ROOT / f"review-{mode}.png").read_bytes())
                styles = ET.fromstring(package.read("styles.xml"))
                self.assertEqual(len(styles.findall(".//{*}presentation-page-layout")), len(LAYOUTS))
                masters = styles.findall(".//{*}master-page")
                self.assertEqual(len(masters), 2)
                for master in masters:
                    self.assertEqual(len(master.findall("{*}frame")), 2)
                slides = ET.fromstring(package.read("content.xml"))
                pages = slides.findall(".//{*}presentation/{*}page")
                for page, section in zip(pages, self.sections, strict=True):
                    self.assertIn(content(section.find("*")), content(page))
                self.assertTrue(slides.find(".//{*}desc").text)
                self.assertEqual(len(slides.findall(".//{*}table-row")), 4)


if __name__ == "__main__":
    unittest.main()
