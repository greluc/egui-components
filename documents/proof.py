"""Print checks for tagged A4 pages exported from the native Writer masters."""

from model import Table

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


def reading_order(page, source, path):
    """Compare every paragraph and table cell in sequence, including page furniture."""
    expected = ["greluc", source.date]
    step = 0
    for block in source.blocks:
        if isinstance(block, Table):
            expected.extend(" ".join(row) for row in block.rows)
        else:
            if block.role == "Step":
                step += 1
                expected.append(f"{step}.")
            expected.append(block.text)
    expected.extend((source.footer, "Page 1"))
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


def painted_type(page, palette, path):
    """Check the printed size, body leading, margins and colour pair for each run."""
    previous = None
    for tag, x, y, ink, paper, size in painted_runs(page, path):
        colour, points = TEXT[tag]
        background = "field" if tag == "/HeaderCell" else "paper"
        assert (ink, paper, size) == (palette[colour], palette[background], points), (path, tag)
        # Allow 0.1 mm for rounding at the 20 mm binding edge and 10 mm footer.
        assert x * 25.4 / 72 >= 19.9 and y * 25.4 / 72 >= 9.9, (path, tag, x, y)
        if tag == "/Default Paragraph Style":
            if previous is not None and previous != y:
                assert previous - y >= 17.95, (path, previous, y)
            previous = y
        else:
            previous = None
