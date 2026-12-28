import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { build } from './export.mjs';

for (const [file, contents] of build()) {
    assert.equal(readFileSync(file, 'utf8').replaceAll('\r\n', '\n'), contents,
        'Regenerate ' + file.pathname + ' with node tokens/export.mjs');
}
