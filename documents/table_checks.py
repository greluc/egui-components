"""Verify the native table layout and pagination in both Office formats."""

from model import FONT, LANDSCAPE, MODES, PORTRAIT, STRONG, Document, Table, colours
import word
import writer


def _attr(node, key):
    prefix, name = key.split(":")
    return node.get(f"{{{node.nsmap[prefix]}}}{name}")


def _tables(part, path, spaces, source):
    blocks = [block for block in source.blocks if isinstance(block, Table)]
    return zip(part.findall(path, spaces), blocks, strict=True)


def _fill(index, palette):
    if index == 0:
        return palette["field"]
    return palette["paper" if index % 2 else "stripe"]


def check_word(part, styles, source, palette):
    """Check Word's cell margins, paragraph alignment, fills and internal rules."""
    ns = word.SPACES
    for grid, block in _tables(part, ".//w:tbl", ns, source):
        assert grid.find("w:tblPr/w:tblBorders", ns) is None
        margins = grid.find("w:tblPr/w:tblCellMar", ns)
        for side, points in (("left", 8), ("right", 8), ("top", 6), ("bottom", 6)):
            edge = margins.find(f"w:{side}", ns)
            assert _attr(edge, "w:type") == "dxa" and _attr(edge, "w:w") == str(points * 20), side
        rows = grid.findall("w:tr", ns)
        assert len(rows) == len(block.rows)
        for index, row in enumerate(rows):
            assert row.find("w:trPr/w:cantSplit", ns) is not None
            assert (row.find("w:trPr/w:tblHeader", ns) is not None) == (index == 0)
            role = "BodyCell" if index else "HeaderCell"
            for cell, numeric in zip(row.findall("w:tc", ns), block.numeric, strict=True):
                props = cell.find("w:tcPr", ns)
                assert _attr(props.find("w:shd", ns), "w:fill") == _fill(index, palette)[1:]
                rules = props.findall("w:tcBorders/*", ns)
                assert len(rules) == (1 if index > 1 else 0), index
                if rules:
                    rule = rules[0]
                    assert rule.tag == f"{{{word.WORD}}}top"
                    assert _attr(rule, "w:val") == "single" and _attr(rule, "w:sz") == "6"
                    assert _attr(rule, "w:color") == palette["divider"][1:]
                para = cell.find("w:p/w:pPr", ns)
                assert _attr(para.find("w:pStyle", ns), "w:val") == role
                assert _attr(para.find("w:jc", ns), "w:val") == ("right" if numeric else "left")
    for role, face, ink in (("HeaderCell", STRONG, "highlight"), ("BodyCell", FONT, "text")):
        entry = styles.find(f"w:style[@w:styleId='{role}']", ns)
        assert (entry.find("w:pPr/w:keepNext", ns) is not None) == (role == "HeaderCell")
        assert _attr(entry.find("w:rPr/w:rFonts", ns), "w:ascii") == face
        assert _attr(entry.find("w:rPr/w:color", ns), "w:val") == palette[ink][1:]


def check_writer(part, styles, source, palette):
    """Resolve the Writer styles used by the repeating row and each data cell."""
    ns = writer.SPACES
    auto = {_attr(s, "style:name"): s for s in part.findall("office:automatic-styles/style:style", ns)}
    for grid, block in _tables(part, ".//table:table", ns, source):
        rows = grid.findall("table:table-header-rows/table:table-row", ns)
        assert len(rows) == 1
        rows.extend(grid.findall("table:table-row", ns))
        assert len(rows) == len(block.rows)
        for index, row in enumerate(rows):
            line = auto[_attr(row, "table:style-name")].find("style:table-row-properties", ns)
            assert _attr(line, "fo:keep-together") == "always"
            role = "BodyCell" if index else "HeaderCell"
            for cell, numeric in zip(row.findall("table:table-cell", ns), block.numeric, strict=True):
                props = auto[_attr(cell, "table:style-name")].find("style:table-cell-properties", ns)
                assert _attr(props, "fo:background-color") == _fill(index, palette)
                for side, points in (("left", 8), ("right", 8), ("top", 6), ("bottom", 6)):
                    assert _attr(props, f"fo:padding-{side}") == f"{points}pt", side
                for name in ("border", "border-bottom", "border-left", "border-right"):
                    assert _attr(props, f"fo:{name}") is None, name
                rule = f"0.75pt solid {palette['divider']}" if index > 1 else None
                assert _attr(props, "fo:border-top") == rule, index
                paragraph = _attr(cell.find("text:p", ns), "text:style-name")
                if numeric:
                    entry = auto[paragraph]
                    assert _attr(entry, "style:parent-style-name") == role
                    assert _attr(entry.find("style:paragraph-properties", ns), "fo:text-align") == "end"
                else:
                    assert paragraph == role
    for role, face, ink in (("HeaderCell", STRONG, "highlight"), ("BodyCell", FONT, "text")):
        entry = styles.find(f".//style:style[@style:name='{role}']", ns)
        props = entry.find("style:paragraph-properties", ns)
        assert _attr(props, "fo:text-align") == "start"
        assert _attr(props, "fo:keep-with-next") == ("always" if role == "HeaderCell" else "auto")
        text = entry.find("style:text-properties", ns)
        assert _attr(text, "fo:font-family") == face and _attr(text, "fo:color") == palette[ink]


def check_mixed_columns():
    """Exercise numeric headings and alternating rules independently of the examples."""
    rows = [["Item", "Quantity", "Code"], ["Plate", "3", "001"], ["Bolt", "12", "002"],
            ["Bracket", "1", "003"]]
    source = Document("Parts", "Date", "Reference", "Revision", [Table(rows, (False, True, False))])
    for mode in MODES:
        palette = colours(mode)
        for page in (PORTRAIT, LANDSCAPE):
            check_word(word.body(source, palette, page), word.styles(palette, page), source, palette)
            check_writer(writer.body(source, palette, page), writer.styles(source, palette, page),
                         source, palette)


if __name__ == "__main__":
    check_mixed_columns()
