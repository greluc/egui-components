const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const path = require('node:path');
const { brand, modes } = require('../../tokens/flieder.tokens.json');

const css = readFileSync(path.resolve(__dirname, '../tokens-radio.css'), 'utf8');
const components = readFileSync(path.resolve(__dirname, '../flieder.css'), 'utf8');
const system = {
    header: 'Canvas', frame: 'CanvasText', divider: 'CanvasText', plot: 'Canvas', grid: 'GrayText',
    marker: 'Highlight', 'nav-marker': 'Highlight', 'primary-edge': 'ButtonText', 'primary-hover': 'Highlight',
    'primary-hover-edge': 'ButtonText', 'primary-pressed': 'Highlight',
    'document-paper': 'Canvas', 'document-stripe': 'Canvas',
    canvas: 'Canvas', panel: 'Canvas', control: 'ButtonFace', selection: 'ButtonFace',
    text: 'CanvasText', secondary: 'CanvasText', border: 'ButtonText', accent: 'LinkText',
    'accent-fill': 'Highlight', 'on-accent': 'HighlightText', field: 'Canvas', 'on-field': 'CanvasText', highlight: 'CanvasText',
    warning: 'CanvasText', error: 'CanvasText', success: 'CanvasText'
};

async function palette(page, mode, print = false) {
    const expected = mode === 'system' ? system : Object.fromEntries(Object.entries({ ...brand, ...modes[mode] })
        .map(([key, token]) => [key, token.$value.hex]));
    if (print && mode === 'light') expected.canvas = expected.panel;
    const actual = await page.evaluate(roles => {
        const style = getComputedStyle(document.documentElement);
        return {
            colours: Object.fromEntries(roles.map(role => [role, style.getPropertyValue('--flieder-' + role).trim()])),
            supported: CSS.supports('forced-color-adjust', 'auto'),
            adjustment: getComputedStyle(document.body).getPropertyValue('forced-color-adjust')
        };
    }, Object.keys(expected));
    assert.deepEqual(actual.colours, expected, mode);
    assert.equal(actual.adjustment, actual.supported ? 'auto' : '',
        'the browser can override colours in ' + mode);
}

async function printedPage(page, mode, forcedColors) {
    await page.emulateMedia({ media: 'print', forcedColors });
    await palette(page, mode, true);
    const { backgrounds, forced, supported, canvas } = await page.evaluate(() => ({
        backgrounds: [document.documentElement, document.body].map(element => getComputedStyle(element).backgroundColor),
        forced: matchMedia('(forced-colors: active)').matches,
        supported: CSS.supports('forced-color-adjust', 'auto'),
        canvas: getComputedStyle(document.querySelector('#canvas')).backgroundColor
    }));
    assert.equal(forced, forcedColors === 'active');
    const channels = modes[mode].canvas.$value.components.map(channel => Math.round(channel * 255));
    const paper = mode === 'light' ? 'rgb(255, 255, 255)' : 'rgb(' + channels.join(', ') + ')';
    const expected = forced && supported ? canvas : paper;
    assert.deepEqual(backgrounds, [expected, expected], mode + ' print with forced colours ' + forcedColors);
}

function options(group, values) {
    return values.map((value, index) => `<label>
        <input type="radio" name="${group}" value="${value}" ${index ? '' : 'checked'}>${value}
    </label>`).join('');
}

function picker(screen, paper, fixed = '') {
    return `<!doctype html>
        <html data-flieder-forced-colors="system-screen" ${fixed}>
        <style>${css}\n${components}</style>
        <body class="flieder">
        <div id="canvas" style="background-color: Canvas"></div>
        ${options('scheme', screen)}
        ${paper}`;
}

async function choices(browser, javaScriptEnabled, paper, values) {
    const page = await browser.newPage({ offline: true, javaScriptEnabled });
    page.setDefaultTimeout(5000);
    await page.emulateMedia({ forcedColors: 'active', colorScheme: 'dark' });
    const form = picker(['system', ...Object.values(values)], options(paper, Object.values(values)));
    await page.setContent(form + `<script>document.querySelector('[name=scheme][value=light]').checked = true;</script>`);
    await palette(page, javaScriptEnabled ? 'light' : 'system');
    for (const [screenMode, screenValue] of Object.entries({ ...values, system: 'system' })) {
        await page.check(`[name=scheme][value="${screenValue}"]`);
        await palette(page, screenMode);
        for (const [printMode, printValue] of Object.entries(values)) {
            await page.check(`[name="${paper}"][value="${printValue}"]`);
            await printedPage(page, printMode, 'none');
            await printedPage(page, printMode, 'active');
            await page.emulateMedia({ media: 'screen' });
            await palette(page, screenMode);
        }
    }
    await page.emulateMedia({ forcedColors: 'none', colorScheme: 'dark', contrast: 'no-preference' });
    await palette(page, 'dark');
    await page.emulateMedia({ forcedColors: 'active' });
    await palette(page, 'system');
    await page.close();
}

module.exports = async function forcedColours(browser) {
    const defaults = await browser.newPage({ offline: true });
    await defaults.emulateMedia({ forcedColors: 'active' });
    await defaults.setContent(`<!doctype html>
        <html data-print="light">
        <style>${css}</style>
        ${options('scheme', ['dark', 'system'])}`);
    await palette(defaults, 'system');
    await defaults.emulateMedia({ media: 'print' });
    await palette(defaults, 'system');
    await defaults.emulateMedia({ forcedColors: 'none' });
    await palette(defaults, 'light');
    await defaults.setContent(picker(['light'], options('print', ['follow'])));
    await printedPage(defaults, 'light', 'none');
    await defaults.setContent(picker(['dark'], options('print', ['dark']), 'data-print="light"'));
    await printedPage(defaults, 'light', 'none');
    await defaults.close();
    for (const javaScriptEnabled of [false, true]) {
        await choices(browser, javaScriptEnabled, 'print', {
            dark: 'dark', light: 'light', 'dark-contrast': 'dark-contrast', 'light-contrast': 'light-contrast'
        });
        await choices(browser, javaScriptEnabled, 'paper', {
            dark: 'dark', light: 'light', 'dark-contrast': 'contrast-dark', 'light-contrast': 'contrast-light'
        });
    }
};
