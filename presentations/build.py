"""Build the native templates from the editable browser example."""

import argparse
from io import BytesIO
from xml.etree import ElementTree as ET
from zipfile import ZIP_STORED, ZipFile, ZipInfo

import impress
import powerpoint
from model import ROOT, palette, source

FORMATS = (
    ("potx", powerpoint.render, True),
    ("pptx", powerpoint.render, False),
    ("otp", impress.render, True),
    ("odp", impress.render, False),
)


def package(parts):
    """Keep the ODF mimetype first and the ZIP independent of timestamps and compressors."""
    buffer = BytesIO()
    with ZipFile(buffer, "w", compression=ZIP_STORED) as archive:
        for name, part in parts.items():
            body = ET.tostring(part, encoding="utf-8", xml_declaration=True) if ET.iselement(part) else part
            entry = ZipInfo(name)
            entry.create_system = 0
            archive.writestr(entry, body)
    return buffer.getvalue()


def main():
    """Write all templates or check that the repository files match the sources."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare without writing")
    args = parser.parse_args()
    pages, tokens, images = source()
    for mode in tokens["modes"]:
        colours = palette(tokens, mode)
        image = images[mode].read_bytes()
        for suffix, render, template in FORMATS:
            target = ROOT / f"flieder-{mode}.{suffix}"
            result = package(render(pages, colours, image, template=template))
            if args.check:
                if target.read_bytes() != result:
                    raise SystemExit(f"Regenerate {target.name} from the HTML and tokens")
            else:
                target.write_bytes(result)


if __name__ == "__main__":
    main()
