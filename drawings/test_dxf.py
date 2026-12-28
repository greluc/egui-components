"""Audit the editable drawing files independently against the source scene."""

from io import StringIO
from itertools import combinations
from pathlib import Path
import tempfile
import unittest

import ezdxf
from fontTools.ttLib import TTFont

import dxf
from layouts import sheets
from scene import Box, Circle, INK, Label, Line, ROOT, Sheet

FONTS = ROOT / "crates/flieder-egui/assets/noto-sans"


def bounds(text, font):
    """Measure unkerned glyph ink in model-space millimetres."""
    scale = text.dxf.height / font["OS/2"].sCapHeight
    x, y, _ = text.dxf.insert
    cmap = font.getBestCmap()
    points = []
    for character in text.dxf.text:
        key = cmap[ord(character)]
        glyph = font["glyf"][key]
        if glyph.numberOfContours:
            points.extend([(x + glyph.xMin * scale, y + glyph.yMin * scale),
                           (x + glyph.xMax * scale, y + glyph.yMax * scale)])
        x += font["hmtx"][key][0] * scale
    xs, ys = zip(*points)
    return min(xs), min(ys), max(xs), max(ys)


def overlaps(a, b):
    return min(a[2], b[2]) > max(a[0], b[0]) and min(a[3], b[3]) > max(a[1], b[1])


class Drawings(unittest.TestCase):
    def setUp(self):
        self.fonts = {}
        for file in ("NotoSans-Regular.ttf", "NotoSans-SemiBold.ttf"):
            face = TTFont(FONTS / file)
            self.addCleanup(face.close)
            self.fonts[file] = face

    def test_round_trip(self):
        with tempfile.TemporaryDirectory() as output:
            for sheet in sheets():
                with self.subTest(sheet=sheet.name):
                    path = Path(output) / f"{sheet.name}.dxf"
                    dxf.write(sheet, path)
                    source = path.read_text(encoding="utf-8")
                    drawing = ezdxf.read(StringIO(source))
                    self.check_document(sheet, drawing)
                    self.check_geometry(sheet, drawing)
                    self.check_edit(drawing)
                    size, name = sheet.name.split("-", 1)
                    shipped = ROOT / "drawings" / size / f"{name}.dxf"
                    self.assertEqual(source, shipped.read_text(encoding="utf-8"))

    def check_document(self, sheet, drawing):
        audit = drawing.audit()
        self.assertEqual([], audit.errors)
        self.assertEqual([], audit.fixes)
        self.assertEqual("AC1024", drawing.dxfversion)
        self.assertEqual(4, drawing.header["$INSUNITS"])
        self.assertEqual((sheet.width, sheet.height), drawing.header["$LIMMAX"])
        self.assertEqual((0, 0, 0), drawing.header["$EXTMIN"])
        self.assertEqual((sheet.width, sheet.height, 0), drawing.header["$EXTMAX"])
        layout = drawing.layout()
        self.assertEqual((sheet.width, sheet.height),
                         (layout.dxf.paper_width, layout.dxf.paper_height))
        viewport, = layout.query("VIEWPORT[id>1]")
        self.assertEqual(viewport.dxf.view_height, viewport.dxf.height)
        self.assertEqual(0, drawing.layers.get(viewport.dxf.layer).dxf.plot)
        for layer in {item.layer for item in sheet.items}:
            entry = drawing.layers.get(layer)
            self.assertTrue(entry.is_on() and not entry.is_frozen() and not entry.is_locked())
            self.assertEqual(1, entry.dxf.plot)

    def check_edit(self, drawing):
        reference, = drawing.modelspace().query("INSERT")
        title = reference.get_attrib("Title")
        title.dxf.text = "Prüfmaß Ø 20"
        stream = StringIO()
        drawing.write(stream)
        stream.seek(0)
        edited = ezdxf.read(stream)
        reference, = edited.modelspace().query("INSERT")
        self.assertEqual("Prüfmaß Ø 20", reference.get_attrib_text("Title"))

    def check_appearance(self, mark, data):
        self.assertEqual(mark.layer, data.layer)
        self.assertEqual(0, data.invisible)
        if mark.ink == INK:
            self.assertEqual(7, data.color)
            self.assertFalse(data.hasattr("true_color"))
        else:
            self.assertEqual(int(mark.ink[1:], 16), data.true_color)
        if isinstance(mark, (Line, Circle)):
            self.assertAlmostEqual(mark.stroke, data.lineweight / 100)

    def label_bounds(self, sheet, drawing, mark, entity):
        data = entity.dxf
        self.assertEqual("ATTRIB" if mark.field else "TEXT", entity.dxftype())
        self.assertEqual((mark.x, sheet.height - mark.y, 0), data.insert)
        self.assertEqual(mark.text, data.text)
        name = drawing.styles.get(data.style).dxf.font
        self.assertEqual("NotoSans-SemiBold.ttf" if mark.bold else "NotoSans-Regular.ttf", name)
        font = self.fonts[name]
        cap_height = font["OS/2"].sCapHeight / font["head"].unitsPerEm
        self.assertAlmostEqual(mark.size * cap_height, data.height)
        return bounds(entity, font)

    def check_geometry(self, sheet, drawing):
        model = drawing.modelspace()
        reference, = model.query("INSERT")
        self.assertEqual((0, 0, 0), reference.dxf.insert)
        fields = {entity.dxf.tag: entity for entity in reference.attribs}
        expected = [item.field for item in sheet.items if isinstance(item, Label) and item.field]
        self.assertCountEqual(expected, fields)
        self.assertCountEqual(expected, [entity.dxf.tag for entity in reference.block().attdefs()])
        self.assertEqual(len(expected), len(reference.attribs))
        ordinary = iter(entity for entity in model if entity.dxftype() != "INSERT")
        boxes = []
        rules = []
        for mark in sheet.items:
            if isinstance(mark, Label) and mark.field:
                entity = fields[mark.field]
                self.assertEqual("ATTRIB", entity.dxftype())
                self.assertFalse(entity.is_invisible or entity.is_const)
            else:
                entity = next(ordinary)
            data = entity.dxf
            self.check_appearance(mark, data)
            if isinstance(mark, Line):
                self.assertEqual("LINE", entity.dxftype())
                self.assertEqual((mark.x1, sheet.height - mark.y1, 0), data.start)
                self.assertEqual((mark.x2, sheet.height - mark.y2, 0), data.end)
                if data.start.x == data.end.x or data.start.y == data.end.y:
                    inset = mark.stroke / 2
                    low = min(data.start.x, data.end.x), min(data.start.y, data.end.y)
                    high = max(data.start.x, data.end.x), max(data.start.y, data.end.y)
                    rules.append((low[0] - inset, low[1] - inset, high[0] + inset, high[1] + inset))
            elif isinstance(mark, Circle):
                self.assertEqual("CIRCLE", entity.dxftype())
                self.assertEqual((mark.cx, sheet.height - mark.cy, 0), data.center)
                self.assertEqual(mark.r, data.radius)
            elif isinstance(mark, Box):
                self.assertEqual("SOLID", entity.dxftype())
                top = sheet.height - mark.y
                self.assertEqual([(mark.x, top, 0), (mark.x + mark.width, top, 0),
                                  (mark.x + mark.width, top - mark.height, 0),
                                  (mark.x, top - mark.height, 0)], entity.vertices())
            elif isinstance(mark, Label):
                boxes.append((mark.text, self.label_bounds(sheet, drawing, mark, entity)))
        self.assertIsNone(next(ordinary, None))
        for text, box in boxes:
            self.assertTrue(0 <= box[0] < box[2] <= sheet.width, text)
            self.assertTrue(0 <= box[1] < box[3] <= sheet.height, text)
            for rule in rules:
                self.assertFalse(overlaps(box, rule), (text, box, rule))
        for (text, box), (other, second) in combinations(boxes, 2):
            self.assertFalse(overlaps(box, second), (text, other))

    def test_duplicate_field_rejected_before_writing(self):
        sheet = Sheet("duplicate", 210, 297)
        sheet.label("FIELDS", 20, 20, "One", key="Title")
        sheet.label("FIELDS", 20, 30, "Two", key="title")
        with tempfile.TemporaryDirectory() as output:
            path = Path(output) / "duplicate.dxf"
            with self.assertRaises(ValueError):
                dxf.write(sheet, path)
            self.assertFalse(path.exists())


if __name__ == "__main__":
    unittest.main()
