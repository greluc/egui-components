import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { paletteCss } from './palette.mjs';
import { signature } from '../email/render.mjs';

const root = new URL('../', import.meta.url);

function colour(hex) {
    const components = hex.slice(1).match(/../g).map(c => Number.parseInt(c, 16) / 255);
    return { $type: 'color', $value: { colorSpace: 'srgb', components, hex } };
}

export function readTokens() {
    const args = ['run', '--quiet', '--locked', '-p', 'flieder-design', '--example', 'tokens'];
    const values = execFileSync('cargo', args, { cwd: root, encoding: 'utf8' });
    const data = {
        $description: 'Flieder for greluc. Contract version 1. DTCG 2025.10.',
        type: {
            family: { $type: 'fontFamily', $value: ['Noto Sans', 'sans-serif'] },
            regular: { $type: 'fontWeight', $value: 400 },
            semibold: { $type: 'fontWeight', $value: 600 }
        },
        motion: {
            reduced: { $type: 'duration', $value: { value: 0, unit: 'ms' } }
        }
    };
    for (const row of values.trim().split(/\r?\n/)) {
        const [path, value] = row.split(' ');
        const keys = path.split('.');
        const role = keys.pop();
        let group = data;
        for (const key of keys) group = group[key] ??= {};
        if (role in group) throw new Error('Duplicate token ' + path);
        if (/^#[0-9A-F]{6}$/.test(value)) group[role] = colour(value);
        else if (/^\d+ms$/.test(value)) {
            group[role] = { $type: 'duration', $value: { value: Number.parseInt(value, 10), unit: 'ms' } };
        } else if (/^\d+(?:\.\d+)?(?:pt|mm)$/.test(value)) group[role] = Number.parseFloat(value);
        else if (/^\d+$/.test(value)) group[role] = dimension(Number(value));
        else throw new Error('Unknown token value in ' + row);
    }
    data.space = Object.fromEntries([4, 8, 12, 16, 24, 32, 48, 64].map(px => [px, dimension(px)]));
    data.type.body = dimension(16);
    return data;
}

function dimension(value) {
    return { $type: 'dimension', $value: { value, unit: 'px' } };
}

function documentLayout({ headings, sheetTitle, table }) {
    return {
        unit: 'pt',
        headings,
        contentsTitle: 'h1',
        sheetTitle: { ...sheetTitle, weight: 'semibold' },
        table: {
            ...table,
            heading: 'highlight',
            header: 'field',
            divider: 'divider',
            dark: { paper: 'canvas', stripe: 'panel' },
            light: { paper: 'panel', stripe: 'canvas' }
        }
    };
}

export function build({ document, ...resolved } = readTokens()) {
    const modes = Object.fromEntries(Object.entries(resolved.modes).map(([name, palette]) =>
        [name, {
            ...palette,
            neutral: resolved.neutralStatus[name],
            'document-paper': document.modes[name].paper,
            'document-stripe': document.modes[name].stripe
        }]));
    const web = { ...resolved, modes };
    return new Map([
        [new URL('tokens/flieder.tokens.json', root), JSON.stringify(resolved, null, 2) + '\n'],
        [new URL('tokens/document-layout.json', root), JSON.stringify(documentLayout(document), null, 2) + '\n'],
        [new URL('web/tokens.css', root), paletteCss(web)],
        [new URL('web/tokens-radio.css', root), paletteCss(web, 'radio')],
        [new URL('email/signature.html', root), signature(resolved, 'dark')],
        [new URL('email/signature-light.html', root), signature(resolved, 'light')]
    ]);
}

if (import.meta.main) {
    for (const [file, contents] of build()) writeFileSync(file, contents);
}
