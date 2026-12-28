"""Cross-check DXF frame dimensions using FreeCAD's native importer."""

import FreeCAD as App
import Import

from math import isclose
from pathlib import Path


def check(path: Path, right: float):
    doc = App.newDocument("FrameCheck")
    try:
        Import.readDXF(str(path))
        doc.recompute()
        bounds = App.BoundBox()
        for item in doc.Objects:
            if hasattr(item, "Shape") and not item.Shape.isNull():
                bounds.add(item.Shape.BoundBox)
        frame = bounds.XMin, bounds.YMin, bounds.XMax, bounds.YMax
        corners = 20, 10, right, 287
        if not all(isclose(a, b, abs_tol=0.01) for a, b in zip(frame, corners)):
            raise ValueError(f"{path.name}: expected {corners}, got {frame}")
        print(path.name, frame)
    finally:
        App.closeDocument(doc.Name)


if __name__ == "__main__":
    root = Path(__file__).resolve().parent
    for size, limit in [("a4", 200), ("a3", 410)]:
        sources = sorted((root / size).glob("*.dxf"))
        if not sources:
            raise FileNotFoundError(f"No DXF sheets in {root / size}")
        for source in sources:
            check(source, limit)
