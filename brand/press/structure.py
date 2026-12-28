"""Preserve the reading order of marked ReportLab content in a PDF structure tree."""

from contextlib import contextmanager
from dataclasses import dataclass
from io import BytesIO

from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, BooleanObject, DictionaryObject
from pypdf.generic import NameObject as Name, NumberObject as Number, TextStringObject as Text


@dataclass(frozen=True)
class Mark:
    """One block of content in page reading order."""

    role: str
    language: str | None = None
    description: str | None = None


@contextmanager
def marked(page, role, language=None, description=None):
    """Emit a page-local marked content identifier or a repeated decoration."""
    if role == "Artifact":
        page.canvas.addLiteral("/Artifact BMC")
    else:
        page.canvas.addLiteral(f"/{role} <</MCID {len(page.marks)}>> BDC")
        page.marks.append(Mark(role, language, description))
    try:
        yield
    finally:
        page.canvas.addLiteral("EMC")


def record(**entries):
    """Construct a PDF dictionary with name keys."""
    return DictionaryObject({Name("/" + key): value for key, value in entries.items()})


def element(writer, parent, role, children):
    """Connect a structure element to its parent through indirect references."""
    node = record(Type=Name("/StructElem"), S=Name("/" + role), P=parent, K=children)
    ref = writer._add_object(node)
    parent.get_object()["/K"].append(ref)
    return ref


def bind_page(writer, document, page, marks, parents):
    """Connect visible content and annotations to their respective structure elements."""
    tags = ArrayObject()
    page[Name("/Tabs")] = Name("/S")
    page[Name("/StructParents")] = Number(len(parents))
    parents.append(tags)
    links = iter(page.get("/Annots", []))
    for index, mark in enumerate(marks):
        parent = document
        if mark.role == "Link":
            parent = element(writer, document, "P", ArrayObject())
        ref = element(writer, parent, mark.role, Number(index))
        tags.append(ref)
        node = ref.get_object()
        node[Name("/Pg")] = page.indirect_reference
        if mark.language:
            node[Name("/Lang")] = Text(mark.language)
        if mark.description:
            node[Name("/Alt")] = Text(mark.description)
        if mark.role == "Link":
            annotation = next(links)
            annotation.get_object()[Name("/StructParent")] = Number(len(parents))
            parents.append(ref)
            pointer = record(Type=Name("/OBJR"), Obj=annotation, Pg=page.indirect_reference)
            node[Name("/K")] = ArrayObject([Number(index), pointer])
    if next(links, None) is not None:
        raise ValueError("Unlabelled link")


def tag_pdf(stream: BytesIO, pages):
    """Attach the document structure and number tree after final page allocation."""
    writer = PdfWriter(clone_from=PdfReader(stream, strict=True))
    writer.pdf_header = "%PDF-1.7"
    metadata = {k: v for k, v in writer.metadata.items() if k not in ("/CreationDate", "/ModDate")}
    writer.metadata = metadata
    tree = record(Type=Name("/StructTreeRoot"), K=ArrayObject())
    tree_ref = writer._add_object(tree)
    root = writer.root_object
    root[Name("/Lang")] = Text("en-GB")
    root[Name("/MarkInfo")] = record(Marked=BooleanObject(True))
    root[Name("/ViewerPreferences")] = record(DisplayDocTitle=BooleanObject(True))
    root[Name("/StructTreeRoot")] = tree_ref
    document = element(writer, tree_ref, "Document", ArrayObject())
    parents = []
    for page, marks in zip(writer.pages, pages, strict=True):
        bind_page(writer, document, page, marks, parents)
    numbers = ArrayObject()
    for key, value in enumerate(parents):
        numbers.extend([Number(key), value])
    tree[Name("/ParentTree")] = writer._add_object(record(Nums=numbers))
    tree[Name("/ParentTreeNextKey")] = Number(len(parents))
    output = BytesIO()
    writer.write(output)
    return output.getvalue()
