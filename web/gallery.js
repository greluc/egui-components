'use strict';

const byId = id => document.getElementById(id);
const root = document.documentElement;
fliederInput(document.body);
const dialog = document.querySelector('dialog');
let returnFocus;
const title = byId('title');
const notes = byId('notes');
const edited = new Set();
const acknowledgement = byId('acknowledge');
const language = byId('language');
const translations = Array.from(document.querySelectorAll('[data-de]'), element =>
    ({ element, english: element.textContent, german: element.dataset.de }));
const choose = (english, german) => language.value === 'de-DE' ? german : english;
const colours = [
    ['field', 'Brand field', 'Markenfläche'],
    ['highlight', 'Lime on violet', 'Limette auf Violett'],
    ['on-field', 'Text on brand field', 'Text auf Markenfläche'],
    ['on-accent', 'Primary action text', 'Text der Primäraktion'],
    ['accent-fill', 'Primary action', 'Primäraktion'],
    ['primary-edge', 'Primary outline', 'Kontur der Primäraktion'],
    ['primary-hover', 'Primary hover', 'Primäraktion bei Zeigerkontakt'],
    ['primary-hover-edge', 'Hover and press outline', 'Kontur bei Zeigerkontakt und Druck'],
    ['primary-pressed', 'Primary pressed', 'Gedrückte Primäraktion'],
    ['header', 'Header', 'Kopfbereich'],
    ['frame', 'Frame', 'Rahmen'],
    ['divider', 'Divider', 'Trennlinie'],
    ['plot', 'Plot', 'Zeichenfläche'],
    ['grid', 'Grid', 'Raster'],
    ['nav-marker', 'Workspace underline', 'Unterstreichung für Arbeitsbereiche'],
    ['marker', 'Selection marker', 'Auswahlmarkierung'],
    ['accent', 'Application links and focus', 'Links und Fokus in Anwendungen'],
    ['document-heading', 'Document headings', 'Dokumentüberschriften'],
    ['document-link', 'Document links', 'Dokumentlinks'],
    ['canvas', 'Canvas', 'Hintergrund'],
    ['panel', 'Panel', 'Bereich'],
    ['control', 'Control', 'Bedienelement'],
    ['selection', 'Selection', 'Auswahl'],
    ['text', 'Text', 'Text'],
    ['secondary', 'Supporting text', 'Begleittext'],
    ['border', 'Boundary', 'Kontur'],
    ['success', 'Success', 'Erfolg'],
    ['warning', 'Warning', 'Warnung'],
    ['error', 'Error', 'Fehler']
];

function samples() {
    const swatches = document.querySelector('.swatches');
    const style = getComputedStyle(root);
    swatches.replaceChildren();
    for (const [role, english, german] of colours) {
        const group = document.createElement('div');
        const name = document.createElement('dt');
        const value = document.createElement('dd');
        name.textContent = choose(english, german);
        const variable = '--flieder-' + role;
        value.textContent = style.getPropertyValue(variable).trim();
        group.style.setProperty('--sample', value.textContent);
        group.append(name, value);
        swatches.append(group);
    }
}

function updateStatus() {
    const named = Boolean(title.value.trim());
    const count = Number(named) + Number(acknowledgement.checked);
    const status = byId('status');
    byId('progress').value = count;
    byId('count').textContent = choose(`${count} of 2 checks complete`, `${count} von 2 Prüfungen abgeschlossen`);
    status.parentElement.classList.toggle('complete', count === 2);
    const message = !named ? choose('Add a title.', 'Ergänze einen Titel.') :
        acknowledgement.checked ? choose('Ready for review.', 'Bereit zur Prüfung.') :
            choose('The directions still need checking.', 'Prüfe noch die Wegbeschreibung.');
    if (message !== status.textContent) status.textContent = message;
}

function revealError(input, error) {
    input.focus({ preventScroll: true });
    const field = input.closest('.field');
    const clearance = parseFloat(getComputedStyle(field).scrollMarginBlockStart);
    const top = window.visualViewport?.offsetTop ?? 0;
    const height = window.visualViewport?.height ?? document.documentElement.clientHeight;
    const start = field.getBoundingClientRect().top - top - clearance;
    const end = error.getBoundingClientRect().bottom - top - height;
    const limit = input.getBoundingClientRect().top - top - clearance;
    // Keep the focus ring visible even when the correction needs scrolling.
    window.scrollBy(0, Math.min(Math.floor(limit), Math.max(Math.floor(start), Math.ceil(end))));
}

function clearError() {
    byId('error').hidden = true;
    title.removeAttribute('aria-invalid');
    title.removeAttribute('aria-describedby');
}

function localise() {
    root.lang = language.value;
    for (const { element, english, german } of translations) element.textContent = choose(english, german);
    title.defaultValue = choose('Station access guide', 'Wegweiser für den Bahnhof');
    notes.defaultValue = choose('The lift is beside the ticket office.', 'Der Aufzug ist neben dem Fahrkartenschalter.');
    if (!edited.has(title)) title.value = title.defaultValue;
    if (!edited.has(notes)) notes.value = notes.defaultValue;
    samples();
    updateStatus();
}

function currentSection() {
    const target = location.hash || '#review';
    for (const link of document.querySelectorAll('.masthead nav a')) {
        if (link.hash === target) link.setAttribute('aria-current', 'location');
        else link.removeAttribute('aria-current');
    }
}

window.addEventListener('hashchange', currentSection);
currentSection();

function applyMode() {
    root.dataset.mode = byId('mode').value;
    samples();
}

byId('mode').addEventListener('change', applyMode);
language.addEventListener('change', localise);
for (const query of ['(prefers-color-scheme: light)', '(prefers-contrast: more)', '(forced-colors: active)', 'print']) {
    matchMedia(query).addEventListener('change', samples);
}
byId('review').addEventListener('input', event => {
    edited.add(event.target);
    if (title.value.trim()) clearError();
    updateStatus();
});
byId('review').addEventListener('reset', () => {
    clearError();
    edited.clear();
    requestAnimationFrame(updateStatus);
});
byId('review').addEventListener('submit', event => {
    event.preventDefault();
    if (!title.value.trim()) {
        title.setAttribute('aria-invalid', 'true');
        byId('error').hidden = false;
        title.setAttribute('aria-describedby', 'error');
        revealError(title, byId('error'));
        return;
    }
    byId('draft-title').textContent = title.value;
    byId('draft-notes').textContent = notes.value;
    byId('audience').textContent = document.querySelector('[name=audience]:checked + span').textContent;
    byId('draft-status').textContent = byId('status').textContent;
    returnFocus = document.activeElement === title ? title : byId('preview');
    dialog.showModal();
    dialog.scrollTop = 0;
});
dialog.addEventListener('close', () => returnFocus.focus());
applyMode();
localise();
