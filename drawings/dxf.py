"""Export editable DXF sheets with a one-to-one paper layout."""

from io import StringIO
from math import isclose
from pathlib import Path

import ezdxf
from ezdxf.lldxf.const import VALID_DXF_LINEWEIGHTS

from scene import Box, Circle, INK, Label, Line, Sheet, WHITE

# DXF text height measures capitals. Both Noto Sans faces use 714 units per 1000 em.
CAP_HEIGHT = 714 / 1000
STYLES = {"Flieder": "NotoSans-Regular.ttf", "Flieder-SemiBold": "NotoSans-SemiBold.ttf"}
FIELDS = "FLIEDER_FIELDS"


def page(sheet: Sheet):
    drawing = ezdxf.new("R2010", units=ezdxf.units.MM)
    size = sheet.width, sheet.height
    centre = sheet.width / 2, sheet.height / 2
    drawing.header["$MEASUREMENT"] = 1
    drawing.header["$LWDISPLAY"] = 1
    drawing.modelspace().reset_limits((0, 0), size)
    drawing.modelspace().reset_extents((0, 0, 0), (*size, 0))
    drawing.header["$EXTMIN"] = (0, 0, 0)
    drawing.header["$EXTMAX"] = (*size, 0)
    drawing.set_modelspace_vport(height=sheet.height, center=centre)
    for name in sorted({item.layer for item in sheet.items}):
        drawing.layers.add(name)
    for style, font in STYLES.items():
        drawing.styles.add(style, font=font)
    drawing.layers.add("VIEWPORTS", plot=False)
    paper = drawing.layout()
    paper.page_setup(size=size, units="mm", scale=(1, 1), name="Flieder")
    paper.reset_extents((0, 0, 0), (*size, 0))
    paper.print_lineweights()
    paper.use_plot_styles(False)
    paper.plot_viewport_borders(False)
    paper.add_viewport(centre, size, centre, sheet.height)
    return drawing


def appearance(item):
    attrs = {"layer": item.layer}
    # ACI 7 lets CAD present black ink against a dark model background.
    if item.ink == INK:
        attrs["color"] = 7
    else:
        attrs["color"] = 255 if item.ink == WHITE else 211
        attrs["true_color"] = int(item.ink.removeprefix("#"), 16)
    if isinstance(item, (Line, Circle)):
        weight = round(item.stroke * 100)
        if weight not in VALID_DXF_LINEWEIGHTS or not isclose(item.stroke, weight / 100):
            raise ValueError(f"Unsupported DXF lineweight {item.stroke} mm")
        attrs["lineweight"] = weight
    return attrs


def populate(drawing, sheet: Sheet):
    model = drawing.modelspace()
    fields = drawing.blocks.new(FIELDS)
    tags = set()
    for item in sheet.items:
        attrs = appearance(item)
        if isinstance(item, Line):
            model.add_line((item.x1, sheet.height - item.y1),
                           (item.x2, sheet.height - item.y2), dxfattribs=attrs)
        elif isinstance(item, Circle):
            model.add_circle((item.cx, sheet.height - item.cy), item.r, dxfattribs=attrs)
        elif isinstance(item, Box):
            left, right = item.x, item.x + item.width
            top = sheet.height - item.y
            bottom = top - item.height
            # SOLID orders its corners 0, 1, 3, 2 around the perimeter.
            model.add_solid([(left, top), (right, top), (left, bottom), (right, bottom)],
                            dxfattribs=attrs)
        elif isinstance(item, Label):
            attrs["style"] = "Flieder-SemiBold" if item.bold else "Flieder"
            point = (item.x, sheet.height - item.y)
            height = item.size * CAP_HEIGHT
            if item.field:
                tag = item.field.casefold()
                if tag in tags or any(char.isspace() for char in tag):
                    raise ValueError(f"Invalid or duplicate field {item.field!r}")
                tags.add(tag)
                attrs["prompt"] = item.field
                fields.add_attdef(item.field, point, item.text, height=height, dxfattribs=attrs)
            else:
                model.add_text(item.text, height=height, dxfattribs=attrs).set_placement(point)
        else:
            raise TypeError(f"Unsupported drawing item {item!r}")
    if tags:
        model.add_blockref(FIELDS, (0, 0), dxfattribs={"layer": "FIELDS"}).add_auto_attribs({})


def write(sheet: Sheet, path: Path) -> None:
    """Save a deterministic, UTF-8 DXF with editable title and schedule attributes."""
    stream = StringIO()
    original = ezdxf.options.write_fixed_meta_data_for_testing
    try:
        ezdxf.options.write_fixed_meta_data_for_testing = True
        drawing = page(sheet)
        populate(drawing, sheet)
        # Register classes in order before the writer visits the set of entity types.
        for name in sorted(drawing.entitydb.dxf_types_in_use()):
            drawing.classes.add_class(name)
        drawing.write(stream)
    finally:
        ezdxf.options.write_fixed_meta_data_for_testing = original
    path.write_text(stream.getvalue(), encoding="utf-8", newline="\n")
