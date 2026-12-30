"""WordprocessingML templates and examples with native styles, tables and fields."""

from model import PORTRAIT, SIDE_MM, STYLES, TABLE, Table
from pack import add, root
from theme import theme

OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PACKAGE = "http://schemas.openxmlformats.org/package/2006"
WORD = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
SPACES = {"w": WORD, "r": OFFICE}
CONTENT = "application/vnd.openxmlformats-officedocument."
NAMES = {f"Heading{i}": f"heading {i}" for i in range(1, 7)}
NAMES.update(TOCHeading="TOC Heading", Footer="footer")


def w(parent, tag, **attrs):
    """Add an element and attributes in the Word namespace."""
    return add(parent, "w:" + tag, **{"w:" + key: value for key, value in attrs.items()})


def twips(mm):
    """Map physical lengths to twentieths of a point."""
    return round(mm * 1440 / 25.4)


def styles(palette, page):
    """Set named styles, automatic outline levels and the right edge tab stop."""
    sheet = root("w:styles", SPACES)
    for name, style in page.styles.items():
        default = {"default": 1} if name == "Normal" else {}
        entry = w(sheet, "style", type="paragraph", styleId=name, **default)
        w(entry, "name", val=NAMES.get(name, name))
        if name != "Normal":
            w(entry, "basedOn", val="Normal")
        w(entry, "next", val="Normal")
        w(entry, "qFormat")
        para = w(entry, "pPr")
        if style.keep_next:
            w(para, "keepNext")
        w(para, "widowControl")
        if name in ("Sender", "Footer"):
            w(w(para, "tabs"), "tab", val="right", pos=twips(page.text_mm))
        w(para, "spacing", before=style.before * 20, after=style.after * 20,
          line=style.leading * 20, lineRule="atLeast")
        if style.level:
            w(para, "outlineLvl", val=style.level - 1)
        run = w(entry, "rPr")
        w(run, "rFonts", ascii=style.face, hAnsi=style.face, cs=style.face)
        w(run, "color", val=palette[style.ink][1:])
        w(run, "sz", val=style.size * 2)
        w(run, "szCs", val=style.size * 2)
        w(run, "lang", val="en-GB")
    for name in ("Hyperlink", "FollowedHyperlink"):
        entry = w(sheet, "style", type="character", styleId=name)
        w(entry, "name", val=name)
        run = w(entry, "rPr")
        w(run, "color", val=palette["document-link"][1:])
        w(run, "u", val="single")
    return sheet


def numbering():
    """Use a decimal list with a hanging indent for the procedure."""
    numbers = root("w:numbering", SPACES)
    definition = w(numbers, "abstractNum", abstractNumId=0)
    w(definition, "multiLevelType", val="singleLevel")
    level = w(definition, "lvl", ilvl=0)
    w(level, "start", val=1)
    w(level, "numFmt", val="decimal")
    w(level, "lvlText", val="%1.")
    w(level, "lvlJc", val="left")
    para = w(level, "pPr")
    w(w(para, "tabs"), "tab", val="num", pos=440)
    w(para, "ind", left=440, hanging=440)
    w(w(numbers, "num", numId=1), "abstractNumId", val=0)
    return numbers


def paragraph(parent, style, text, alignment=None, *, new_page=False):
    """Write an editable paragraph and optional list reference."""
    node = w(parent, "p")
    props = w(node, "pPr")
    w(props, "pStyle", val=style)
    if new_page:
        w(props, "pageBreakBefore")
        w(props, "spacing", before=0, after=STYLES[style].after * 20)
    if style == "Step":
        numbering_ref = w(props, "numPr")
        w(numbering_ref, "ilvl", val=0)
        w(numbering_ref, "numId", val=1)
    if alignment:
        w(props, "jc", val=alignment)
    w(w(node, "r"), "t").text = text
    return node


def table(parent, block, palette, page):
    """Build a native table whose first row repeats after a page break."""
    grid = w(parent, "tbl")
    props = w(grid, "tblPr")
    w(props, "tblW", type="dxa", w=twips(page.text_mm))
    w(props, "tblLayout", type="fixed")
    padding = w(props, "tblCellMar")
    for side in ("top", "left", "bottom", "right"):
        points = TABLE["paddingX" if side in ("left", "right") else "paddingY"]
        w(padding, side, type="dxa", w=round(points * 20))
    columns = w(grid, "tblGrid")
    for mm in page.columns_mm:
        w(columns, "gridCol", w=twips(mm))
    for index, values in enumerate(block.rows):
        row = w(grid, "tr")
        row_properties = w(row, "trPr")
        w(row_properties, "cantSplit")
        fill = "paper" if index % 2 else "stripe"
        if not index:
            w(row_properties, "tblHeader")
            fill = TABLE["header"]
        for mm, text, numeric in zip(page.columns_mm, values, block.numeric, strict=True):
            cell = w(row, "tc")
            properties = w(cell, "tcPr")
            w(properties, "tcW", type="dxa", w=twips(mm))
            if index > 1:
                borders = w(properties, "tcBorders")
                # Word measures line widths in eighths of a point.
                w(borders, "top", val="single", sz=round(TABLE["rule"] * 8),
                  color=palette[TABLE["divider"]][1:])
            w(properties, "shd", val="clear", fill=palette[fill][1:])
            w(properties, "vAlign", val="center")
            paragraph(cell, "BodyCell" if index else "HeaderCell", text,
                      "right" if numeric else "left")


def body(document, palette, page):
    """Set the A4 page and one reading order, independent of the application window."""
    part = root("w:document", SPACES)
    w(part, "background", color=palette["paper"][1:])
    main = w(part, "body")
    first = paragraph(main, "Sender", "greluc")
    w(w(first, "r"), "tab")
    w(w(first, "r"), "t").text = document.date
    for sheet, blocks in enumerate(document.sheets(page.landscape)):
        for index, block in enumerate(blocks):
            if isinstance(block, Table):
                table(main, block, palette, page)
            else:
                paragraph(main, block.role, block.text, new_page=sheet > 0 and index == 0)
    section = w(main, "sectPr")
    add(section, "w:footerReference", **{"w:type": "default", "r:id": "footer1"})
    direction = {"orient": page.orientation} if page.landscape else {}
    w(section, "pgSz", h=twips(page.height_mm), w=twips(page.width_mm), **direction)
    margin = twips(SIDE_MM)
    w(section, "pgMar", top=twips(page.top_mm), right=margin, bottom=margin, left=margin,
      header=twips(10), footer=twips(10), gutter=0)
    return part


def footer(document):
    """Keep the revision and current page aligned on opposite edges."""
    part = root("w:ftr", SPACES)
    node = paragraph(part, "Footer", document.footer)
    w(w(node, "r"), "tab")
    label = w(w(node, "r"), "t")
    label.set("{http://www.w3.org/XML/1998/namespace}space", "preserve")
    label.text = "Page "
    w(w(w(node, "fldSimple", instr="PAGE"), "r"), "t").text = "1"
    return part


def parts(document, palette, template, page=PORTRAIT):
    """Assemble a macro-free Word file with the correct template or document main part."""
    kind = "template" if template else "document"
    types = root(":Types", {None: PACKAGE + "/content-types"})
    add(types, ":Default", Extension="rels", ContentType="application/vnd.openxmlformats-package.relationships+xml")
    add(types, ":Default", Extension="xml", ContentType="application/xml")
    entry = root(":Relationships", {None: PACKAGE + "/relationships"})
    add(entry, ":Relationship", Id="main", Type=OFFICE + "/officeDocument", Target="word/document.xml")
    meta = root("cp:coreProperties", {"cp": PACKAGE + "/metadata/core-properties",
                                     "dc": "http://purl.org/dc/elements/1.1/"})
    add(meta, "dc:title", document.title)
    add(meta, "dc:creator", "greluc")
    add(meta, "dc:language", "en-GB")
    add(entry, ":Relationship", Id="meta", Type=PACKAGE + "/relationships/metadata/core-properties",
        Target="docProps/core.xml")
    add(types, ":Override", PartName="/docProps/core.xml",
        ContentType="application/vnd.openxmlformats-package.core-properties+xml")
    links = root(":Relationships", {None: PACKAGE + "/relationships"})
    settings = root("w:settings", SPACES)
    w(settings, "displayBackgroundShape")
    parts = {"[Content_Types].xml": types, "_rels/.rels": entry, "docProps/core.xml": meta,
             "word/_rels/document.xml.rels": links, "word/document.xml": body(document, palette, page)}
    add(types, ":Override", PartName="/word/document.xml",
        ContentType=CONTENT + f"wordprocessingml.{kind}.main+xml")
    for key, name, part in (
        ("settings", "settings", settings),
        ("styles", "styles", styles(palette, page)),
        ("numbering", "numbering", numbering()),
        ("footer1", "footer", footer(document)),
        ("theme/theme1", "theme", theme(palette)),
    ):
        target = key + ".xml"
        parts["word/" + target] = part
        suffix = "theme" if name == "theme" else "wordprocessingml." + name
        add(types, ":Override", PartName="/word/" + target, ContentType=CONTENT + suffix + "+xml")
        add(links, ":Relationship", Id=key.split("/")[-1], Type=OFFICE + "/" + name, Target=target)
    return parts
