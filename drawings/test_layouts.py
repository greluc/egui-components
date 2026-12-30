"""Verify the public drawing generator and supported paper formats."""

from itertools import product
from pathlib import Path
import tempfile
import unittest
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from pypdf import PdfReader
from reportlab.lib.units import mm

import build
import calibrated
from scene import Sheet


class Layouts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        output = tempfile.TemporaryDirectory()
        cls.addClassCleanup(output.cleanup)
        cls.root = Path(output.name)
        build.build(cls.root)

    def test_calibrated_title_must_fit_beside_the_scale(self):
        for size in ((210, 297), (297, 210)):
            sheet = Sheet(Path("test"), *size)
            with self.assertRaisesRegex(ValueError, "shorter single-line"):
                calibrated.heading(sheet, "Very long title " * 12)
            self.assertFalse(sheet.items)

    def test_build_produces_the_whole_drawing_library(self):
        sizes = {"a4": (210, 297), "a4-landscape": (297, 210), "a3": (420, 297)}
        kinds = ("mechanical", "circuit", "connectors")
        self.assertEqual(set(sizes), {child.name for child in self.root.iterdir()})
        for folder, dimensions in sizes.items():
            for kind, variant in product(kinds, ("", "-example")):
                stem = self.root / folder / (kind + variant)
                with self.subTest(sheet=stem):
                    native = ".odg" if variant else ".otg"
                    for suffix in (".svg", ".dxf", native):
                        self.assertTrue(stem.with_suffix(suffix).is_file(), suffix)
                    for suffix in ("-light.pdf", ".pdf"):
                        pdf = PdfReader(stem.with_name(stem.name + suffix))
                        page, = pdf.pages
                        self.assertEqual(page.rotation, 0)
                        for box in (page.mediabox, page.cropbox, page.trimbox):
                            self.assertAlmostEqual(float(box.width) / mm, dimensions[0], places=2)
                            self.assertAlmostEqual(float(box.height) / mm, dimensions[1], places=2)

    def test_landscape_content_clears_the_binding_and_issue_block(self):
        for path in (self.root / "a4-landscape").glob("*.svg"):
            with self.subTest(sheet=path.name):
                root = ET.parse(path).getroot()
                self.assertEqual(("297mm", "210mm"), (root.get("width"), root.get("height")))
                self.assertFalse(root.findall(".//*[@transform]"))
                frame = root.find("{*}g[@id='FRAME']")
                outline = [tuple(float(line.get(key)) for key in ("x1", "y1", "x2", "y2"))
                           for line in frame.findall("{*}line")]
                self.assertEqual(outline[:4], [(20, 10, 287, 10), (287, 10, 287, 200),
                                               (287, 200, 20, 200), (20, 200, 20, 10)])
                self.assertEqual(outline[-4:], [(107, 155, 287, 155), (287, 155, 287, 200),
                                                (287, 200, 107, 200), (107, 200, 107, 155)])
                for layer in root.findall("{*}g"):
                    if layer.get("id") in {"FRAME", "BRAND", "FIELDS"}:
                        continue
                    for mark in layer:
                        for key in ("y", "y1", "y2", "cy"):
                            if key in mark.attrib:
                                self.assertTrue(30 < float(mark.get(key)) < 155, mark.attrib)

    def test_landscape_description_and_print_defaults(self):
        for path in (self.root / "a4-landscape").glob("*.svg"):
            with self.subTest(sheet=path.name):
                root = ET.parse(path).getroot()
                description = root.findtext("{*}desc")
                self.assertIn("A4 landscape", description)
                self.assertIn("revision", description)
                example = path.stem.endswith("-example")
                with ZipFile(path.with_suffix(".odg" if example else ".otg")) as package:
                    drawing = ET.fromstring(package.read("content.xml"))
                    self.assertEqual(drawing.findtext(".//{*}page/{*}desc"), description)
                for suffix in (".pdf", "-light.pdf"):
                    pdf = PdfReader(path.with_name(path.stem + suffix))
                    self.assertEqual(description, pdf.metadata.subject)
                    prefs = pdf.trailer["/Root"]["/ViewerPreferences"]
                    self.assertEqual(prefs["/PrintScaling"], "/None")
                    fonts = pdf.pages[0]["/Resources"]["/Font"]
                    for font in fonts.values():
                        face = font.get_object()
                        self.assertIn("NotoSans", face["/BaseFont"])
                        self.assertTrue(face["/FontDescriptor"]["/FontFile2"].get_data())
                        self.assertTrue(face["/ToUnicode"].get_data())

    def test_examples_retain_the_view_dimensions_and_connection_identifiers(self):
        examples = self.root / "a4-landscape"
        plate = ET.parse(examples / "mechanical-example.svg")
        outline = plate.find("{*}g[@id='OUTLINE']")
        circle = outline.find("{*}circle")
        x, y = float(circle.get("cx")), float(circle.get("cy"))
        self.assertEqual(float(circle.get("r")), 10)
        corners = [(float(mark.get("x1")) - x, float(mark.get("y1")) - y)
                   for mark in outline.findall("{*}line")]
        self.assertEqual(corners, [(-50, -30), (50, -30), (50, 30), (-50, 30)])
        text = self.text(examples / "mechanical-example.pdf")
        self.assertIn("Front view 100 60 Ø 20", text)
        self.assertIn("DEMO-M01 Revision A", text)
        self.assertIn("Scale 1:1 Units mm", text)
        circuit = self.text(examples / "circuit-example.pdf")
        self.assertIn("DEMO-E01 Revision A", circuit)
        self.assertIn("Scale NTS Units N/A", circuit)
        self.assertIn("J1.1 J2.1 S1 Path A J1.2 J2.2 Path B J1.3 J2.3 Path C", circuit)
        schedule = self.text(examples / "connectors-example.pdf")
        self.assertIn("DEMO-E02 Revision A", schedule)
        self.assertIn("Scale NTS Units N/A", schedule)
        self.assertIn("the key at the top. J1 1 2 3 J2 1 2 3", schedule)
        self.assertIn("Path From To Via A J1.1 J2.1 S1, open B J1.2 J2.2 Direct C J1.3 J2.3 Direct", schedule)

    @staticmethod
    def text(path):
        return " ".join(PdfReader(path).pages[0].extract_text().split())


if __name__ == "__main__":
    unittest.main()
