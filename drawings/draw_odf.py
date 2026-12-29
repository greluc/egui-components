"""OpenDocument Graphics with native paths, text frames and named layers."""

from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile, ZipInfo

import paper
from scene import Box, Circle, Label, Line

BASE = "urn:oasis:names:tc:opendocument:xmlns:"
NS = {name: BASE + name + ":1.0" for name in ("office", "style", "text", "manifest")}
NS.update(draw=BASE+"drawing:1.0", fo=BASE+"xsl-fo-compatible:1.0", svg=BASE+"svg-compatible:1.0")
MIME = "application/vnd.oasis.opendocument.graphics"
VERSION = "1.3"


def document(kind):
    return ET.Element("office:document-" + kind, {
        **{"xmlns:" + k: v for k, v in NS.items() if k != "manifest"}, "office:version": VERSION,
    })


def mm(value):
    return f"{value:.4f}mm"


def styles(page):
    doc = document("styles")
    ET.SubElement(doc, "office:styles")
    auto = ET.SubElement(doc, "office:automatic-styles")
    layout = ET.SubElement(auto, "style:page-layout", {"style:name": "Sheet"})
    ET.SubElement(layout, "style:page-layout-properties", {
        "fo:page-width": mm(page.width), "fo:page-height": mm(page.height),
        "style:print-orientation": "portrait" if page.width < page.height else "landscape",
        "fo:margin": "0mm",
    })
    master = ET.SubElement(doc, "office:master-styles")
    layers = ET.SubElement(master, "draw:layer-set")
    for layer in dict.fromkeys(mark.layer for mark in page.items):
        ET.SubElement(layers, "draw:layer", {"draw:name": layer})
    ET.SubElement(master, "style:master-page", {
        "style:name": "Drawing", "style:page-layout-name": "Sheet",
    })
    return doc


def style(auto, item, name):
    node = ET.SubElement(auto, "style:style", {"style:name": name, "style:family": "graphic"})
    props = {"draw:fill": "none", "draw:stroke": "none"}
    if isinstance(item, (Circle, Line)):
        props.update({"draw:stroke": "solid", "svg:stroke-width": mm(item.stroke),
                      "svg:stroke-color": item.ink})
    if isinstance(item, Box):
        props.update({"draw:fill": "solid", "draw:fill-color": item.ink})
    if isinstance(item, Label):
        props.update({"fo:padding-" + side: "0mm" for side in ("left", "right", "top", "bottom")})
        props.update({"draw:textarea-vertical-align": "middle",
                      "draw:auto-grow-height": "false", "fo:wrap-option": "no-wrap"})
    ET.SubElement(node, "style:graphic-properties", props)
    if isinstance(item, Label):
        text = ET.SubElement(auto, "style:style", {"style:name": "t"+name, "style:family": "text"})
        ET.SubElement(text, "style:text-properties", {
            "fo:font-family": "Noto Sans SemiBold" if item.bold else "Noto Sans",
            "fo:font-size": f"{item.size*72/25.4:.4f}pt", "fo:color": item.ink,
        })


def position(x, y, w, h):
    return {"svg:x": mm(x), "svg:y": mm(y), "svg:width": mm(w), "svg:height": mm(h)}


def shape(sheet, item, name):
    attrs = {"draw:layer": item.layer, "draw:style-name": name}
    match item:
        case Line():
            attrs.update({"svg:x1": mm(item.x1), "svg:y1": mm(item.y1),
                          "svg:x2": mm(item.x2), "svg:y2": mm(item.y2)})
            ET.SubElement(sheet, "draw:line", attrs)
        case Circle():
            attrs.update(position(item.cx-item.r, item.cy-item.r, item.r*2, item.r*2))
            ET.SubElement(sheet, "draw:ellipse", attrs)
        case Box():
            attrs.update(position(item.x, item.y, item.width, item.height))
            ET.SubElement(sheet, "draw:rect", attrs)
        case Label():
            if item.field:
                attrs["draw:name"] = item.field
            attrs.update(position(item.x, item.y-item.size*1.1, paper.width(item)+5, item.size*1.5))
            frame = ET.SubElement(sheet, "draw:frame", attrs)
            paragraph = ET.SubElement(ET.SubElement(frame, "draw:text-box"), "text:p")
            ET.SubElement(paragraph, "text:span", {"text:style-name": "t"+name}).text = item.text
        case _:
            raise TypeError(item)


def content(page):
    doc = document("content")
    auto = ET.SubElement(doc, "office:automatic-styles")
    drawing = ET.SubElement(ET.SubElement(doc, "office:body"), "office:drawing")
    sheet = ET.SubElement(drawing, "draw:page", {
        "draw:name": page.name, "draw:master-page-name": "Drawing",
    })
    if page.a4_landscape:
        ET.SubElement(sheet, "svg:title").text = page.name.replace("-", " ").capitalize()
        ET.SubElement(sheet, "svg:desc").text = page.description
    names = {}
    for item in page.items:
        key = (item.ink, type(item), getattr(item, "stroke", None),
               getattr(item, "size", None), getattr(item, "bold", None))
        if key not in names:
            names[key] = "g" + str(len(names))
            style(auto, item, names[key])
        shape(sheet, item, names[key])
    return doc


def write(page, path):
    mime = MIME + ("-template" if path.suffix == ".otg" else "")
    manifest = ET.Element("manifest:manifest", {
        "xmlns:manifest": NS["manifest"], "manifest:version": VERSION,
    })
    files = {"styles.xml": styles(page), "content.xml": content(page)}
    for entry in ["/", *files]:
        ET.SubElement(manifest, "manifest:file-entry", {
            "manifest:full-path": entry, "manifest:media-type": mime if entry == "/" else "text/xml",
        })
    files["META-INF/manifest.xml"] = manifest
    with ZipFile(path, "w") as archive:
        archive.writestr(ZipInfo("mimetype"), mime, compress_type=ZIP_STORED)
        for key, element in files.items():
            xml = ET.tostring(element, encoding="utf-8", xml_declaration=True)
            archive.writestr(ZipInfo(key), xml, compress_type=ZIP_DEFLATED)
