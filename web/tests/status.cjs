const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { readFileSync } = require('node:fs');
const { chromium } = require('playwright');
const { modes, neutralStatus } = require('../../tokens/flieder.tokens.json');
const audit = require('./audit.cjs');

const file = name => path.resolve(__dirname, '..', name);
const sheet = name => readFileSync(file(name), 'utf8');
const rgb = token => 'rgb(' + token.$value.components.map(x => Math.round(x * 255)).join(', ') + ')';
const clear = 'rgba(0, 0, 0, 0)';

async function colours(page, status) {
    const ink = rgb(status.error);
    const mark = status['error-mark'] ? rgb(status['error-mark']) : ink;
    const fill = status['error-surface'] ? rgb(status['error-surface']) : clear;
    const actual = await page.evaluate(() => {
        const get = selector => getComputedStyle(document.querySelector(selector));
        return [get('.error-message').color, get('.error-message svg').color,
            get('.error-message svg').backgroundColor, get('.error-label').color,
            get('.error-label').backgroundColor, get('.error-label svg').color];
    });
    assert.deepEqual(actual, [ink, mark, fill, mark, fill, mark], status.error.$value.hex);
}

async function scoped(browser) {
    const page = await browser.newPage({ offline: true });
    await page.setContent(`<!doctype html>
        <html lang="en-GB" data-mode="light-contrast">
        <style>${sheet('tokens.css')}\n${sheet('flieder.css')}\n${sheet('status.css')}</style>
        <body class="flieder" data-flieder-status="neutral">
          <section class="flieder" data-mode="dark">
            <p class="error-message"><svg aria-hidden="true"></svg>Enter a title.</p>
            <span class="error-label"><svg aria-hidden="true"></svg>Error</span>
          </section>
        </body></html>`);
    await colours(page, modes.dark);
    const section = page.locator('section');
    await section.evaluate(el => { el.dataset.fliederStatus = 'neutral'; });
    for (const [mode, status] of Object.entries(neutralStatus)) {
        await section.evaluate((el, name) => { el.dataset.mode = name; }, mode);
        await colours(page, status);
    }
    await section.evaluate(el => {
        delete el.dataset.fliederStatus;
        el.style.setProperty('--flieder-error', '#780008');
    });
    assert.deepEqual(await page.locator('.error-label, .error-message, .error-message svg').evaluateAll(nodes =>
        nodes.map(el => getComputedStyle(el).color)), Array(3).fill('rgb(120, 0, 8)'), 'custom ink');
    await page.emulateMedia({ forcedColors: 'active' });
    await systemInk(page);
    await page.close();
}

async function systemInk(page) {
    const system = await page.evaluate(() => {
        const get = selector => getComputedStyle(document.querySelector(selector));
        return [get('.error-message').color, get('.error-label').color,
            get('.error-message svg').color, get('.error-label svg').color];
    });
    assert.deepEqual(system, Array(4).fill(await page.locator('body').evaluate(el => getComputedStyle(el).color)));
}

module.exports = async function status(browser) {
    await scoped(browser);
    const page = await browser.newPage({ offline: true, viewport: { width: 320, height: 640 } });
    await page.goto(pathToFileURL(file('status.html')).href);
    assert.ok(await page.locator('.error-label').isVisible(), 'short error label in the example');
    await page.evaluate(() => document.fonts.ready);
    for (const [mode, status] of Object.entries(neutralStatus)) {
        await page.check('[name=scheme][value="' + mode + '"]');
        await colours(page, status);
        const roles = await page.locator('.success, .warning').evaluateAll(nodes =>
            nodes.map(el => getComputedStyle(el).color));
        assert.deepEqual(roles, [rgb(status.success), rgb(status.warning)]);
        if (browser.browserType() === chromium) await audit(page);
    }
    await page.check('[name=scheme][value=light-contrast]');
    assert.equal(await page.locator('.error-message > svg[aria-hidden=true], .error-label > svg[aria-hidden=true]').count(), 2);
    assert.equal(await page.locator('.error-label').evaluate(el => el.tabIndex), -1);
    await page.emulateMedia({ forcedColors: 'active' });
    await systemInk(page);
    await page.emulateMedia({ forcedColors: 'none' });
    await colours(page, neutralStatus['light-contrast']);
    await page.evaluate(() => {
        document.documentElement.dir = 'rtl';
        document.documentElement.style.fontSize = '200%';
        for (const node of document.querySelectorAll('.error-message, .error-label')) {
            node.append('Ungültige Eingabe'.repeat(12));
        }
    });
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'RTL at 200%');
    const icons = await page.locator('section svg').evaluateAll(nodes =>
        nodes.map(el => el.getBoundingClientRect().width));
    assert.deepEqual(icons, [48, 48, 48, 48], 'scale symbols with the surrounding copy');
    await page.locator('.error-message, .error-label').evaluateAll(nodes => nodes.forEach(el => { el.hidden = true; }));
    assert.equal(await page.locator('.error-message:visible, .error-label:visible').count(), 0);
    await page.close();
};
