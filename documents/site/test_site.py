"""Check publication structure and consistency with the editable sources."""

import unittest
from itertools import product
from pathlib import Path

from lxml import etree

from web.offline import export

from ..model import FAMILIES, LANDSCAPE, PORTRAIT, Paragraph, Table, read

HERE = Path(__file__).parent
DB = {"d": "http://docbook.org/ns/docbook"}


class Publications(unittest.TestCase):
    """Cover both the example and blank article for every document family."""

    def test_print_spacing(self):
        for page in (PORTRAIT, LANDSCAPE):
            for name, pair in {
                "Title": (0, 14), "TOCHeading": (24, 14), "Heading1": (24, 14),
                "Heading2": (20, 12), "Heading3": (16, 10),
                **{f"Heading{i}": (14, 10) for i in range(4, 7)},
            }.items():
                with self.subTest(page=page.orientation, style=name):
                    style = page.styles[name]
                    self.assertTrue(style.keep_next)
                    self.assertEqual((style.before, style.after), pair)

    def test_portable(self):
        adapter = (HERE.parents[1] / "web/input.js").read_text(encoding="utf-8")
        self.assertTrue("WebAssembly" in adapter, "The browser adapter must include the Wasm loader")
        for source in HERE.glob("*.html"):
            with self.subTest(article=source.name):
                embedded = export(source)
                self.assertEqual(embedded.count("data:font/ttf;base64,"), 2)
                self.assertNotIn("<link ", embedded)
                self.assertNotIn("publication.js", embedded)
                self.assertNotIn('src="../../web/input.js"', embedded)
                self.assertEqual(embedded.count(adapter), 1, "Embed the input adapter once")
                self.assertLess(embedded.index("function fliederInput("), embedded.index("fliederInput(document.body)"))
                self.assertIn("SIL OPEN FONT LICENSE", embedded)

    def test_nested_headings(self):
        article = etree.parse(str(HERE / "guide-example.xml"))
        parent = article.xpath("//d:section", namespaces=DB)[0]
        for level in range(3, 8):
            parent = etree.SubElement(parent, etree.QName(DB["d"], "section"))
            parent.set("{http://www.w3.org/XML/1998/namespace}id", f"nested-{level}")
            etree.SubElement(parent, etree.QName(DB["d"], "title")).text = f"Heading {level}"
        render = etree.XSLT(etree.parse(str(HERE / "article.xsl")), access_control=etree.XSLTAccessControl.DENY_ALL)
        html = render(article)
        self.assertEqual(html.xpath("//div[@role='heading' and @aria-level='7']/text()"), ["Heading 7"])
        self.assertEqual(html.xpath("//nav//a[@href='#nested-7']/text()"), ["Heading 7"])
        for level in range(3, 7):
            name = f"Heading {level}"
            self.assertEqual(html.xpath(f"//h{level}[@id='nested-{level}']/text()"), [name])
            self.assertEqual(html.xpath(f"//nav//a[@href='#nested-{level}']/text()"), [name])

    def test_structure(self):
        for family, template in product(FAMILIES, (False, True)):
            stem = family + ("-template" if template else "-example")
            with self.subTest(article=stem):
                doc = etree.parse(str(HERE / (stem + ".xml")))
                html = etree.parse(str(HERE / (stem + ".html")), etree.HTMLParser(encoding="utf-8"))
                self.assertEqual(doc.getroot().tag, "{" + DB["d"] + "}article")
                self.assertEqual(doc.getroot().attrib["version"], "5.2")
                self.assertEqual(html.getroot().attrib["lang"], "en-GB")
                self.assertEqual(html.getroot().get("data-print"), "dark")
                self.assertEqual(html.xpath("//select[@id='mode']/option[1]/@value"), ["system"])
                self.assertEqual(html.xpath("//label/select[@id='paper']/option/@value"),
                                 ["portrait", "landscape"])
                self.assertEqual(html.xpath("//h1/text()"), doc.xpath("/d:article/d:info/d:title/text()", namespaces=DB))
                self.assertEqual(html.xpath("//nav/strong/text()"), ["On this page"])
                self.assertEqual(len(html.xpath("//th[@scope='col']")), 3)
                self.assertEqual(len(doc.xpath("//d:step", namespaces=DB)), 4 if family == "guide" else 0)
                self.assertEqual(len(html.xpath("//main//ol/li")), 4 if family == "guide" else 0)
                targets = html.xpath("//nav//a/@href")
                self.assertEqual(len(targets), len(doc.xpath("//d:section", namespaces=DB)))
                for ref in html.xpath("//a/@href"):
                    self.assertTrue(ref.startswith("#"))
                    self.assertEqual(len(html.xpath("//*[@id=$ref]", ref=ref[1:])), 1)
                for ref in html.xpath("//link/@href | //script/@src"):
                    self.assertTrue((HERE / ref).is_file())
                source = read(family, template)
                for block in source.blocks:
                    if isinstance(block, Table):
                        self.assertEqual(len(html.xpath("//table//tr")), len(block.rows))
                        numbers = html.xpath("//tr/*[@class='numeric']/text()")
                        expected = [row[1] for row in block.rows] if family == "report" else []
                        self.assertEqual(numbers, expected)
                    if isinstance(block, Paragraph):
                        self.assertIn(block.text, doc.xpath("//text()"))
                        self.assertIn(block.text, html.xpath("//text()"))


if __name__ == "__main__":
    unittest.main()
