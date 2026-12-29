"""Cross-check DXF frame dimensions using FreeCAD's native importer."""

import FreeCAD as App
import Import

from math import isclose
from pathlib import Path

from sheet_sizes import BINDING, EDGE, SIZES


def check(path: Path, width: float, height: float):
    doc = App.newDocument("FrameCheck")
    try:
        Import.readDXF(str(path))
        doc.recompute()
        bounds = App.BoundBox()
        for item in doc.Objects:
            if hasattr(item, "Shape") and not item.Shape.isNull():
                bounds.add(item.Shape.BoundBox)
        frame = bounds.XMin, bounds.YMin, bounds.XMax, bounds.YMax
        corners = BINDING, EDGE, width - EDGE, height - EDGE
        if not all(isclose(a, b, abs_tol=0.01) for a, b in zip(frame, corners)):
            raise ValueError(f"{path.name}: expected {corners}, got {frame}")
        print(path.name, frame)
    finally:
        App.closeDocument(doc.Name)


if __name__ == "__main__":
    root = Path(__file__).resolve().parent
    for size, dimensions in SIZES.items():
        sources = sorted((root / size).glob("*.dxf"))
        if not sources:
            raise FileNotFoundError(f"No DXF sheets in {root / size}")
        for source in sources:
            check(source, *dimensions)
