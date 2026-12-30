"""Exercise flowing headings and repeated table headers in a real Writer export."""

import argparse
from pathlib import Path
from tempfile import TemporaryDirectory

from pypdf import PdfReader

from build import export_pdf
from model import Document, Paragraph, STYLES, Table, colours
from pack import write
from proof import painted_runs
import writer


def specimen():
    """Place headings at different distances from the page edge."""
    blocks = [Paragraph("Title", "Review register"), Paragraph("Lead", "Check the latest revision."),
              Paragraph("TOCHeading", "Contents"), Paragraph("Normal", "Review and findings")]
    for index in range(1, 25):
        level = (index - 1) % 6 + 1
        blocks.append(Paragraph(f"Heading{level}", f"Section {index:02}"))
        role = "Step" if level == 2 else "Normal"
        body = "cargo test --locked" if level == 3 else "Confirm the revision."
        blocks.append(Paragraph(role, f"Check {index:02}. {body}"))
    rows = [["Record", "Pages", "Action"]]
    rows.extend([f"Item {i:03}", str(i), "Check the page."] for i in range(1, 91))
    blocks.extend([Paragraph("Heading1", "Findings"), Table(rows, (False, True, False))])
    return Document("Review register", "Issue date", "Review report", "Draft", blocks)


def verify(path):
    """Match heading and row text to the page on which it is actually painted."""
    pages = PdfReader(path, strict=True).pages
    texts = [" ".join(page.extract_text().split()) for page in pages]
    for index in range(1, 25):
        page, = [text for text in texts if f"Section {index:02}" in text]
        assert f"Check {index:02}." in page, (path, index)
    assert any("Findings" in text and "Item 001" in text for text in texts), path
    register = [text for text in texts if "Item " in text]
    assert len(register) >= 3, path
    assert all("Record Pages Action" in text for text in register), path
    for number in range(1, 91):
        assert sum(text.count(f"Item {number:03}") for text in register) == 1, (path, number)
    roles = {f"/H{i}": f"Heading{i}" for i in range(1, 7)}
    roles["/Contents Heading"] = "TOCHeading"
    seen = set()
    for page in pages:
        runs = list(painted_runs(page, path))
        for (role, _, baseline, *_), (following, _, next_line, _, _, size) in zip(runs, runs[1:]):
            if role in roles:
                seen.add(role)
                assert following != "/Artifact" and baseline - next_line >= STYLES[roles[role]].after + size, role
    assert seen == set(roles), seen
    print(f"{path.stem} passed on {len(pages)} pages including {len(register)} table pages")


def check(office, folder):
    """Render the same probe in both lightness modes."""
    masters = []
    for mode in ("dark", "light"):
        master = folder / f"flow-{mode}.odt"
        write(master, writer.parts(specimen(), colours(mode), False))
        masters.append(master)
    export_pdf(office, folder / "profile", folder, masters)
    for master in masters:
        verify(master.with_suffix(".pdf"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--office", type=Path, required=True)
    if not __debug__:
        raise RuntimeError("Run verification with Python assertions enabled")
    with TemporaryDirectory(prefix="flieder-flow-") as work:
        check(parser.parse_args().office.resolve(), Path(work).resolve())
