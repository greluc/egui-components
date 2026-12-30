const assert = require('node:assert/strict');
const { readFile } = require('node:fs/promises');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium, firefox, webkit } = require('playwright');

const audit = require('../web/tests/audit.cjs');
const printAppearance = require('../web/tests/print.cjs');
const entry = pathToFileURL(path.resolve(__dirname, 'index.html')).href;
const standaloneFile = path.resolve(__dirname, 'standalone.html');
const modes = ['dark', 'light', 'dark-contrast', 'light-contrast'];

async function checkActionSize(page, expected) {
    const sizes = await page.locator('nav button').evaluateAll(nodes => nodes.map(button => {
        const style = getComputedStyle(button);
        return [style.minInlineSize, style.minBlockSize];
    }));
    assert.equal(sizes.length, 3);
    for (const size of sizes) assert.deepEqual(size, [expected, expected]);
}

async function navigate(page) {
    await page.goto(entry);
    assert.equal(await page.locator('#back').getAttribute('aria-disabled'), 'true');
    await page.locator('#forward').tap();
    await page.locator('#chapter').waitFor();
    await page.waitForFunction(() => ['touch', 'hybrid'].includes(document.querySelector('nav').dataset.input));
    await checkActionSize(page, '48px');
    await page.keyboard.press('ArrowRight');
    await page.locator('#text').waitFor();
    await page.goBack();
    await page.locator('#chapter').waitFor();
    await page.evaluate(() => { document.documentElement.dir = 'rtl'; });
    await page.focus('#forward');
    await page.keyboard.press('ArrowRight');
    await page.locator('#title').waitFor();
    await page.goto(entry + '#closing');
    await page.locator('#closing').waitFor();
    await page.evaluate(() => { document.documentElement.dir = 'ltr'; });
    assert.equal(await page.locator('#forward').getAttribute('aria-disabled'), 'true');
    await page.focus('#all');
    await page.keyboard.press('Space');
    assert.equal(await page.locator('section:visible').count(), 8);
}

async function checkWidth(page, width) {
    await page.setViewportSize({ width, height: width < 600 ? 740 : 1280 });
    const dimensions = await page.evaluate(async () => {
        await document.fonts.ready;
        const buttons = Array.from(document.querySelectorAll('button, select'));
        const root = document.documentElement;
        return {
            overflow: root.scrollWidth - root.clientWidth,
            undersized: buttons.filter(el => Math.min(el.offsetHeight, el.offsetWidth) < 48).map(el => el.id),
        };
    });
    assert.deepEqual(dimensions, { overflow: 0, undersized: [] }, 'viewport ' + width);
}

async function checkEdges(page, mode) {
    const palette = require('../tokens/flieder.tokens.json').modes[mode];
    const background = selector => page.locator(selector).evaluate(async node => {
        await Promise.all(node.getAnimations().map(anim => anim.finished));
        return getComputedStyle(node).backgroundColor;
    });
    const rgb = role => 'rgb(' + palette[role].$value.components.map(x => Math.round(x * 255)).join(', ') + ')';
    assert.equal(await background('nav'), rgb('header'));
    assert.equal(await background('#all'), rgb('selection'));
    assert.equal(await background('thead'), rgb('control'));
    const expected = mode.endsWith('-contrast') ? '2px' : '1px';
    for (const selector of ['nav button', 'nav select', 'th', 'td']) {
        const edges = await page.locator(selector).evaluateAll(nodes =>
            nodes.map(node => getComputedStyle(node).borderBottomWidth));
        assert.deepEqual([...new Set(edges)], [expected], mode + ' edges on ' + selector);
    }
}

async function modesAndLayout(page, engine) {
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        await checkEdges(page, mode);
        const image = await page.locator('img').evaluate(async el => {
            await el.decode();
            return el.getAttribute('src');
        });
        assert.equal(image, 'review-' + mode + '.png');
        for (const width of [320, 390, 600, 768, 1024, 1920, 3840, 5120]) {
            await checkWidth(page, width);
        }
        if (engine === chromium) await audit(page);
    }
    await page.evaluate(() => {
        document.documentElement.dir = 'rtl';
        document.documentElement.style.fontSize = '200%';
        document.querySelector('#focus').textContent = 'مشروع 12 · 資料 ' + 'Überprüfung'.repeat(10);
    });
    await checkWidth(page, 320);
}

async function checkImage(page, mode) {
    await page.waitForFunction(value => document.querySelector('img').getAttribute('src')
        === 'review-' + value + '.png', mode);
}

async function standalone(browser) {
    const page = await browser.newPage({ offline: true });
    const unexpected = [];
    const file = pathToFileURL(standaloneFile).href;
    page.on('request', request => {
        if (!request.url().startsWith(file) && !request.url().startsWith('data:')) unexpected.push(request.url());
    });
    await page.goto(file);
    await checkActionSize(page, '36px');
    await page.setViewportSize({ width: 320, height: 740 });
    await page.locator('nav').evaluate(nav => { nav.dataset.density = 'touch'; });
    await checkActionSize(page, '36px');
    await page.locator('nav').evaluate(nav => { delete nav.dataset.density; });
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.locator('#forward').click();
    await page.locator('#chapter').waitFor();
    await page.locator('#all').click();
    assert.equal(await page.locator('section:visible').count(), 8);
    const screenshots = new Set();
    for (const mode of modes) {
        await page.selectOption('#mode', mode);
        await checkEdges(page, mode);
        screenshots.add(await page.locator('img').evaluate(async image => {
            await image.decode();
            return image.src;
        }));
    }
    assert.equal(screenshots.size, 4);
    assert.ok([...screenshots].every(url => url.startsWith('data:image/png;base64,')));
    assert.deepEqual(unexpected, [], 'presentation needs no external files');
    await page.close();
}

async function standaloneTouch(browser, blockWasm) {
    const page = await browser.newPage({ offline: true, hasTouch: true });
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    const html = await readFile(standaloneFile, 'utf8');
    const policy = `<meta http-equiv="Content-Security-Policy" content="script-src 'unsafe-inline'">`;
    await page.setContent(blockWasm ? html.replace('<head>', '<head>' + policy) : html);
    assert.deepEqual(errors, [], 'embedded slide startup without a base URL');
    await page.locator('#forward').tap();
    await page.locator('#chapter').waitFor();
    await page.keyboard.press('ArrowRight');
    await page.locator('#text').waitFor();
    if (!blockWasm) await page.locator('nav[data-input="touch"], nav[data-input="hybrid"]').waitFor();
    await checkActionSize(page, blockWasm ? '36px' : '48px');
    assert.deepEqual(errors, [], 'standalone slide navigation');
    await page.close();
}

async function verify(engine) {
    const executablePath = process.env['FLIEDER_' + engine.name().toUpperCase()];
    const browser = await engine.launch({ executablePath });
    try {
        await standalone(browser);
        await standaloneTouch(browser, false);
        await standaloneTouch(browser, true);
        const page = await browser.newPage({ hasTouch: true, reducedMotion: 'reduce' });
        page.setDefaultTimeout(5000);
        const errors = [];
        page.on('pageerror', err => errors.push(err.message));
        await navigate(page);
        await modesAndLayout(page, engine);
        await printAppearance(browser, entry, '#text', checkImage);
        if (engine === chromium) {
            await page.emulateMedia({ forcedColors: 'active' });
            assert.equal(await page.locator('#title').evaluate(el =>
                getComputedStyle(el).getPropertyValue('--flieder-field').trim()), 'Canvas');
        }
        const reading = await browser.newPage({ javaScriptEnabled: false });
        await reading.goto(entry);
        assert.equal(await reading.locator('section:visible').count(), 8);
        assert.equal(await reading.locator('nav:visible').count(), 0);
        assert.equal(await reading.locator('img').getAttribute('src'), 'review-dark.png');
        assert.deepEqual(errors, [], 'slide errors');
        console.log(engine.name(), browser.version(), 'passed');
    } finally {
        await browser.close();
    }
}

(async () => {
    for (const engine of [chromium, firefox, webkit]) await verify(engine);
})();
