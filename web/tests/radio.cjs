const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { pathToFileURL } = require('node:url');
const path = require('node:path');
const { chromium } = require('playwright');
const { modes } = require('../../tokens/flieder.tokens.json');
const audit = require('./audit.cjs');
const forcedColours = require('./forced-colours.cjs');
const pageFormat = require('./page-format.cjs');

const entry = pathToFileURL(path.resolve(__dirname, '../appearance.html')).href;

async function colour(page, mode) {
    const actual = await page.evaluate(roles => {
        const style = getComputedStyle(document.documentElement);
        return roles.map(role => style.getPropertyValue('--flieder-' + role).trim());
    }, Object.keys(modes[mode]));
    assert.deepEqual(actual, Object.values(modes[mode]).map(token => token.$value.hex), mode);
}

async function targets(page, target, gap) {
    const metrics = await page.locator('.scheme label').evaluateAll(labels => {
        const boxes = labels.map(label => label.getBoundingClientRect());
        const root = document.documentElement;
        return {
            overflow: root.scrollWidth - root.clientWidth,
            requested: parseFloat(getComputedStyle(labels[0]).minBlockSize),
            rowGap: parseFloat(getComputedStyle(labels[0].parentNode).rowGap),
            minimum: Math.min(...boxes.map(box => Math.min(box.width, box.height))),
            clearance: Math.min(...boxes.slice(1).map((box, i) => box.top - boxes[i].bottom))
        };
    });
    assert.equal(metrics.overflow, 0, 'long captions fit the available width');
    assert.equal(metrics.requested, target, 'resolved target height');
    assert.ok(metrics.minimum >= target, JSON.stringify(metrics));
    assert.equal(metrics.rowGap, gap);
    // DOMRect coordinates can differ by a fraction of a browser layout unit.
    assert.ok(Number(metrics.clearance.toFixed(3)) >= gap, JSON.stringify(metrics));
}

async function simulatePointers(page, capabilities) {
    const css = readFileSync(path.resolve(__dirname, '../flieder.css'), 'utf8');
    const simulated = css.replace(/\(any-pointer: (fine|coarse)\)/g,
        (_, pointer) => capabilities.includes(pointer) ? '(min-width: 0px)' : '(max-width: 0px)');
    await page.locator('link[href="flieder.css"]').evaluate((link, content) => {
        const style = document.createElement('style');
        style.textContent = content;
        link.replaceWith(style);
    }, simulated);
}

module.exports = async function radio(browser) {
    const page = await browser.newPage({
        javaScriptEnabled: false, offline: true,
        colorScheme: 'light', viewport: { width: 320, height: 600 }
    });
    page.setDefaultTimeout(5000);
    await page.goto(entry);
    assert.equal(await page.locator('script').count(), 0);
    await colour(page, 'light');
    await page.emulateMedia({ media: 'print' });
    await colour(page, 'dark');
    assert.equal(await page.locator('fieldset:visible').count(), 0, 'controls stay off paper');
    await page.emulateMedia({ media: 'screen', colorScheme: 'dark' });
    await colour(page, 'dark');
    if (browser.browserType() === chromium) {
        await page.emulateMedia({ colorScheme: 'light', contrast: 'more' });
        await colour(page, 'light-contrast');
        await page.emulateMedia({ media: 'print' });
        await colour(page, 'dark-contrast');
        await page.emulateMedia({ media: 'screen' });
    }
    await page.keyboard.press('Tab');
    for (const mode of ['dark', 'light', 'dark-contrast', 'light-contrast']) {
        await page.keyboard.press('ArrowDown');
        const selected = page.locator('[name=scheme]:checked:focus');
        assert.equal(await selected.getAttribute('value'), mode);
        assert.equal(await selected.evaluate(node => getComputedStyle(node).outlineStyle), 'solid');
        await colour(page, mode);
    }
    await page.keyboard.press('Tab');
    await page.keyboard.press('ArrowDown');
    await page.emulateMedia({ media: 'print' });
    await colour(page, 'light');
    await page.emulateMedia({ media: 'screen' });
    await colour(page, 'light-contrast');
    if (browser.browserType() === chromium) {
        await page.emulateMedia({ media: 'print', forcedColors: 'active' });
        assert.deepEqual(await page.evaluate(() => {
            const style = getComputedStyle(document.documentElement);
            return ['canvas', 'text', 'accent'].map(role => style.getPropertyValue('--flieder-' + role).trim());
        }), ['Canvas', 'CanvasText', 'LinkText']);
    }
    await page.emulateMedia({ media: 'screen', forcedColors: 'none' });
    await page.check('[name=print][value=follow]');
    for (const mode of Object.keys(modes)) {
        const choice = page.locator('[name=scheme][value="' + mode + '"]');
        await choice.check();
        if (mode.endsWith('-contrast')) {
            await choice.evaluate(node => { node.value = 'contrast-' + node.value.split('-')[0]; });
            await colour(page, mode);
        }
        await page.emulateMedia({ media: 'print' });
        await colour(page, mode);
        await page.emulateMedia({ media: 'screen' });
    }
    for (const capabilities of [[], ['coarse'], ['fine', 'coarse'], ['fine']]) {
        const fine = capabilities.includes('fine');
        const precise = fine && !capabilities.includes('coarse');
        await page.reload();
        await simulatePointers(page, capabilities);
        await page.locator('.scheme label').first().evaluate(label => label.append('Vergrößerung'.repeat(12)));
        await targets(page, precise ? 36 : 48, precise ? 8 : 12);
        await page.evaluate(() => { document.body.dataset.density = 'comfortable'; });
        await targets(page, fine ? 36 : 48, fine ? 8 : 12);
        await page.evaluate(() => { document.body.dataset.density = 'compact'; });
        await targets(page, fine ? 28 : 48, fine ? 6 : 12);
        await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        await targets(page, fine ? 56 : 96, fine ? 12 : 24);
        await page.evaluate(() => { document.body.dataset.density = 'touch'; });
        await targets(page, 96, 24);
    }
    await page.close();
    await forcedColours(browser);
    await pageFormat(browser);
    if (browser.browserType() === chromium) {
        const accessible = await browser.newPage({ offline: true, viewport: { width: 320, height: 600 } });
        await accessible.goto(entry);
        for (const mode of Object.keys(modes)) {
            await accessible.check('[name=scheme][value="' + mode + '"]');
            await audit(accessible);
        }
        await accessible.close();
    }
};
