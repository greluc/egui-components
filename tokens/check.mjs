import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { build } from './export.mjs';

const data = JSON.parse(readFileSync(new URL('flieder.tokens.json', import.meta.url), 'utf8'));
assert.equal(data.brand.highlight.$value.hex, '#B2EC5E');
for (const palette of Object.values(data.modes)) {
    assert.deepEqual(palette['accent-fill'], data.brand.highlight);
    assert.deepEqual(palette['on-accent'], data.brand.field);
}

for (const [density, action, tool, label] of [
    ['compact', 32, 28, 13], ['comfortable', 36, 32, 14], ['touch', 48, 48, 16]
]) {
    const sizes = data.controls?.[density];
    assert.ok(sizes, density + ' control metrics');
    assert.equal(sizes.label.$value.value, label);
    for (const role of ['action', 'toolbar', 'text-segment', 'numeric-segment', 'search', 'table-row']) {
        const height = ['action', 'search'].includes(role) ? action : tool;
        assert.equal(sizes[role].visual.$value.value, height);
        assert.equal(sizes[role].target.$value.value, Math.max(height, data.target[density].$value.value));
    }
}

for (const [file, contents] of build()) {
    assert.equal(readFileSync(file, 'utf8').replaceAll('\r\n', '\n'), contents,
        'Regenerate ' + file.pathname + ' with node tokens/export.mjs');
}
