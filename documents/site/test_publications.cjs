const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium, firefox, webkit } = require('playwright');
const audit = require('../../web/tests/audit.cjs');

const printAppearance = require('../../web/tests/print.cjs');
const modes = ['dark', 'light', 'dark-contrast', 'light-contrast'];

async function layout(page, width) {
    await page.setViewportSize({ width, height: width < 600 ? 720 : 1030 });
    const dimensions = await page.evaluate(async () => {
        await document.fonts.ready;
        const root = document.documentElement;
        const controls = Array.from(document.querySelectorAll('nav a, footer a, button, select'));
        return {
            overflow: root.scrollWidth - root.clientWidth,
            undersized: controls.filter(el => Math.min(el.offsetWidth, el.offsetHeight) < 48).map(el => el.outerHTML),
        };
    });
    assert.deepEqual(dimensions, { overflow: 0, undersized: [] }, 'viewport ' + width);
}

async function linksAndPrint(page) {
    await page.focus('.skip');
    await page.keyboard.press('Enter');
    await page.waitForSelector('#content:focus');
    const first = page.locator('nav a').first();
    const target = await first.getAttribute('href');
    await first.tap();
    assert.equal(new URL(page.url()).hash, target);
    await page.locator('footer a').tap();
    assert.equal(new URL(page.url()).hash, '#start');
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
    // axe separately probes linked stylesheets via XHR, which file URLs disallow.
    page.off('requestfailed', record);
    assert.deepEqual(failures, [], 'publication loading');
    assert.equal(await page.evaluate(() => document.styleSheets.length), 3);
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        assert.equal(await page.locator('html').getAttribute('data-mode'), mode);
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

async function verify(engine) {
    const executablePath = process.env['FLIEDER_' + engine.name().toUpperCase()];
    const browser = await engine.launch({ executablePath });
    try {
        const page = await browser.newPage({ hasTouch: true, reducedMotion: 'reduce' });
        page.setDefaultTimeout(5000);
        const errors = [];
        page.on('pageerror', err => errors.push(err.message));
        for (const family of ['report', 'guide', 'technical']) {
            for (const edition of ['example', 'template']) {
                await publication(page, family + '-' + edition, engine);
            }
        }
        if (engine === chromium) {
            await page.emulateMedia({ forcedColors: 'active' });
            assert.equal(await page.locator('.cover').evaluate(el =>
                getComputedStyle(el).getPropertyValue('--banner').trim()), 'Canvas');
        }
        const reading = await browser.newPage({ javaScriptEnabled: false });
        const entry = pathToFileURL(path.resolve(__dirname, 'guide-example.html')).href;
        await printAppearance(browser, entry, 'body');
        await reading.goto(entry);
        assert.equal(await reading.locator('#mode:visible, #print:visible').count(), 0);
        assert.equal(await reading.locator('nav a:visible').count(), 4);
        assert.deepEqual(errors, [], 'publication errors');
        console.log(engine.name(), browser.version(), 'passed');
    } finally {
        await browser.close();
    }
}

(async () => {
    for (const engine of [chromium, firefox, webkit]) await verify(engine);
})();
