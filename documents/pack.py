"""Create small XML parts and deterministic ZIP packages."""

from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from lxml import etree as xml


def add(parent, tag, text=None, **attrs):
    """Expand qualified names using the root element's namespace mapping."""
    def expanded(key):
        if ":" not in key:
            return key
        prefix, local = key.split(":", 1)
        return f"{{{parent.nsmap[prefix or None]}}}{local}"

    node = xml.SubElement(parent, expanded(tag), {
        expanded(key): str(value) for key, value in attrs.items()
    })
    node.text = text
    return node


def root(name, spaces, **attrs):
    """Create a root element in a format namespace."""
    prefix, local = name.split(":")
    node = xml.Element(f"{{{spaces[prefix or None]}}}{local}", nsmap=spaces)
    for key, value in attrs.items():
        ns, attr = key.split(":")
        node.set(f"{{{spaces[ns]}}}{attr}", value)
    return node


def write(path: Path | BytesIO, parts):
    """Preserve insertion order so an ODF mimetype comes first and uncompressed."""
    with ZipFile(path, "w") as archive:
        for name, part in parts.items():
            entry = ZipInfo(name)
            if name == "mimetype":
                data = part.encode("ascii")
            else:
                data = xml.tostring(part, encoding="UTF-8", xml_declaration=True)
                entry.compress_type = ZIP_DEFLATED
            archive.writestr(entry, data)
