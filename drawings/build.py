"""Generate the greluc engineering sheets from their common paper geometry."""

import argparse
from pathlib import Path

import draw_odf
import dxf
import layouts
import paper
import svg


def build(folder):
    paper.load_faces()
    for page in layouts.sheets():
        size, name = page.name.split("-", 1)
        path = folder / size / name
        path.parent.mkdir(parents=True, exist_ok=True)
        svg.write(page, path.with_suffix(".svg"))
        paper.write(page, path.with_suffix(".pdf"))
        draw_odf.write(page, path.with_suffix(".odg" if name.endswith("-example") else ".otg"))
        dxf.write(page, path.with_suffix(".dxf"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    build(parser.parse_args().output)
