"""Print checks for tagged A4 pages exported from the native Writer masters."""

from model import STYLES, TABLE, Table

TEXT = {
    "/Sender": ("sender", 16),
    "/Title": ("document-heading", 29),
    "/Contents Heading": ("document-heading", 18),
    "/Lead": ("text", 14),
    **{f"/H{level}": ("document-heading", size)
       for level, size in enumerate((18, 14, 13, 12, 12, 12), start=1)},
    "/Default Paragraph Style": ("text", 12),
    "/Lbl": ("text", 12),
    "/Step": ("text", 12),
    "/HeaderCell": ("highlight", 12),
    "/BodyCell": ("text", 12),
    "/Artifact": ("secondary", 12),
}


def page_size(page, landscape, path):
    """Check physical print dimensions before any viewer-side scaling."""
    expected = (297, 210) if landscape else (210, 297)
    assert page.rotation == 0 and page.user_unit == 1, path
    for box in (page.mediabox, page.cropbox, page.trimbox):
        assert box.left == box.bottom == 0, path
        for size, mm in zip((box.width, box.height), expected, strict=True):
            assert abs(float(size) - mm * 72 / 25.4) < 0.1, path


def reading_order(page, source, blocks, number, path):
    """Compare every paragraph and table cell in sequence, including page furniture."""
    expected = ["greluc", source.date] if number == 1 else []
    step = 0
    for block in blocks:
        if isinstance(block, Table):
            expected.extend(" ".join(row) for row in block.rows)
        else:
            if block.role == "Step":
                step += 1
                expected.append(f"{step}.")
            expected.append(block.text)
    expected.extend((source.footer, f"Page {number}"))
    actual = " ".join(page.extract_text().split())
    assert actual == " ".join(" ".join(expected).split()), (path, actual)


def painted_runs(page, path):
    """Trace Writer's solid page and table fills behind each text baseline."""
    tag = ink = size = None
    fills = []
    indices = []
    for args, op in page.get_contents().operations:
        if op == b"BDC":
            tag, attributes = args
            if "/MCID" in attributes:
                indices.append(attributes["/MCID"])
        elif op == b"rg":
            ink = "#" + bytes(round(float(v) * 255) for v in args).hex().upper()
        elif op == b"m":
            points = [args]
        elif op == b"l":
            points.append(args)
        elif op == b"re":
            left, bottom, width, height = args
            points = [(left, bottom), (left + width, bottom + height)]
        elif op == b"f*":
            xs, ys = zip(*points, strict=True)
            fills.append((ink, min(xs), min(ys), max(xs), max(ys)))
        elif op == b"Tf":
            size = args[1]
        elif op == b"Td":
            x, y = args
        elif op in (b"Tj", b"TJ"):
            paper = next((fill for fill, left, bottom, right, top in reversed(fills)
                          if left <= x <= right and bottom <= y <= top), None)
            yield tag, x, y, ink, paper, size
    assert indices == list(range(len(indices))) and indices, path


def table_rules(page, blocks, palette, path):
    """Measure the exported horizontal strokes in physical units at actual size."""
    expected = sum((len(block.rows) - 2) * len(block.numeric)
                   for block in blocks if isinstance(block, Table))
    strokes = 0
    colour = width = None
    for args, op in page.get_contents().operations:
        if op == b"RG":
            colour = "#" + bytes(round(float(v) * 255) for v in args).hex().upper()
        elif op == b"w":
            width = float(args[0])
        elif op == b"m":
            start = args
        elif op == b"l":
            end = args
        elif op == b"S":
            assert start[1] == end[1] and start[0] != end[0], (path, start, end)
            assert colour == palette["divider"], (path, colour)
            assert width == TABLE["rule"] and width * 25.4 / 72 >= 0.25, (path, width)
            strokes += 1
    assert strokes == expected, (path, strokes, expected)


def painted_type(page, palette, path):
    """Check the printed size, body leading, margins and colour pair for each run."""
    previous = None
    heading = None
    first_column = None
    row = 0
    for tag, x, y, ink, paper, size in painted_runs(page, path):
        if heading and tag != heading[0]:
            role, baseline = heading
            gap = float(baseline - y)
            style = STYLES[{"/Title": "Title", "/H1": "Heading1", "/H2": "Heading2"}[role]]
            inset = TABLE["paddingY"] if tag == "/HeaderCell" else 0
            assert tag != "/Artifact" and gap >= style.after + size + inset, (path, role, tag, gap)
        heading = (tag, y) if tag in ("/Title", "/H1", "/H2") else None
        colour, points = TEXT[tag]
        background = "paper"
        if tag == "/HeaderCell":
            background = "field"
            if first_column is None:
                first_column = x
        elif tag == "/BodyCell":
            if x == first_column:
                row += 1
            background = "paper" if row % 2 else "stripe"
        assert (ink, paper, size) == (palette[colour], palette[background], points), (path, tag)
        # Allow 0.1 mm for rounding at the 20 mm binding edge and 10 mm footer.
        assert x * 25.4 / 72 >= 19.9 and y * 25.4 / 72 >= 9.9, (path, tag, x, y)
        if tag == "/Default Paragraph Style":
            if previous is not None and previous != y:
                assert previous - y >= 17.95, (path, previous, y)
            previous = y
        else:
            previous = None
