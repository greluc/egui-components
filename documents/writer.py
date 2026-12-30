"""OpenDocument 1.3 text and template packages with a reusable A4 master page."""

from model import PORTRAIT, SIDE_MM, STYLES, Table
from pack import add, root

PREFIX = "urn:oasis:names:tc:opendocument:xmlns:"
SPACES = {name: PREFIX + name + ":1.0" for name in ("office", "style", "text", "table")}
SPACES.update(meta=PREFIX + "meta:1.0", fo=PREFIX + "xsl-fo-compatible:1.0", dc="http://purl.org/dc/elements/1.1/")
NAMES = {f"Heading{i}": f"Heading {i}" for i in range(1, 7)}
NAMES.update(TOCHeading="Contents Heading", Normal="Default Paragraph Style")


def office(part):
    """Start an ODF top-level XML part."""
    return root("office:document-" + part, SPACES, **{"office:version": "1.3"})


def style(parent, name, family, **attrs):
    """Declare one named style in the required family."""
    return add(parent, "style:style", **{"style:name": name, "style:family": family}, **attrs)


def paragraph_styles(sheet, palette, page):
    """Use a shared paragraph hierarchy and local font faces."""
    defaults = add(sheet, "style:default-style", **{"style:family": "paragraph"})
    add(defaults, "style:text-properties", **{"fo:language": "en", "fo:country": "GB"})
    for name, spec in page.styles.items():
        attrs = {"style:display-name": NAMES.get(name, name), "style:next-style-name": "Normal"}
        if spec.level:
            attrs["style:default-outline-level"] = spec.level
        if name == "Sender":
            attrs["style:master-page-name"] = "Flieder"
        item = style(sheet, name, "paragraph", **attrs)
        props = add(item, "style:paragraph-properties", **{
            "fo:margin-top": f"{spec.before}pt", "fo:margin-bottom": f"{spec.after}pt",
            "fo:keep-with-next": "always" if spec.keep_next else "auto",
            "style:line-height-at-least": f"{spec.leading}pt",
            "fo:orphans": 2, "fo:widows": 2,
        })
        if name in ("Sender", "Footer"):
            add(add(props, "style:tab-stops"), "style:tab-stop",
                **{"style:position": f"{page.text_mm}mm", "style:type": "right"})
        add(item, "style:text-properties", **{
            "fo:font-family": spec.face, "fo:font-size": f"{spec.size}pt",
            "fo:color": palette[spec.ink], "fo:language": "en", "fo:country": "GB",
        })
    for name, title in (("Hyperlink", "Internet link"), ("FollowedHyperlink", "Visited Internet Link")):
        item = style(sheet, name, "text", **{"style:display-name": title})
        add(item, "style:text-properties", **{
            "fo:color": palette["document-link"], "style:text-underline-style": "solid",
            "style:text-underline-width": "auto", "style:text-underline-color": "font-color",
        })
    steps = add(sheet, "text:list-style", **{"style:name": "Procedure"})
    first = add(steps, "text:list-level-style-number", **{
        "text:level": 1, "style:num-format": "1", "style:num-suffix": ".",
    })
    add(first, "style:list-level-properties", **{"text:space-before": "0mm",
                                                "text:min-label-width": "8mm"})


def styles(document, palette, page):
    """Set up the sheet, margins and native current page field."""
    part = office("styles")
    sheet = add(part, "office:styles")
    paragraph_styles(sheet, palette, page)
    auto = add(part, "office:automatic-styles")
    layout = add(auto, "style:page-layout", **{"style:name": "A4"})
    add(layout, "style:page-layout-properties", **{
        "fo:page-width": f"{page.width_mm}mm", "fo:page-height": f"{page.height_mm}mm",
        "style:print-orientation": page.orientation,
        "fo:background-color": palette["paper"],
        "fo:margin-top": f"{page.top_mm}mm", "fo:margin-bottom": "10mm",
        "fo:margin-left": f"{SIDE_MM}mm", "fo:margin-right": f"{SIDE_MM}mm",
    })
    add(add(layout, "style:footer-style"), "style:header-footer-properties",
        **{"fo:min-height": "10mm", "fo:margin-top": "4mm"})
    master = add(add(part, "office:master-styles"), "style:master-page",
                 **{"style:name": "Flieder", "style:page-layout-name": "A4"})
    footer = add(add(master, "style:footer"), "text:p", document.footer,
                 **{"text:style-name": "Footer"})
    add(footer, "text:tab").tail = "Page "
    add(footer, "text:page-number", "1", **{"text:select-page": "current"})
    return part


def table_styles(sheet, palette, page):
    """Keep the table within the page measure without fixed row heights."""
    add(style(sheet, "Data", "table"), "style:table-properties",
        **{"style:width": f"{page.text_mm}mm", "table:align": "left"})
    for index, mm in enumerate(page.columns_mm):
        add(style(sheet, f"Column{index}", "table-column"), "style:table-column-properties",
            **{"style:column-width": f"{mm}mm"})
    vertical = f"{page.cell_padding_pt}pt"
    for name, fill in (("Header", "field"), ("Value", "paper")):
        attrs = {"fo:background-color": palette[fill], "style:vertical-align": "middle",
                 "fo:padding-top": vertical, "fo:padding-bottom": vertical,
                 "fo:padding-left": "7pt", "fo:padding-right": "7pt"}
        if name == "Value":
            attrs["fo:border-bottom"] = "0.625pt solid " + palette["border"]
        add(style(sheet, name, "table-cell"), "style:table-cell-properties", **attrs)


def table(parent, rows):
    """Use a header group so Writer can repeat it across pages."""
    grid = add(parent, "table:table", **{"table:name": "Data", "table:style-name": "Data"})
    for index in range(len(rows[0])):
        add(grid, "table:table-column", **{"table:style-name": f"Column{index}"})
    head = add(grid, "table:table-header-rows")
    for index, row in enumerate(rows):
        line = add(grid if index else head, "table:table-row")
        for text in row:
            cell = add(line, "table:table-cell", **{
                "table:style-name": "Value" if index else "Header", "office:value-type": "string",
            })
            add(cell, "text:p", text, **{"text:style-name": "BodyCell" if index else "HeaderCell"})


def body(document, palette, page):
    """Map the ordered source blocks to native headings, paragraphs, lists and tables."""
    part = office("content")
    table_styles(add(part, "office:automatic-styles"), palette, page)
    main = add(add(part, "office:body"), "office:text")
    sender = add(main, "text:p", "greluc", **{"text:style-name": "Sender"})
    add(sender, "text:tab").tail = document.date
    steps = None
    for block in document.blocks:
        if isinstance(block, Table):
            table(main, block.rows)
            continue
        if block.role == "Step":
            if steps is None:
                steps = add(main, "text:list", **{"text:style-name": "Procedure"})
            parent = add(steps, "text:list-item")
        else:
            steps = None
            parent = main
        attrs = {"text:style-name": block.role}
        level = STYLES[block.role].level
        if level:
            attrs["text:outline-level"] = level
        add(parent, "text:h" if level else "text:p", block.text, **attrs)
    return part


def parts(document, palette, template, page=PORTRAIT):
    """Package a macro-free Writer file with its own MIME type and manifest."""
    mime = "application/vnd.oasis.opendocument.text"
    if template:
        mime += "-template"
    metadata = office("meta")
    meta = add(metadata, "office:meta")
    add(meta, "dc:title", document.title)
    add(meta, "meta:initial-creator", "greluc")
    add(meta, "dc:creator", "greluc")
    add(meta, "dc:language", "en-GB")
    files = {"styles.xml": styles(document, palette, page), "content.xml": body(document, palette, page),
             "meta.xml": metadata}
    manifest = root("manifest:manifest", {"manifest": PREFIX + "manifest:1.0"},
                    **{"manifest:version": "1.3"})
    for name in ["/", *files]:
        add(manifest, "manifest:file-entry", **{
            "manifest:full-path": name,
            "manifest:media-type": mime if name == "/" else "text/xml",
        })
    return {"mimetype": mime, "META-INF/manifest.xml": manifest, **files}
