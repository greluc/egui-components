const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const { brand, modes } = require('../../tokens/flieder.tokens.json');
const audit = require('./audit.cjs');

const demo = pathToFileURL(path.resolve(__dirname, '../workspace.html')).href;

async function navigation(page) {
    const press = key => page.keyboard.press(key);
    const check = async selector => assert.equal(await page.locator(selector + ':focus').count(), 1, selector);
    await page.focus('#filter');
    await press('AltRight');
    await press('AltLeft+ControlLeft');
    await check('#filter');
    for (const key of ['AltLeft', 'F10']) {
        await press(key);
        await check('#file');
        await press('ArrowRight');
        await check('#view');
        await press('ArrowLeft');
        await press('ArrowDown');
        await check('#add-item');
        await press('End');
        await check('#publish');
        await press('F1');
        assert.equal(await page.locator('#explanation[open]').count(), 1);
        await press('Escape');
        await check('#publish');
        await press('Escape');
        await check('#file');
        await press('Escape');
        await check('#filter');
    }
    await page.focus('#records-tab');
    await press('ArrowRight');
    await check('#analysis-tab[aria-selected=true]');
    assert.equal(await page.locator('#analysis:visible').count(), 1);
    await press('Home');
    await check('#records-tab');
}

async function layout(page, mode, width, height, size) {
    await page.setViewportSize({ width, height });
    await page.selectOption('#mode', mode);
    await page.evaluate(percent => { document.documentElement.style.fontSize = percent + '%'; }, size);
    await page.evaluate(() => document.fonts.ready);
    await page.waitForFunction(expected => !document.querySelector('#inspector').hidden === expected, width >= 840);
    const actual = await page.evaluate(keys => {
        const root = document.documentElement;
        const style = getComputedStyle(root);
        return {
            overflow: root.scrollWidth - root.clientWidth,
            colours: keys.map(role => style.getPropertyValue('--flieder-' + role).trim()),
            details: !!document.querySelector('#inspector').getClientRects().length,
            actions: document.querySelectorAll('#records button.primary').length
        };
    }, Object.keys({ ...brand, ...modes[mode] }));
    assert.deepEqual(actual, {
        overflow: 0,
        colours: Object.values({ ...brand, ...modes[mode] }).map(token => token.$value.hex),
        details: width >= 840 && size === 100,
        actions: 1
    }, [mode, width, size].join(' '));
}

async function states(page) {
    await page.selectOption('#mode', 'dark');
    const before = await page.locator('#records-tab').evaluate(button => getComputedStyle(button).borderTopColor);
    for (const [selector, edge] of [['#records-tab', '3px'], ['#drafts-tab', '2px']]) {
        const tab = page.locator(selector);
        await tab.hover();
        await tab.focus();
        const style = await tab.evaluate(button => {
            const css = getComputedStyle(button);
            return [css.borderTopWidth, css.borderTopColor, css.fontWeight, css.outlineWidth, css.outlineOffset];
        });
        const marker = selector === '#records-tab' ? before : 'rgb(192, 200, 211)';
        const offset = selector === '#records-tab' ? '-6px' : '-5px';
        assert.deepEqual(style, [edge, marker, '600', '2px', offset], 'selected and focused ' + selector);
    }
    const row = page.locator('#rows [aria-pressed=true]');
    assert.equal(await row.evaluate(node => getComputedStyle(node.closest('th')).borderInlineStartWidth), '4px');
    await page.focus('#filter');
    await page.keyboard.press('Tab');
    const action = page.locator('#add:focus-visible');
    const duration = () => action.evaluate(node => getComputedStyle(node).transitionDuration.split(',')[0]);
    assert.equal(await duration(), '0s');
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    assert.equal(await duration(), '0.12s');
    await action.evaluate(button => button.setAttribute('data-immediate', ''));
    assert.equal(await duration(), '0s');
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await action.evaluate(button => {
        button.removeAttribute('data-immediate');
        for (const [role, value] of Object.entries({
            'accent-fill': '#006442', 'on-accent': '#FFFFFF',
            'primary-hover': '#004F30', 'primary-pressed': '#003B24'
        })) button.style.setProperty('--flieder-' + role, value);
    });
    const colours = () => action.evaluate(node => {
        const style = getComputedStyle(node);
        return [style.backgroundColor, style.color];
    });
    assert.deepEqual(await colours(), ['rgb(0, 100, 66)', 'rgb(255, 255, 255)']);
    await action.hover();
    assert.deepEqual(await colours(), ['rgb(0, 79, 48)', 'rgb(255, 255, 255)']);
    await action.evaluate(node => node.removeAttribute('style'));
    await page.mouse.move(0, 0);
}

async function commands(page) {
    await page.setViewportSize({ width: 1280, height: 900 });
    const first = page.locator('#rows button').first();
    const active = page.locator('#rows button[aria-pressed=true]');
    await first.focus();
    await page.keyboard.press('Space');
    assert.equal(await active.count(), 2);
    assert.equal(await page.locator('#format').textContent(), 'Mixed');
    await page.click('#sort');
    assert.equal(await page.locator('[aria-sort]').getAttribute('aria-sort'), 'descending');
    await page.fill('#filter', 'D-101');
    assert.equal(await page.locator('#rows button:visible').count(), 1);
    await page.locator('#rows button:visible').focus();
    await page.keyboard.press('Shift+F10');
    assert.equal(await page.locator('#actions:visible').count(), 1);
    await page.keyboard.press('Escape');
    assert.equal(await page.locator('#rows button:focus').count(), 1);
    await page.setViewportSize({ width: 800, height: 600 });
    await page.click('#details');
    assert.equal(await page.locator('#back:focus').count(), 1);
    await page.click('#back');
    assert.equal(await page.locator('#details:focus').count(), 1);
    assert.equal(await page.inputValue('#filter'), 'D-101');
    await page.fill('#filter', '');
    await page.focus('#copy');
    await page.setViewportSize({ width: 480, height: 360 });
    await page.waitForSelector('#actions #copy', { state: 'attached' });
    assert.equal(await page.locator('#more:focus').count(), 1);
    await page.click('#more');
    await page.click('#remove');
    assert.equal(await page.locator('#confirm[open]').count(), 1);
    await page.keyboard.press('Escape');
    assert.equal(await active.count(), 2);
    await page.click('#more');
    await page.click('#copy');
    assert.equal(await page.locator('#rows button').count(), 14);
    await page.click('#more');
    await page.click('#clear');
    assert.equal(await active.count(), 0);
    await page.click('#settings-tab');
    for (const id of ['zoom', 'volume']) {
        await page.focus('#' + id);
        await page.keyboard.press('ArrowUp');
        const slider = page.locator('#' + id);
        const value = await slider.inputValue() + ' %';
        assert.equal(await slider.getAttribute('aria-valuetext'), value);
        assert.equal(await page.locator('output[for="' + id + '"]').textContent(), value);
    }
    if (page.context().browser().browserType() === chromium) await audit(page);
    await page.click('#records-tab');
}

module.exports = async function workspace(browser) {
    const page = await browser.newPage({ offline: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });
    page.setDefaultTimeout(4000);
    const errors = [];
    page.on('pageerror', err => errors.push(err.message));
    await page.goto(demo);
    await navigation(page);
    await states(page);
    await commands(page);
    for (const language of ['en-GB', 'de-DE']) {
        await page.selectOption('#language', language);
        for (const mode of Object.keys(modes)) {
            for (const dimensions of [[400, 300, 300], [400, 300, 200], [800, 600, 100], [1280, 900, 100]]) {
                await layout(page, mode, ...dimensions);
            }
            if (browser.browserType() === chromium) await audit(page);
        }
    }
    assert.deepEqual(errors, [], 'workspace errors');
    await page.close();
    const touch = await browser.newPage({ offline: true, hasTouch: true, viewport: { width: 800, height: 600 } });
    await touch.goto(demo);
    await touch.tap('#details');
    await touch.tap('#back');
    await touch.tap('#history-tab');
    await touch.tap('#drafts-tab');
    const before = await touch.locator('#rows button').count();
    await touch.tap('#add');
    assert.equal(await touch.locator('#rows button').count(), before + 1);
    const target = await touch.locator('#add').boundingBox();
    assert.ok(target.height >= 48 && target.width >= 48);
    await touch.close();
};
