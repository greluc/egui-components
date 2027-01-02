import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { build, readTokens } from './export.mjs';

const data = JSON.parse(readFileSync(new URL('flieder.tokens.json', import.meta.url), 'utf8'));
const layout = JSON.parse(readFileSync(new URL('document-layout.json', import.meta.url), 'utf8'));
const source = readTokens();
assert.equal(layout.unit, 'pt');
const title = layout.sheetTitle;
assert.deepEqual(title, { sizePt: 20, lineHeightPt: 30, gapMm: 3, reservedMm: 14, weight: 'semibold' });
assert.ok(title.lineHeightPt * 25.4 / 72 + title.gapMm <= title.reservedMm);
assert.equal(data.type[title.weight].$value, 600);
assert.equal(layout.table.rule, 0.75, 'Table rules must print at least 0.25 mm wide');
assert.deepEqual(Object.keys(layout.headings).sort(), ['h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'title']);
assert.equal(layout.contentsTitle, 'h1');
assert.deepEqual(source.document.contents, layout.headings[layout.contentsTitle], 'Contents spacing');
assert.deepEqual(Object.keys(source.document.modes).sort(), Object.keys(data.modes).sort());
assert.equal(data.brand.highlight.$value.hex, '#B2EC5E');
for (const [mode, palette] of Object.entries(data.modes)) {
    const status = data.neutralStatus[mode];
    for (const role of ['error', 'success', 'warning']) {
        assert.equal(status[role].$type, 'color', mode + ' neutral ' + role);
    }
    const label = mode === 'light-contrast';
    assert.equal(status['error-mark']?.$value.hex, label ? '#FF8C80' : undefined);
    assert.equal(status['error-surface']?.$value.hex, label ? '#000000' : undefined);
    const table = layout.table;
    const { paper, stripe } = table[mode.startsWith('dark') ? 'dark' : 'light'];
    assert.deepEqual(source.document.modes[mode], {
        heading: data.brand[table.heading],
        header: data.brand[table.header],
        text: palette.text,
        paper: palette[paper],
        stripe: palette[stripe],
        divider: palette[table.divider],
        firstRow: palette[paper],
        secondRow: palette[stripe]
    }, mode + ' document table');
    const contrast = mode.endsWith('-contrast');
    const dark = mode === 'dark';
    const fill = contrast ? data.brand.field.$value.hex : dark ? '#B2EC5E' : '#40216D';
    assert.equal(palette['accent-fill'].$value.hex, fill);
    assert.equal(palette['on-accent'].$value.hex, dark ? '#152305' : '#FFFFFF');
    assert.equal(palette['primary-hover'].$value.hex, dark ? '#C5F789' : '#522E81');
    assert.equal(palette['primary-pressed'].$value.hex, dark ? '#98D448' : '#2C144E');
    assert.deepEqual(palette['nav-marker'], dark ? data.brand.highlight : palette.accent);
    const luminance = token => {
        const [r, g, b] = token.$value.components.map(channel =>
            channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4);
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const check = (foreground, background, minimum, inks = palette, fills = palette) => {
        const colours = [luminance(inks[foreground]), luminance(fills[background])];
        const ratio = (Math.max(...colours) + 0.05) / (Math.min(...colours) + 0.05);
        assert.ok(ratio >= minimum, [mode, foreground, background, ratio].join(' '));
    };
    if (label) check('error-mark', 'error-surface', 7, status, status);
    const heading = palette['document-heading'];
    assert.equal(heading?.$value.hex, mode.startsWith('dark') ? '#BD75FF' : '#6720B0', mode);
    assert.notDeepEqual(heading, palette.text);
    const accent = mode === 'dark-contrast' ? '#C383FF' : mode === 'dark' ? '#BD75FF' : '#6720B0';
    assert.equal(palette.accent.$value.hex, accent, mode);
    assert.deepEqual(palette.marker, palette.accent);
    const link = palette['document-link'];
    assert.equal(link?.$value.hex, mode.startsWith('dark') ? '#59B3FF' : '#154E96', mode);
    assert.notDeepEqual(link, heading);
    assert.notDeepEqual(link, palette.text);
    for (const paper of ['canvas', 'panel']) {
        for (const ink of ['document-heading', 'document-link']) check(ink, paper, contrast ? 7 : 4.5);
    }
    for (const fill of ['accent-fill', 'primary-hover', 'primary-pressed']) {
        check('on-accent', fill, contrast ? 7 : 4.5);
    }
    for (const surface of ['canvas', 'header', 'panel', 'control', 'selection', 'plot']) {
        for (const role of ['accent', 'secondary', 'text', 'success', 'warning', 'error']) {
            check(role, surface, contrast ? 7 : 4.5);
        }
        for (const role of ['success', 'warning', 'error']) check(role, surface, contrast ? 7 : 4.5, status);
        if (label) check('error-surface', surface, 3, status);
        for (const edge of ['nav-marker', 'marker', 'border', 'primary-edge', 'primary-hover-edge']) {
            check(edge, surface, 3);
        }
    }
}

assert.equal(data.motion.standard.$value.value, 120);
for (const [key, width] of Object.entries({ radius: 2, 'tab-workspace': 3, 'tab-panel': 3, inspector: 3, 'row-marker': 4 })) {
    assert.equal(data.shape[key].$value.value, width, key);
}

for (const [key, width] of Object.entries({gap: 20, caption: 12, inset: 24, min: 340, max: 456, limit: 1800})) {
    assert.equal(data.workspace[key].$value.value, width, key);
}
assert.equal(data.type['ui-title'].$value.value, 36);
assert.equal(data.type['ui-detail'].$value.value, 30);

for (const [density, action, tool, workspace, panel, label] of [
    ['compact', 32, 28, 26, 24, 13], ['comfortable', 36, 32, 32, 28, 14], ['touch', 48, 48, 36, 32, 16]
]) {
    const sizes = data.controls?.[density];
    assert.ok(sizes, density + ' control metrics');
    assert.equal(sizes.label.$value.value, label);
    for (const [role, height] of Object.entries({
        action, toolbar: tool, 'workspace-tab': workspace, 'panel-tab': panel,
        'text-segment': tool, 'numeric-segment': tool, search: action, 'table-row': tool
    })) {
        assert.equal(sizes[role].visual.$value.value, height);
        assert.equal(sizes[role].target.$value.value, Math.max(height, data.target[density].$value.value));
    }
}

for (const [file, contents] of build(source)) {
    if (file.pathname.endsWith('.css')) {
        assert.match(contents, /--flieder-document-heading: CanvasText;/);
        assert.match(contents, /--flieder-document-link: LinkText;/);
        assert.match(contents, /--flieder-document-paper: Canvas;/);
        assert.match(contents, /--flieder-document-stripe: Canvas;/);
    }
    assert.equal(readFileSync(file, 'utf8').replaceAll('\r\n', '\n'), contents,
        'Regenerate ' + file.pathname + ' with node tokens/export.mjs');
}
