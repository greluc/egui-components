"""Build the Word, Writer and tagged PDF sets from local Markdown and DTCG tokens."""

import argparse
from pathlib import Path
from shutil import copyfile
import subprocess
from tempfile import TemporaryDirectory

from check import check
from model import FAMILIES, LANDSCAPE, MODES, PORTRAIT, colours, read
from pack import write
import word
import writer


def edition(folder: Path, family: str):
    """Write all editable sources for a family and return the PDF masters."""
    masters = []
    folder.mkdir(parents=True, exist_ok=True)
    for template in (True, False):
        name = "flieder" if template else "example"
        source = read(family, template)
        for mode in MODES:
            palette = colours(mode)
            for page in (PORTRAIT, LANDSCAPE):
                suffix = "-landscape" if page.landscape else ""
                base = folder / f"{name}-{mode}{suffix}"
                native = base.with_suffix(".dotx" if template else ".docx")
                write(native, word.parts(source, palette, template, page))
                master = base.with_suffix(".ott" if template else ".odt")
                write(master, writer.parts(source, palette, template, page))
                masters.append(master)
    return masters


def export_pdf(office: Path, profile: Path, folder: Path, masters: list[Path]):
    """Ask Writer to preserve document tags, heading bookmarks and the title."""
    export = ('pdf:writer_pdf_Export:{"UseTaggedPDF":{"type":"boolean","value":"true"},'
              '"ExportBookmarks":{"type":"boolean","value":"true"},'
              '"DisplayPDFDocumentTitle":{"type":"boolean","value":"true"}}')
    subprocess.run([office, f"-env:UserInstallation={profile.as_uri()}", "--headless",
                    "--norestore", "--nologo", "--convert-to", export, "--outdir", folder,
                    *masters], check=True, timeout=120)
    for master in masters:
        if not (folder / master.with_suffix(".pdf").name).is_file():
            raise FileNotFoundError(f"No PDF generated for {master}")


def build(output, office):
    """Validate all outputs before replacing the distributed files."""
    with TemporaryDirectory(prefix="flieder-") as work:
        scratch = Path(work).resolve()
        assets = []
        for family in FAMILIES:
            folder = scratch / family
            masters = edition(folder, family)
            export_pdf(office, scratch / "profile", folder, masters)
            for master in masters:
                word_ext = ".dotx" if master.suffix == ".ott" else ".docx"
                assets.extend([master, master.with_suffix(word_ext), master.with_suffix(".pdf")])
        check(scratch)
        for family in FAMILIES:
            (output / family).mkdir(parents=True, exist_ok=True)
        for asset in assets:
            copyfile(asset, output / asset.relative_to(scratch))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--office", type=Path, required=True, help="Path to soffice or soffice.com")
    parser.add_argument("--output", type=Path, required=True, help="Root for the three families")
    args = parser.parse_args()
    build(args.output, args.office.resolve())
