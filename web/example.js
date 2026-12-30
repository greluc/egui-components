'use strict';

const byId = id => document.getElementById(id);
const navigation = fliederNavigation(document.body);
const arrange = fliederCommands(document.querySelector('.commands'), byId('more'), navigation);
const returnToList = fliederInspector(byId('split'), byId('details'), byId('back'));
const ranges = Array.from(document.querySelectorAll('input[type="range"]'), input =>
    fliederRange(input, document.querySelector('output[for="' + input.id + '"]'), '%'));
const text = Array.from(document.querySelectorAll('[data-de]'), element => [element, element.textContent]);
const names = Array.from(document.querySelectorAll('[data-name-de]'), element => [element, element.getAttribute('aria-label')]);
const choose = (english, german) => document.documentElement.lang === 'de-DE' ? german : english;

const records = [
    ['Access guide', 'Zugang', 6, [1, 1, -2, -2, 0, 0, 1]],
    ['Connections', 'Anschlüsse', 12, [2, -1, -1, 2, 2, -1, -1]],
    ['Departures', 'Abfahrten', 4, [-1, -1, 2, 2, 1, -2, -2]],
    ['Directions', 'Wegbeschreibung', 10, [2, 2, 0, 0, -2, -2, 0]],
    ['Fares', 'Fahrpreise', 8, [-1, 2, 2, 0, 0, -2, -2]],
    ['Facilities', 'Einrichtungen', 4, [-2, 1, 1, -2, -2, 1, 1]],
    ['Maps', 'Karten', 16, [1, -2, -2, 1, 1, -1, 2]],
    ['Opening hours', 'Öffnungszeiten', 2, [-1, -1, 1, 1, 1, -2, -2]],
    ['Routes', 'Strecken', 5, [2, -1, -1, 0, 2, 2, -1]],
    ['Timetable', 'Fahrplan', 12, [-2, -2, 1, 1, -1, -1, 2]],
    ['Tickets', 'Fahrkarten', 9, [1, 1, -1, -1, 2, 2, 0]],
    ['Transfers', 'Umstiege', 4, [0, -2, -2, 1, 1, 1, -2]]
].map(([english, german, pages, route], index) => ({
    route,
    name: () => choose(english, german), id: 'D-' + (101 + index), pages,
    format: index % 3 ? 'A4' : 'A5', reviewed: index % 2 === 0
}));
let next = 101 + records.length;
const selected = new Set([records[1]]);
const sort = byId('sort').parentElement;
const filter = byId('filter');
const reviewFilter = byId('review-filter');
const rows = byId('rows');
const controls = new Map();

function describe() {
    const selection = Array.from(selected);
    const count = selection.length;
    const visible = rows.querySelectorAll('tr:not([hidden])').length;
    byId('object').textContent = count === 1 ? selection[0].name() : choose(count + ' selected', count + ' ausgewählt');
    byId('reference').textContent = selection.map(record => record.id).join(', ');
    byId('preview').hidden = count !== 1;
    byId('preview').replaceChildren(...(count === 1 ? [routeGraphic(selection[0].route)] : []));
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
    const { card, table, rail, compare } = controls.get(record);
    for (const button of [card, table, rail, compare]) button.setAttribute('aria-pressed', active);
}

function showRecord(record) {
    for (const item of selected) select(item, false);
    select(record, true);
    describe();
}

function context(record, event) {
    event.preventDefault();
    if (!selected.has(record)) showRecord(record);
    navigation.open(byId('more'), false, event.currentTarget);
}

function element(tag, label, style) {
    const node = document.createElement(tag);
    if (label) node.textContent = label;
    if (style) node.className = style;
    return node;
}

function toggleSelection(record) {
    select(record, !selected.has(record));
    describe();
}

function recordButton(record, activate) {
    const button = element('button');
    button.dataset.record = record.id;
    button.addEventListener('click', () => activate(record));
    button.addEventListener('contextmenu', event => context(record, event));
    button.addEventListener('keydown', event => {
        if (event.key === 'F10' && event.shiftKey) context(record, event);
    });
    return button;
}

function create(record) {
    const row = rows.insertRow();
    const cell = element('th');
    cell.scope = 'row';
    row.append(cell);
    const table = recordButton(record, toggleSelection);
    row.addEventListener('click', event => {
        if (!table.contains(event.target)) toggleSelection(record);
    });
    cell.append(table);
    row.insertCell().textContent = record.id;
    row.insertCell().textContent = record.pages;
    row.insertCell().textContent = record.format;
    const review = row.insertCell();

    const rail = recordButton(record, item => {
        showRecord(item);
        if (!byId('details').hidden) byId('details').click();
    });
    const article = element('article', null, 'panel');
    const card = recordButton(record, showRecord);
    const actions = element('footer');
    const compare = element('button', null, 'plain');
    compare.dataset.compare = record.id;
    compare.addEventListener('click', () => toggleSelection(record));
    const details = element('button', null, 'plain');
    details.addEventListener('click', () => {
        showRecord(record);
        openSheet();
    });
    actions.append(compare, details);
    article.append(card, actions);
    const group = { article, card, rail, table, row, review, compare, details };
    controls.set(record, group);
    select(record, selected.has(record));
    return group;
}

function reviewName(record) {
    return record.reviewed ? choose('Reviewed', 'Geprüft') : choose('Pending', 'Offen');
}

function render(record) {
    const { article, card, rail, table, row, review, compare, details } = controls.get(record) ?? create(record);
    const name = record.name();
    const label = name + ' · ' + record.id;
    const status = element('span', reviewName(record), record.reviewed ? 'reviewed' : 'pending');
    const unit = record.pages === 1 ? choose(' page', ' Seite') : choose(' pages', ' Seiten');
    review.replaceChildren(status);
    table.replaceChildren(preview(record), element('strong', name));
    table.setAttribute('aria-label', label);
    rail.replaceChildren(preview(record), element('strong', name), ' ', element('span', record.id, 'secondary'));
    const summary = element('span', null, 'card-info');
    summary.append(element('span', record.id, 'eyebrow'), ' ', status.cloneNode(true), ' ', element('strong', name), ' ',
        element('span', record.format + ' · ' + record.pages + unit, 'secondary'));
    card.replaceChildren(preview(record), summary);
    compare.textContent = choose('Compare', 'Vergleichen');
    details.textContent = 'Details →';
    for (const action of [compare, details]) action.setAttribute('aria-label', action.textContent + ' · ' + label);
    rows.append(row);
    byId('rail').append(rail);
    byId('cards').append(article);
}

function refresh() {
    const language = document.documentElement.lang;
    const collator = new Intl.Collator(language);
    const direction = sort.getAttribute('aria-sort') === 'ascending' ? 1 : -1;
    records.sort((a, b) => direction * collator.compare(a.name(), b.name()));
    records.forEach(render);
    applyFilters();
}

function applyFilters() {
    const language = document.documentElement.lang;
    const query = filter.value.trim().toLocaleLowerCase(language);
    for (const record of records) {
        const matches = (record.name() + ' ' + record.id).toLocaleLowerCase(language).includes(query);
        const status = record.reviewed ? 'reviewed' : 'pending';
        const visible = matches && (reviewFilter.value === 'all' || reviewFilter.value === status);
        const { article, row, rail } = controls.get(record);
        for (const node of [article, row, rail]) node.hidden = !visible;
    }
    describe();
}

function openSheet() {
    navigation.activate(byId('sheet-tab'));
    if (!byId('details').hidden) byId('details').click();
    else byId('inspector').querySelector('.facts').focus();
}

byId('full-sheet').addEventListener('click', openSheet);
byId('compare').addEventListener('click', () => {
    const dialog = byId('comparison');
    const body = dialog.querySelector('tbody');
    body.replaceChildren();
    byId('compare-hint').hidden = selected.size >= 2;
    for (const record of selected) {
        const row = body.insertRow();
        const head = element('th', record.name() + ' · ' + record.id);
        head.scope = 'row';
        row.append(head);
        for (const value of [record.pages, record.format, reviewName(record)]) row.insertCell().textContent = value;
    }
    dialog.querySelector('table').hidden = !selected.size;
    dialog.showModal();
});
byId('comparison').addEventListener('close', () => byId('compare').focus());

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
    reviewFilter.value = 'all';
    for (const record of selected) select(record, false);
    const inserted = sources.map(source => ({ ...source, id: 'D-' + next++, reviewed: false }));
    records.push(...inserted);
    for (const record of inserted) selected.add(record);
    change(byId('add'), inserted);
    controls.get(inserted[0]).card.focus();
}

const draft = { name: () => choose('New draft', 'Neuer Entwurf'), pages: 1, format: 'A4', route: [0, 0, 0, 0, 0, 0, 0] };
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
        const { article, row, rail } = controls.get(record);
        for (const node of [article, row, rail]) node.remove();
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
filter.addEventListener('input', applyFilters);
reviewFilter.addEventListener('change', applyFilters);
document.querySelector('.panel-head [role="tablist"]').addEventListener('focusin', returnToList);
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
