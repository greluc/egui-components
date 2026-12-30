import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { build } from './export.mjs';

const data = JSON.parse(readFileSync(new URL('flieder.tokens.json', import.meta.url), 'utf8'));
assert.equal(data.brand.highlight.$value.hex, '#B2EC5E');
for (const [mode, palette] of Object.entries(data.modes)) {
    const contrast = mode.endsWith('-contrast');
    const dark = mode === 'dark';
    const fill = contrast ? data.brand.field.$value.hex : dark ? '#B2EC5E' : '#40216D';
    assert.equal(palette['accent-fill'].$value.hex, fill);
    assert.equal(palette['on-accent'].$value.hex, dark ? '#152305' : '#FFFFFF');
    assert.equal(palette['primary-hover'].$value.hex, dark ? '#C5F789' : '#522E81');
    assert.equal(palette['primary-pressed'].$value.hex, dark ? '#98D448' : '#2C144E');
    assert.deepEqual(palette['nav-marker'], dark ? data.brand.highlight : palette.accent);
    const luminance = role => {
        const [r, g, b] = palette[role].$value.components.map(channel =>
            channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4);
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const check = (foreground, background, minimum) => {
        const colours = [foreground, background].map(luminance);
        const ratio = (Math.max(...colours) + 0.05) / (Math.min(...colours) + 0.05);
        assert.ok(ratio >= minimum, [mode, foreground, background, ratio].join(' '));
    };
    const heading = palette['document-heading'];
    assert.equal(heading?.$value.hex, mode.startsWith('dark') ? '#BD75FF' : '#6720B0', mode);
    assert.notDeepEqual(heading, palette.text);
    assert.notDeepEqual(heading, palette.accent);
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

for (const [file, contents] of build()) {
    if (file.pathname.endsWith('.css')) {
        assert.match(contents, /--flieder-document-heading: CanvasText;/);
        assert.match(contents, /--flieder-document-link: LinkText;/);
    }
    assert.equal(readFileSync(file, 'utf8').replaceAll('\r\n', '\n'), contents,
        'Regenerate ' + file.pathname + ' with node tokens/export.mjs');
}
