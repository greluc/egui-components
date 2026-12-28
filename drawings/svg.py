"""Layered SVG with TechDraw text attributes and no placement transforms."""

from xml.etree import ElementTree as ET

from scene import Box, Circle, Label, Line

FREECAD = "http://www.freecad.org/wiki/index.php?title=Svg_Namespace"
INKSCAPE = "http://www.inkscape.org/namespaces/inkscape"
SVG = "http://www.w3.org/2000/svg"


def draw(group, item):
    match item:
        case Line():
            element = ET.SubElement(group, "line", x1=str(item.x1), y1=str(item.y1),
                                    x2=str(item.x2), y2=str(item.y2))
        case Circle():
            element = ET.SubElement(group, "circle", cx=str(item.cx), cy=str(item.cy), r=str(item.r))
        case Box():
            ET.SubElement(group, "rect", x=str(item.x), y=str(item.y), width=str(item.width),
                          height=str(item.height), fill=item.ink)
            return
        case Label():
            element = ET.SubElement(group, "text", x=str(item.x), y=str(item.y), fill=item.ink)
            element.set("font-family", "Noto Sans")
            element.set("font-size", str(item.size))
            element.set("font-weight", "600" if item.bold else "400")
            if item.field:
                element.set("freecad:editable", item.field)
            ET.SubElement(element, "tspan").text = item.text
            return
        case _:
            raise TypeError(item)
    element.set("fill", "none")
    element.set("stroke", item.ink)
    element.set("stroke-width", str(item.stroke))


def write(page, path):
    root = ET.Element("svg", {
        "xmlns": SVG, "xmlns:freecad": FREECAD, "xmlns:inkscape": INKSCAPE,
        "version": "1.1", "width": f"{page.width}mm", "height": f"{page.height}mm",
        "viewBox": f"0 0 {page.width} {page.height}", "xml:lang": "en-GB",
    })
    ET.SubElement(root, "title").text = page.name.replace("-", " ").capitalize()
    ET.SubElement(root, "desc").text = page.description
    layers = dict.fromkeys(item.layer for item in page.items)
    for layer in sorted(layers, key=lambda name: name != "BRAND"):
        group = ET.SubElement(root, "g", {
            "id": layer, "inkscape:label": layer, "inkscape:groupmode": "layer",
        })
        for item in page.items:
            if item.layer == layer:
                draw(group, item)
    path.write_bytes(ET.tostring(root, encoding="utf-8", xml_declaration=True))
