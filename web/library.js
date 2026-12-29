'use strict';

const templates = document.getElementById('masters');
const links = templates.querySelector('.actions');
const edition = document.getElementById('edition');
const publication = document.getElementById('publication');
const paper = document.getElementById('paper');
const paperOrientation = document.getElementById('orientation');

function addLink(label, path) {
    const link = document.createElement('a');
    link.textContent = label;
    link.href = path;
    links.append(link);
    return link;
}

function offer(label, path) {
    addLink(label, path).download = '';
}

function drawingFiles(kind) {
    const base = '../drawings/' + paper.value + '/' + kind;
    offer('FreeCAD TechDraw (SVG)', base + '.svg');
    offer('CAD (DXF)', base + '.dxf');
    offer('Draw (OTG)', base + '.otg');
    offer(choose('Screen template (PDF)', 'Bildschirmvorlage (PDF)'), base + '.pdf');
    offer(choose('Print template (PDF)', 'Druckvorlage (PDF)'), base + '-light.pdf');
    offer(choose('TechDraw example (SVG)', 'TechDraw-Beispiel (SVG)'), base + '-example.svg');
    offer(choose('CAD example (DXF)', 'CAD-Beispiel (DXF)'), base + '-example.dxf');
    offer(choose('Draw example (ODG)', 'Draw-Beispiel (ODG)'), base + '-example.odg');
    offer(choose('Screen example (PDF)', 'Bildschirmbeispiel (PDF)'), base + '-example.pdf');
    offer(choose('Print example (PDF)', 'Druckbeispiel (PDF)'), base + '-example-light.pdf');
}

function slides(mode) {
    const base = '../presentations/flieder-' + mode;
    offer('PowerPoint (POTX)', base + '.potx');
    offer('Impress (OTP)', base + '.otp');
    offer(choose('PowerPoint example (PPTX)', 'PowerPoint-Beispiel (PPTX)'), base + '.pptx');
    offer(choose('Impress example (ODP)', 'Impress-Beispiel (ODP)'), base + '.odp');
    offer(choose('Single file (HTML)', 'Einzeldatei (HTML)'), '../presentations/standalone.html');
}

function documentFiles(kind, mode) {
    const folder = '../documents/' + kind + '/';
    const article = '../documents/site/' + kind + '-';
    const suffix = mode + (paperOrientation.value === 'landscape' ? '-landscape' : '');
    const template = folder + 'flieder-' + suffix;
    const example = folder + 'example-' + suffix;
    offer('Word (DOTX)', template + '.dotx');
    offer('Writer (OTT)', template + '.ott');
    offer(choose('Template (PDF)', 'Vorlage (PDF)'), template + '.pdf');
    offer(choose('Word example (DOCX)', 'Word-Beispiel (DOCX)'), example + '.docx');
    offer(choose('Writer example (ODT)', 'Writer-Beispiel (ODT)'), example + '.odt');
    offer(choose('Example (PDF)', 'Beispiel (PDF)'), example + '.pdf');
    offer('Markdown', folder + 'template.md');
    offer(choose('Markdown example', 'Markdown-Beispiel'), folder + 'example.md');
    offer('DocBook (XML)', article + 'template.xml');
    offer(choose('DocBook example (XML)', 'DocBook-Beispiel (XML)'), article + 'example.xml');
    addLink(choose('Open template (HTML)', 'Vorlage öffnen (HTML)'), article + 'template.html');
    addLink(choose('Open example (HTML)', 'Beispiel öffnen (HTML)'), article + 'example.html');
}

function listTemplates() {
    const kind = publication.value;
    const drawing = ['mechanical', 'circuit', 'connectors'].includes(kind);
    edition.parentElement.hidden = drawing;
    paper.parentElement.hidden = !drawing;
    paperOrientation.parentElement.hidden = drawing || kind === 'slides';
    links.replaceChildren();
    if (drawing) drawingFiles(kind);
    else if (kind === 'slides') slides(edition.value);
    else documentFiles(kind, edition.value);
}

for (const select of [publication, edition, paper, paperOrientation, language]) {
    select.addEventListener('change', listTemplates);
}
listTemplates();
