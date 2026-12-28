"""Bundle a Flieder presentation or publication for offline distribution."""

import argparse
import re
from base64 import b64encode
from pathlib import Path
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
FONTS = ROOT / "crates/flieder-egui/assets/noto-sans"


def embed(path, mime):
    """Return a self-contained data URL."""
    return f"data:{mime};base64," + b64encode(path.read_bytes()).decode("ascii")


def inline_css(path):
    """Resolve local typefaces relative to each stylesheet."""
    return re.sub(
        r'url\("([^"]+\.ttf)"\)',
        lambda match: 'url("' + embed(path.parent / match[1], "font/ttf") + '")',
        path.read_text(encoding="utf-8"),
    )


def export(source):
    """Inline the local styles, scripts, example images and licensed faces."""
    html = ET.parse(source)
    head = html.find("head")
    body = html.find("body")
    for link in head.findall("link[@rel='stylesheet']"):
        head.remove(link)
        ET.SubElement(head, "style").text = inline_css(source.parent / link.attrib["href"])
    licence = ET.SubElement(head, "script", type="text/plain", id="font-licence")
    licence.text = (FONTS / "OFL.txt").read_text(encoding="utf-8")
    # Inline classic scripts execute immediately, even with defer.
    for parent in (head, body):
        for script in parent.findall("script[@src]"):
            parent.remove(script)
            path = source.parent / script.attrib["src"]
            ET.SubElement(body, "script").text = path.read_text(encoding="utf-8")
    for image in body.findall(".//img"):
        for key, value in image.items():
            if key == "src" or (key.startswith("data-") and value.endswith(".png")):
                image.set(key, embed(source.parent / value, "image/png"))
    return "<!DOCTYPE html>\n" + ET.tostring(html.getroot(), method="html", encoding="unicode")


def main():
    """Write a new portable document."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    result = export(args.source)
    with args.destination.open("x", encoding="utf-8", newline="\n") as out:
        out.write(result)


if __name__ == "__main__":
    main()
