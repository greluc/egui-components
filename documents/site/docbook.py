"""Translate the shared document model into a DocBook 5.2 article."""

from lxml import etree

from ..model import Document, Paragraph, Table

DB = "http://docbook.org/ns/docbook"
XML = "http://www.w3.org/XML/1998/namespace"


def add(parent, name, text=None, **attrs):
    """Add an element in the DocBook namespace."""
    element = etree.SubElement(parent, f"{{{DB}}}{name}", **attrs)
    element.text = text
    return element


def table(parent, block: Table):
    """Use DocBook's HTML table vocabulary, including header scope."""
    grid = add(parent, "informaltable")
    head = add(grid, "thead")
    body = add(grid, "tbody")
    for row_index, row in enumerate(block.rows):
        tr = add(head if row_index == 0 else body, "tr")
        for column, (value, numeric) in enumerate(zip(row, block.numeric, strict=True)):
            if row_index == 0:
                cell = add(tr, "th", value, scope="col")
            elif column == 0:
                cell = add(tr, "th", value, scope="row")
            else:
                cell = add(tr, "td", value)
            if numeric:
                cell.set("align", "right")


def metadata(article, document):
    """Keep title, sender, edition and lead together."""
    info = add(article, "info")
    add(info, "title", document.title)
    add(add(info, "author"), "orgname", "greluc")
    add(info, "bibliomisc", document.family, role="family")
    add(info, "edition", document.revision)
    add(info, "date", document.date)
    add(add(info, "abstract"), "para", document.blocks[1].text)


def article(document: Document, identity: str):
    """Write nested sections with numbered link targets and consecutive procedure steps."""
    root = etree.Element(f"{{{DB}}}article", nsmap={None: DB}, version="5.2")
    root.set(f"{{{XML}}}lang", "en-GB")
    root.set(f"{{{XML}}}id", identity)
    metadata(root, document)
    parents = [root]
    number = 0
    procedure = None
    for block in document.blocks[2:]:
        if isinstance(block, Paragraph) and block.role == "Step":
            if procedure is None:
                procedure = add(parents[-1], "procedure")
            add(add(procedure, "step"), "para", block.text)
            continue
        procedure = None
        if isinstance(block, Table):
            table(parents[-1], block)
        elif block.role == "Normal":
            add(parents[-1], "para", block.text)
        elif block.role in ("Heading1", "Heading2"):
            depth = 1 if block.role == "Heading1" else 2
            if len(parents) < depth:
                raise ValueError(f"Missing parent for {block.text}")
            parents = parents[:depth]
            section = add(parents[-1], "section")
            number += 1
            section.set(f"{{{XML}}}id", f"{identity}-{number}")
            add(section, "title", block.text)
            parents.append(section)
        else:
            raise ValueError(f"Unsupported role {block.role}")
    return root
