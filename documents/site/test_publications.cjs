const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium, firefox, webkit } = require('playwright');
const audit = require('../../web/tests/audit.cjs');

const printAppearance = require('../../web/tests/print.cjs');
const modes = ['dark', 'light', 'dark-contrast', 'light-contrast'];
const articles = ['report', 'guide', 'technical'].flatMap(family =>
    ['example', 'template'].map(edition => family + '-' + edition));

async function layout(page, width, minimum = 48) {
    await page.setViewportSize({ width, height: width < 600 ? 720 : 1030 });
    const dimensions = await page.evaluate(async target => {
        await document.fonts.ready;
        const root = document.documentElement;
        const controls = Array.from(document.querySelectorAll('nav a, footer a, button, select'));
        return {
            overflow: root.scrollWidth - root.clientWidth,
            undersized: controls.filter(el => Math.min(el.offsetWidth, el.offsetHeight) < target).map(el => el.outerHTML),
        };
    }, minimum);
    assert.deepEqual(dimensions, { overflow: 0, undersized: [] }, 'viewport ' + width);
}

async function paperSize(page, landscape) {
    const pdf = await page.pdf({ preferCSSPageSize: true, printBackground: true });
    const boxes = Array.from(pdf.toString('latin1').matchAll(/\/MediaBox\s*\[0 0 ([\d.]+) ([\d.]+)\]/g));
    assert.equal(boxes.length, 1, 'one printable page');
    const dimensions = landscape ? [297, 210] : [210, 297];
    const [, width, height] = boxes[0];
    for (const [index, points] of [width, height].entries()) {
        assert.ok(Math.abs(Number(points) * 25.4 / 72 - dimensions[index]) < 0.5,
            'A4 ' + dimensions.join(' × ') + ' mm at 100%');
    }
}

async function linksAndPrint(page) {
    await page.focus('.skip');
    await page.keyboard.press('Enter');
    await page.waitForSelector('#content:focus');
    const first = page.locator('nav a').first();
    const target = await first.getAttribute('href');
    await first.tap();
    await page.waitForURL(url => url.hash === target);
    await page.locator('footer a').tap();
    await page.waitForURL(url => url.hash === '#start');
    await page.evaluate(() => { window.print = () => { document.body.dataset.printed = 'yes'; }; });
    await page.locator('#print').click();
    assert.equal(await page.locator('body').getAttribute('data-printed'), 'yes');
    await page.emulateMedia({ media: 'print' });
    assert.equal(await page.locator('label:visible, nav:visible, footer:visible').count(), 0, 'print controls');
    assert.equal(await page.locator('main:visible').count(), 1);
    await page.emulateMedia({ media: 'screen' });
}

async function publication(page, name, engine) {
    const failures = [];
    const record = request => failures.push(request.url());
    page.on('requestfailed', record);
    await page.goto(pathToFileURL(path.resolve(__dirname, name + '.html')).href);
    await linksAndPrint(page);
    await page.waitForFunction(() => ['touch', 'hybrid'].includes(document.body.dataset.input));
    // axe separately probes linked stylesheets via XHR, which file URLs disallow.
    page.off('requestfailed', record);
    assert.deepEqual(failures, [], 'publication loading');
    assert.equal(await page.evaluate(() => document.styleSheets.length), 3);
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        assert.equal(await page.locator('html').getAttribute('data-mode'), mode);
        const palette = require('../../tokens/flieder.tokens.json').modes[mode];
        for (const [selector, role] of [['header', 'header'], ['#print', 'control'], ['thead', 'plot']]) {
            const actual = await page.locator(selector).first().evaluate(node => getComputedStyle(node).backgroundColor);
            const rgb = palette[role].$value.components.map(x => Math.round(x * 255));
            assert.equal(actual, 'rgb(' + rgb.join(', ') + ')', selector + ' in ' + mode);
        }
        for (const width of [320, 600, 768, 1024, 1920, 3840, 5120]) await layout(page, width);
        if (engine === chromium) await audit(page);
    }
    await page.evaluate(() => {
        document.documentElement.dir = 'rtl';
        document.documentElement.style.fontSize = '200%';
        document.querySelector('h1').textContent = 'مشروع 12 · 資料 ' + 'Überprüfung'.repeat(10);
    });
    await layout(page, 320);
}

async function withoutWasm(browser, entry) {
    const page = await browser.newPage({ offline: true, hasTouch: true });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => Object.defineProperty(window, 'WebAssembly', { value: undefined }));
    await page.goto(entry);
    await linksAndPrint(page);
    await page.selectOption('#mode', 'light');
    assert.equal(await page.locator('html').getAttribute('data-mode'), 'light');
    assert.equal(await page.locator('#print').evaluate(el => getComputedStyle(el).minHeight), '36px');
    assert.deepEqual(errors, [], 'article without WebAssembly');
    await page.close();
}

async function verify(engine) {
    const executablePath = process.env['FLIEDER_' + engine.name().toUpperCase()];
    const browser = await engine.launch({ executablePath });
    try {
        const page = await browser.newPage({ hasTouch: true, reducedMotion: 'reduce' });
        page.setDefaultTimeout(5000);
        const errors = [];
        page.on('pageerror', err => errors.push(err.message));
        for (const name of articles) await publication(page, name, engine);
        if (engine === chromium) {
            await page.emulateMedia({ forcedColors: 'active' });
            assert.equal(await page.locator('.cover').evaluate(el =>
                getComputedStyle(el).getPropertyValue('--banner').trim()), 'Canvas');
        }
        const reading = await browser.newPage({ javaScriptEnabled: false });
        const entry = pathToFileURL(path.resolve(__dirname, 'guide-example.html')).href;
        const desktop = await browser.newPage({ hasTouch: false });
        for (const name of articles) {
            await desktop.goto(pathToFileURL(path.resolve(__dirname, name + '.html')).href);
            assert.ok(['unknown', 'precise'].includes(await desktop.getAttribute('body', 'data-input')));
            assert.equal(await desktop.locator('#print').evaluate(el => getComputedStyle(el).minHeight), '36px');
            for (const width of [320, 1920]) await layout(desktop, width, 36);
        }
        await desktop.close();
        await withoutWasm(browser, entry);
        await printAppearance(browser, entry, 'body');
        await reading.goto(entry);
        assert.equal(await reading.locator('#mode:visible, #print:visible').count(), 0);
        assert.equal(await reading.locator('nav a:visible').count(), 4);
        if (engine === chromium) await printLayouts(reading);
        assert.deepEqual(errors, [], 'publication errors');
        console.log(engine.name(), browser.version(), 'passed');
    } finally {
        await browser.close();
    }
}

async function printLayouts(page) {
    for (const name of articles) {
        await page.goto(pathToFileURL(path.resolve(__dirname, name + '.html')).href);
        await paperSize(page, false);
        await page.getByLabel('Print layout').focus();
        await page.keyboard.press('End');
        await paperSize(page, true);
        await page.keyboard.press('Home');
        await paperSize(page, false);
    }
}

(async () => {
    for (const engine of [chromium, firefox, webkit]) await verify(engine);
})();
