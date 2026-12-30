'use strict';

const byId = id => document.getElementById(id);
const navigation = fliederNavigation(document.body);
const arrange = fliederCommands(document.querySelector('.commands'), byId('more'), navigation);
const returnToList = fliederInspector(byId('records'), byId('details'), byId('back'));
const ranges = Array.from(document.querySelectorAll('input[type="range"]'), input =>
    fliederRange(input, document.querySelector('output[for="' + input.id + '"]'), '%'));
const text = Array.from(document.querySelectorAll('[data-de]'), element => [element, element.textContent]);
const names = Array.from(document.querySelectorAll('[data-name-de]'), element => [element, element.getAttribute('aria-label')]);
const choose = (english, german) => document.documentElement.lang === 'de-DE' ? german : english;

const records = [
    ['Access guide', 'Zugang', 6], ['Connections', 'Anschlüsse', 12], ['Departures', 'Abfahrten', 4],
    ['Directions', 'Wegbeschreibung', 10], ['Fares', 'Fahrpreise', 8], ['Facilities', 'Einrichtungen', 4],
    ['Maps', 'Karten', 16], ['Opening hours', 'Öffnungszeiten', 2], ['Routes', 'Strecken', 5],
    ['Timetable', 'Fahrplan', 12], ['Tickets', 'Fahrkarten', 9], ['Transfers', 'Umstiege', 4]
].map(([english, german, pages], index) => ({
    name: () => choose(english, german), id: 'D-' + (101 + index), pages,
    format: index % 3 ? 'A4' : 'A5', reviewed: index % 2 === 0
}));
let next = 101 + records.length;
const selected = new Set([records[1]]);
const sort = byId('sort').parentElement;
const filter = byId('filter');
const rows = byId('rows');
const controls = new Map();

function describe() {
    const selection = Array.from(selected);
    const count = selection.length;
    const visible = rows.querySelectorAll('tr:not([hidden])').length;
    byId('object').textContent = count === 1 ? selection[0].name() : choose(count + ' selected', count + ' ausgewählt');
    byId('reference').textContent = selection.map(record => record.id).join(', ');
    byId('pages').textContent = selection.reduce((sum, record) => sum + record.pages, 0);
    const formats = new Set(selection.map(record => record.format));
    byId('format').textContent = count === 0 ? '—' :
        formats.size === 1 ? selection[0].format : choose('Mixed', 'Unterschiedlich');
    const complete = selection.filter(record => record.reviewed).length;
    byId('reviewed').max = Math.max(1, count);
    byId('reviewed').value = complete;
    byId('progress-label').textContent = choose(complete + ' of ' + count + ' reviewed', complete + ' von ' + count + ' geprüft');
    byId('summary').textContent = choose(visible + ' visible · ' + count + ' selected', visible + ' sichtbar · ' + count + ' ausgewählt');
    byId('copy').disabled = !count;
    for (const id of ['remove', 'clear']) byId(id).setAttribute('aria-disabled', !count);
    byId('empty').hidden = visible > 0;
}

function select(record, active) {
    if (active) selected.add(record);
    else selected.delete(record);
    controls.get(record).setAttribute('aria-pressed', active);
}

function context(record, event) {
    event.preventDefault();
    if (!selected.has(record)) {
        for (const item of selected) select(item, false);
        select(record, true);
        describe();
    }
    navigation.open(byId('more'), false, controls.get(record));
}

function create(record) {
    const row = rows.insertRow();
    const cell = document.createElement('th');
    cell.scope = 'row';
    row.append(cell);
    const button = document.createElement('button');
    button.setAttribute('aria-pressed', selected.has(record));
    button.addEventListener('click', () => {
        select(record, !selected.has(record));
        describe();
    });
    row.addEventListener('contextmenu', event => context(record, event));
    button.addEventListener('keydown', event => {
        if (event.key === 'F10' && event.shiftKey) context(record, event);
    });
    cell.append(button);
    row.insertCell().textContent = record.id;
    row.insertCell().textContent = record.pages;
    controls.set(record, button);
    return button;
}

function refresh() {
    const collator = new Intl.Collator(document.documentElement.lang);
    const direction = sort.getAttribute('aria-sort') === 'ascending' ? 1 : -1;
    const query = filter.value.trim().toLocaleLowerCase(document.documentElement.lang);
    records.sort((a, b) => direction * collator.compare(a.name(), b.name()));
    for (const record of records) {
        const button = controls.get(record) ?? create(record);
        const row = button.closest('tr');
        button.textContent = record.name();
        button.setAttribute('aria-label', record.name() + ' ' + record.id);
        row.hidden = !(record.name() + ' ' + record.id).toLocaleLowerCase(document.documentElement.lang).includes(query);
        rows.append(row);
    }
    describe();
}

function showDrafts() {
    navigation.activate(byId('records-tab'));
    returnToList();
    navigation.activate(byId('drafts-tab'));
}

function change(action, affected) {
    const entry = document.createElement('li');
    entry.textContent = action.textContent.trim() + ' · ' + affected.map(record => record.id).join(', ');
    entry.lang = document.documentElement.lang;
    byId('changes').prepend(entry);
    refresh();
}

function add(sources) {
    showDrafts();
    filter.value = '';
    for (const record of selected) select(record, false);
    const inserted = sources.map(source => ({ ...source, id: 'D-' + next++, reviewed: false }));
    records.push(...inserted);
    for (const record of inserted) selected.add(record);
    change(byId('add'), inserted);
    controls.get(inserted[0]).focus();
}

const draft = { name: () => choose('New draft', 'Neuer Entwurf'), pages: 1, format: 'A4' };
for (const id of ['add', 'add-item']) byId(id).addEventListener('click', () => add([draft]));
byId('copy').addEventListener('click', () => add(Array.from(selected)));
byId('clear').addEventListener('click', () => {
    for (const record of selected) select(record, false);
    describe();
});
byId('remove').addEventListener('click', () => {
    byId('affected').textContent = Array.from(selected, row => row.name() + ' ' + row.id).join(', ');
    byId('confirm').returnValue = '';
    byId('confirm').showModal();
});
byId('confirm').addEventListener('close', event => {
    if (event.target.returnValue !== 'delete') return;
    const affected = Array.from(selected);
    for (const record of affected) {
        controls.get(record).closest('tr').remove();
        controls.delete(record);
        records.splice(records.indexOf(record), 1);
    }
    selected.clear();
    change(byId('remove'), affected);
    filter.focus();
});
byId('sort').addEventListener('click', () => {
    sort.setAttribute('aria-sort', sort.getAttribute('aria-sort') === 'ascending' ? 'descending' : 'ascending');
    refresh();
});
filter.addEventListener('input', refresh);
byId('show-list').addEventListener('click', showDrafts);
byId('show-history').addEventListener('click', () => navigation.activate(byId('history-tab')));
byId('show-settings').addEventListener('click', () => navigation.activate(byId('settings-tab')));
byId('how').addEventListener('click', () => byId('keyboard').showModal());
byId('mode').addEventListener('change', event => { document.documentElement.dataset.mode = event.target.value; });
byId('density').addEventListener('change', event => { document.body.dataset.density = event.target.value; });

function localise() {
    document.documentElement.lang = byId('language').value;
    for (const [element, english] of text) element.textContent = choose(english, element.dataset.de);
    for (const [element, english] of names) element.setAttribute('aria-label', choose(english, element.dataset.nameDe));
    filter.placeholder = filter.getAttribute('aria-label');
    for (const update of ranges) update();
    refresh();
    arrange();
}

byId('language').addEventListener('change', localise);
localise();
