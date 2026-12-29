'use strict';

const templates = document.getElementById('masters');
const links = templates.querySelector('.actions');
const edition = document.getElementById('edition');
const publication = document.getElementById('publication');
const paper = document.getElementById('paper');

function offer(label, path) {
    const link = document.createElement('a');
    link.textContent = label;
    link.href = path;
    link.download = '';
    links.append(link);
}

function listTemplates() {
    const kind = publication.value;
    const mode = edition.value;
    const drawing = ['mechanical', 'circuit', 'connectors'].includes(kind);
    const german = document.documentElement.lang === 'de-DE';
    edition.parentElement.hidden = drawing;
    paper.parentElement.hidden = !drawing;
    links.replaceChildren();
    if (drawing) {
        const base = '../drawings/' + paper.value + '/' + kind;
        offer('FreeCAD TechDraw (SVG)', base + '.svg');
        offer('CAD (DXF)', base + '.dxf');
        offer('Draw (OTG)', base + '.otg');
        offer('PDF', base + '.pdf');
        offer(german ? 'Beispiel (PDF)' : 'Example (PDF)', base + '-example.pdf');
        offer(german ? 'Druckvorlage (PDF)' : 'Print template (PDF)', base + '-light.pdf');
        offer(german ? 'Druckbeispiel (PDF)' : 'Print example (PDF)', base + '-example-light.pdf');
    } else if (kind === 'slides') {
        const base = '../presentations/flieder-' + mode;
        offer('PowerPoint (POTX)', base + '.potx');
        offer('Impress (OTP)', base + '.otp');
        offer(german ? 'Einzeldatei (HTML)' : 'Single file (HTML)', '../presentations/standalone.html');
    } else {
        const base = '../documents/' + kind + '/flieder-' + mode;
        offer('Word (DOTX)', base + '.dotx');
        offer('Writer (OTT)', base + '.ott');
        offer('PDF', base + '.pdf');
        offer('Markdown', '../documents/' + kind + '/template.md');
        offer('DocBook (XML)', '../documents/site/' + kind + '-template.xml');
    }
}

for (const select of [publication, edition, paper, document.getElementById('language')]) {
    select.addEventListener('change', listTemplates);
}
listTemplates();
