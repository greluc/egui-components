const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const path = require('node:path');
const { chromium, firefox, webkit } = require('playwright');

const audit = require('./audit.cjs');
const radio = require('./radio.cjs');
const input = require('./input.cjs');
const workspace = require('./workspace.cjs');
const status = require('./status.cjs');
const noColourScheme = require('./no-colour-scheme.cjs');

const { modes: palettes, brand } = require('../../tokens/flieder.tokens.json');
const rgb = token => 'rgb(' + token.$value.components.map(x => Math.round(x * 255)).join(', ') + ')';
const gallery = pathToFileURL(path.resolve(__dirname, '../index.html')).href;
const modes = ['dark', 'light', 'dark-contrast', 'light-contrast'];
const widths = [320, 390, 600, 768, 840, 1024, 1440, 1920, 3840, 5120];

async function layout(page, mode, width) {
    await page.setViewportSize({ width, height: width < 600 ? 740 : 1000 });
    await page.selectOption('#mode', mode);
    await page.evaluate(() => document.fonts.ready);
    const metrics = await page.evaluate(() => {
        const root = document.documentElement;
        const targets = document.querySelectorAll('button, select, input:not([type=checkbox], [type=radio]), .option, nav a, summary, .actions a');
        return {
            overflow: root.scrollWidth - root.clientWidth,
            undersized: Array.from(targets).filter(node => {
                const rect = node.getBoundingClientRect();
                return rect.width && Math.min(rect.width, rect.height) < 47.99;
            }).map(node => node.outerHTML.slice(0, 85)),
            mode: root.dataset.mode
        };
    });
    assert.deepEqual(metrics, { overflow: 0, undersized: [], mode }, mode + ' at ' + width);
}

async function exercise(page) {
    await page.click('nav a[href="#roles"]');
    await page.waitForSelector('nav [aria-current=location][href="#roles"]');
    await page.click('nav a[href="#review"]');
    await page.waitForSelector('nav [aria-current=location][href="#review"]');
    const field = page.locator('#title');
    assert.equal(await field.getAttribute('aria-describedby'), null);
    await page.fill('#title', '  ');
    await page.locator('#preview').tap();
    assert.equal(await page.locator('#title:focus[aria-invalid=true]').count(), 1);
    assert.equal(await field.getAttribute('aria-describedby'), 'error');
    await page.fill('#title', 'مشروع 12 · 資料 ' + 'Überprüfung'.repeat(12));
    assert.equal(await field.getAttribute('aria-describedby'), null);
    await page.fill('#notes', 'The lift is beside the ticket office.');
    await page.selectOption('#language', 'de-DE');
    assert.ok(await page.getByRole('link', { name: 'greluc-Logo (SVG)' }).isVisible());
    assert.ok(await page.getByRole('link', { name: 'LucWerk-Bildzeichen (SVG)' }).isVisible());
    assert.ok(await page.getByRole('link', { name: 'LucWerk 16 px auf Violett (SVG)' }).isVisible());
    assert.equal(await page.inputValue('#notes'), 'The lift is beside the ticket office.');
    assert.match(await page.inputValue('#title'), /資料/);
    await page.focus('#preview');
    await page.keyboard.press('Enter');
    await page.waitForSelector('dialog[open]');
    assert.equal(await page.evaluate(() => document.body.scrollWidth <= innerWidth), true);
    await page.keyboard.press('Escape');
    await page.waitForSelector('dialog[open]', { state: 'hidden' });
    assert.equal(await page.locator('#preview:focus').count(), 1);
    await page.fill('#notes', 'A long note.\n'.repeat(60));
    await field.focus();
    await page.keyboard.press('Enter');
    await page.waitForSelector('dialog[open]');
    assert.equal(await page.locator('dialog').evaluate(node => node.scrollTop), 0);
    assert.equal(await page.locator('#preview-title:focus').count(), 1);
    await page.keyboard.press('Escape');
    await page.waitForSelector('dialog[open]', { state: 'hidden' });
    assert.equal(await field.evaluate(node => node === document.activeElement), true);
    const alternate = page.locator('.option').nth(1);
    await alternate.tap({ position: { x: 8, y: 4 } });
    assert.equal(await alternate.locator('input').isChecked(), true, 'full radio label is tappable');
    await page.locator('#acknowledge').check();
    await page.focus('#acknowledge');
    await page.keyboard.press('Space');
    assert.equal(await page.isChecked('#acknowledge'), false);
    await page.locator('#reset').click();
    assert.equal(await page.inputValue('#title'), 'Wegweiser für den Bahnhof');
    assert.equal(await page.inputValue('#notes'), 'Der Aufzug ist neben dem Fahrkartenschalter.');
    assert.equal(await page.locator('#progress').evaluate(el => el.value), 1);
}

async function identities(page) {
    const masthead = page.locator('.masthead');
    const logo = masthead.getByRole('img', { name: 'LucWerk' });
    assert.equal(await logo.getAttribute('src'), '../brand/marks/lucwerk/logo-on-violet.svg');
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        for (const selector of ['.signature img', '.signatures']) {
            const field = await page.locator(selector).evaluate(node => getComputedStyle(node).backgroundColor);
            assert.equal(field, rgb(brand.field), mode + ' logo field');
        }
    }
    await page.selectOption('#mode', 'system');
    const missized = await page.locator('.signature img, #marks .signatures img').evaluateAll(images =>
        images.filter(image => {
            const style = getComputedStyle(image);
            const width = parseFloat(style.width) - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
            const height = parseFloat(style.height) - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
            return !width || !height || !image.naturalHeight
                || Number(image.getAttribute('width')) !== image.naturalWidth
                || Number(image.getAttribute('height')) !== image.naturalHeight
                || Math.abs(width - height * image.naturalWidth / image.naturalHeight) >= 1;
        }).map(image => image.getAttribute('src')));
    assert.deepEqual(missized, [], 'logo dimensions and rendered proportions');
    const sender = masthead.getByText('LucWerk', { exact: true });
    assert.equal(await sender.isVisible(), false);
    for (const media of [{ media: 'print' }, { media: 'screen', forcedColors: 'active' }]) {
        await page.emulateMedia(media);
        assert.equal(await logo.isVisible(), false);
        assert.ok(await sender.isVisible());
    }
    await page.emulateMedia({ media: 'screen', forcedColors: 'none' });
    assert.ok(await logo.isVisible());
    const files = await page.locator('#marks a').evaluateAll(nodes => nodes.map(node => node.href));
    for (const name of ['greluc', 'lucwerk']) {
        assert.ok(files.some(url => url.endsWith('/' + name + '/logo-on-light.svg')), name);
        assert.ok(files.some(url => url.endsWith('/' + name + '/symbol-black.svg')), name);
    }
    const small = page.getByRole('link', { name: 'LucWerk 16 px on violet (SVG)' });
    assert.equal(await small.getAttribute('href'), '../brand/marks/lucwerk/symbol-16-on-violet.svg');
    const previews = await page.locator('#marks .signatures img').evaluateAll(images =>
        images.map(image => image.naturalWidth > 0 && image.getAttribute('src')));
    assert.deepEqual(previews, ['../brand/marks/greluc/logo-on-violet.svg',
        '../brand/marks/lucwerk/logo-on-violet.svg']);
    const example = await page.locator('#marks > img').evaluate(image => image.src);
    assert.ok(files.includes(example), 'the illustration links to its full-size source');
    for (const file of files) assert.ok(require('node:fs').statSync(new URL(file)).size > 0, file);
}

async function downloads(page) {
    assert.equal(await page.inputValue('#edition'), 'dark');
    assert.ok((await page.locator('#masters a').first().getAttribute('href')).endsWith('flieder-dark.potx'));
    await page.selectOption('#publication', 'report');
    assert.equal(await page.locator('#masters a[href$=".pdf"]').first().getAttribute('href'), '../documents/report/flieder-dark.pdf');
    assert.equal(await page.isVisible('#orientation'), true, 'documents offer both orientations');
    const files = new Set();
    for (const kind of ['slides', 'report', 'technical', 'guide', 'mechanical', 'circuit', 'connectors']) {
        await page.selectOption('#publication', kind);
        const drawing = ['mechanical', 'circuit', 'connectors'].includes(kind);
        const article = !drawing && kind !== 'slides';
        assert.equal(await page.isVisible('#paper'), drawing);
        assert.equal(await page.isVisible('#edition'), !drawing);
        assert.equal(await page.isVisible('#orientation'), article);
        for (const orientation of article ? ['portrait', 'landscape'] : [null]) {
            if (article) await page.selectOption('#orientation', orientation);
            for (const variant of drawing ? ['a4', 'a4-landscape', 'a3'] : modes) {
                await page.selectOption(drawing ? '#paper' : '#edition', variant);
                const urls = await page.locator('#masters a').evaluateAll(nodes => nodes.map(n => n.href));
                assert.equal(urls.length, drawing ? 10 : article ? 12 : 5);
                assert.equal(await page.locator('#masters a:not([download])').count(), article ? 2 : 0);
                for (const url of urls) {
                    const file = new URL(url);
                    assert.ok(require('node:fs').statSync(file).size > 0, url);
                    if (drawing) assert.ok(url.includes('/drawings/' + variant + '/' + kind), url);
                    if (article && /\.(dotx|docx|ott|odt|pdf)$/.test(url)) {
                        const suffix = orientation === 'landscape' ? '-landscape' : '';
                        assert.ok(url.includes('-' + variant + suffix + '.'), url);
                    }
                    files.add(url);
                }
            }
        }
    }
    assert.equal(files.size, 269, 'distinct templates, examples and articles');
    await page.selectOption('#publication', 'slides');
}

async function keyboardFocus(page, mode, size) {
    await page.mouse.move(0, 0);
    await page.evaluate(value => { document.documentElement.style.fontSize = value; }, size);
    await page.focus('#acknowledge');
    await page.keyboard.press('Tab');
    const outline = await page.locator('#preview:focus-visible').evaluate(node => {
        const style = getComputedStyle(node);
        const box = node.getBoundingClientRect();
        const width = parseFloat(style.outlineWidth);
        const gap = parseFloat(style.outlineOffset);
        return {
            width, gap, colour: style.outlineColor, edge: style.borderTopColor,
            fits: box.left >= width + gap && box.right + width + gap <= innerWidth
        };
    });
    const label = mode + ' keyboard focus at ' + size;
    assert.ok(outline.fits && outline.width >= 2 && outline.gap >= 1, label);
    assert.equal(outline.colour, rgb(palettes[mode].accent), label);
    assert.equal(outline.edge, rgb(palettes[mode]['primary-edge']), label);
}

async function invalidField(page) {
    await page.selectOption('#language', 'de-DE');
    await page.fill('#title', '');
    for (const [width, height, size] of [[800, 600, '100%'], [400, 300, '200%'], [400, 300, '300%']]) {
        await page.setViewportSize({ width, height });
        await page.evaluate(value => { document.documentElement.style.fontSize = value; }, size);
        await page.focus('#preview');
        await page.keyboard.press('Enter');
        const rect = await page.locator('#title:focus-visible').evaluate(node => {
            const style = getComputedStyle(node);
            const clearance = parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth);
            const box = node.getBoundingClientRect();
            const error = document.querySelector('#error').getBoundingClientRect();
            return { top: box.top - clearance, bottom: box.bottom + clearance, end: error.bottom };
        });
        assert.ok(rect.top >= 0 && rect.bottom <= height, 'focused field remains in view at ' + size);
        if (rect.end - rect.top <= height) assert.ok(rect.end <= height, 'show the whole correction');
        await page.locator('#error').evaluate(node => node.scrollIntoView({ block: 'end' }));
        const end = await page.locator('#error').evaluate(node => node.getBoundingClientRect().bottom);
        assert.ok(end <= height + 1, 'last line of the correction stays reachable');
    }
}

async function controlColours(browser) {
    const page = await browser.newPage({ reducedMotion: 'reduce' });
    await page.goto(gallery);
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        await page.setViewportSize({ width: 1280, height: 800 });
        await keyboardFocus(page, mode, '100%');
        await page.setViewportSize({ width: 320, height: 800 });
        for (const size of ['150%', '200%']) await keyboardFocus(page, mode, size);
        const header = await page.locator('.masthead').evaluate(node => getComputedStyle(node).backgroundColor);
        assert.equal(header, rgb(palettes[mode].header), mode + ' neutral header');
        for (const id of ['language', 'mode']) {
            const select = page.locator('#' + id);
            await select.hover();
            const edge = await select.evaluate(node => getComputedStyle(node).borderTopColor);
            assert.equal(edge, rgb(palettes[mode].text), mode + ' hover');
        }
    }
    await invalidField(page);
    await page.close();
}

async function pointer(browser) {
    const page = await browser.newPage({ colorScheme: 'dark', contrast: 'more' });
    await page.goto(gallery);
    const token = name => page.evaluate(n => getComputedStyle(document.documentElement)
        .getPropertyValue('--flieder-' + n).trim(), name);
    assert.equal(await token('canvas'), '#000000');
    await page.emulateMedia({ colorScheme: 'light', contrast: 'more' });
    assert.equal(await token('canvas'), '#FFFFFF');
    assert.equal(await page.inputValue('#mode'), 'system');
    await page.emulateMedia({ media: 'print' });
    assert.equal(await token('canvas'), '#000000', 'print keeps increased contrast');
    await page.emulateMedia({ contrast: 'no-preference', media: 'print' });
    assert.equal(await token('canvas'), palettes.dark.canvas.$value.hex, 'dark default for PDF output');
    await page.emulateMedia({ media: 'screen' });
    assert.equal(await token('canvas'), palettes.light.canvas.$value.hex, 'light system setting');
    await page.emulateMedia({ colorScheme: 'dark' });
    assert.equal(await token('canvas'), palettes.dark.canvas.$value.hex, 'live system switch');
    await page.emulateMedia({ colorScheme: 'light', contrast: 'more' });
    const button = page.locator('#preview');
    await page.fill('#title', '');
    await button.click();
    await page.hover('#title');
    await page.locator('#title').evaluate(el => Promise.all(el.getAnimations().map(anim => anim.finished)));
    const edge = await page.locator('#title').evaluate(el => getComputedStyle(el).borderTopColor);
    assert.equal(edge, await page.locator('#error').evaluate(el => getComputedStyle(el).color));
    await page.fill('#title', 'Review');
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        const inspect = async (fill, edge) => {
            const actual = await button.evaluate(async node => {
                await Promise.all(node.getAnimations().map(anim => anim.finished));
                const style = getComputedStyle(node);
                return [style.backgroundColor, style.borderTopColor, style.color];
            });
            assert.deepEqual(actual, [fill, edge, 'on-accent'].map(role => rgb(palettes[mode][role])), mode + ' ' + fill);
        };
        await page.mouse.move(0, 0);
        await inspect('accent-fill', 'primary-edge');
        await button.hover();
        await inspect('primary-hover', 'primary-hover-edge');
        await page.mouse.down();
        await inspect('primary-pressed', 'primary-hover-edge');
        await page.mouse.move(0, 0);
        await page.mouse.up();
        const chosen = await token('canvas');
        await page.emulateMedia({ media: 'print' });
        assert.equal(await token('canvas'), chosen, mode + ' print honours the chosen mode');
        const samples = await page.locator('.swatches div').evaluateAll(nodes => nodes.map(node =>
            node.style.getPropertyValue('--sample') === node.querySelector('dd').textContent));
        assert.equal(samples.length, Object.keys({ ...brand, ...palettes[mode] }).length);
        assert.ok(samples.every(Boolean));
        await page.emulateMedia({ media: 'screen' });
    }
    await button.evaluate(node => { node.disabled = true; });
    assert.equal(await button.evaluate(node => getComputedStyle(node).borderStyle), 'dashed');
    await page.selectOption('#mode', 'system');
    await page.emulateMedia({ forcedColors: 'active', media: 'print' });
    assert.equal(await token('canvas'), 'Canvas');
    assert.equal(await token('text'), 'CanvasText');
    await page.close();
}

async function fallback(browser) {
    const page = await browser.newPage({ colorScheme: 'light' });
    await page.goto(gallery);
    const canvas = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    assert.equal(await page.inputValue('#mode'), 'system');
    assert.equal(await canvas(), rgb(palettes.light.canvas));
    await page.evaluate(() => {
        document.documentElement.removeAttribute('data-mode');
        document.documentElement.removeAttribute('data-print');
    });
    await page.emulateMedia({ media: 'print' });
    assert.equal(await canvas(), rgb(palettes.dark.canvas), 'no attributes required for dark PDF output');
    await page.evaluate(() => { document.documentElement.dataset.print = 'light'; });
    assert.equal(await canvas(), rgb(palettes.light.canvas), 'light paper opt-in');
    await page.emulateMedia({ media: 'screen' });
    await noColourScheme(page);
    assert.equal(await canvas(), rgb(palettes.dark.canvas), 'dark without a system signal');
    await page.selectOption('#mode', 'light');
    assert.equal(await canvas(), rgb(palettes.light.canvas), 'personal override');
    await page.selectOption('#mode', 'system');
    assert.equal(await canvas(), rgb(palettes.dark.canvas), 'dark fallback restored');
    await page.close();
}

async function signature(browser, file, background) {
    const fs = require('node:fs');
    const page = await browser.newPage({ viewport: { width: 320, height: 640 }, offline: true });
    const source = path.resolve(__dirname, '../../email', file);
    await page.goto(pathToFileURL(source).href);
    const plain = fs.readFileSync(path.resolve(__dirname, '../../email/signature.txt'), 'utf8');
    assert.equal((await page.locator('body').innerText()).trim(), plain.replaceAll('\r\n', '\n').trim());
    assert.equal(await page.locator('a').getAttribute('href'), 'mailto:lucas.greuloch@gmail.com');
    assert.equal(await page.locator('script, img, link, iframe').count(), 0);
    for (const colorScheme of ['light', 'dark']) {
        await page.emulateMedia({ colorScheme });
        assert.equal(await page.locator('body > div').evaluate(el => getComputedStyle(el).backgroundColor), background);
        assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    }
    await page.close();
}

async function verify(engine) {
    const executablePath = process.env['FLIEDER_' + engine.name().toUpperCase()];
    const browser = await engine.launch({ executablePath });
    try {
        await signature(browser, 'signature.html', rgb(palettes.dark.panel));
        await signature(browser, 'signature-light.html', rgb(palettes.light.panel));
        await controlColours(browser);
        await fallback(browser);
        if (engine === chromium) await pointer(browser);
        await input(browser);
        await radio(browser);
        await workspace(browser);
        await status(browser);
        const page = await browser.newPage({ hasTouch: true, reducedMotion: 'reduce' });
        const errors = [];
        page.on('pageerror', err => errors.push(err.message));
        await page.goto(gallery);
        await page.setDefaultTimeout(5000);
        await identities(page);
        await downloads(page);
        await exercise(page);
        await page.evaluate(() => { document.documentElement.style.fontSize = '12px'; });
        await layout(page, 'dark', 320);
        await page.evaluate(() => { document.documentElement.style.fontSize = ''; });
        for (const mode of modes) {
            for (const width of widths) await layout(page, mode, width);
            if (engine === chromium) {
                await page.setViewportSize({ width: 1280, height: 900 });
                await audit(page);
            }
        }
        await page.evaluate(() => {
            const style = document.createElement('style');
            style.textContent = '* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important } p { margin-bottom: 2em !important }';
            document.head.append(style);
            document.documentElement.dir = 'rtl';
            document.documentElement.style.fontSize = '200%';
        });
        await layout(page, 'light', 320);
        assert.deepEqual(errors, [], 'gallery errors');
        console.log(engine.name(), browser.version(), 'passed');
    } finally {
        await browser.close();
    }
}

(async () => {
    for (const engine of [chromium, firefox, webkit]) await verify(engine);
})();
