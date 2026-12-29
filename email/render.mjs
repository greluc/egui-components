import { readFileSync } from 'node:fs';

function lines() {
    const source = new URL('signature.txt', import.meta.url);
    const values = readFileSync(source, 'utf8').trimEnd().split(/\r?\n/);
    if (values.length !== 3 || values.some(line => !line.trim() || /[<>&"]/.test(line))) {
        throw new Error('Expected three lines of plain, HTML-safe signature copy');
    }
    return values;
}

export function signature(tokens, mode) {
    const [person, sender, address] = lines();
    const palette = tokens.modes[mode];
    const background = palette.panel.$value.hex;
    const text = palette.text.$value.hex;
    const link = palette.accent.$value.hex;
    const mark = mode === 'dark' ? link : tokens.brand.field.$value.hex;
    return `<!doctype html>
<html lang="en-GB">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>${person} · ${sender}</title>
</head>
<body>
    <div style="font-family:'Noto Sans',Arial,sans-serif;font-size:16px;line-height:1.55;color:${text};background-color:${background};border-left:4px solid ${tokens.brand.highlight.$value.hex};padding:6px 12px;max-width:28em;overflow-wrap:anywhere">
        <strong style="font-weight:600">${person}</strong><br>
        <span style="font-weight:600;color:${mark};background-color:${background}">${sender}</span><br>
        <a style="color:${link};background-color:${background};text-decoration:underline" href="mailto:${address}">${address}</a>
    </div>
</body>
</html>
`;
}
