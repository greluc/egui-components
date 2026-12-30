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
    await plotLabels(page);
    await press('Home');
    await check('#records-tab');
}

async function plotLabels(page) {
    await page.evaluate(() => document.fonts.ready);
    for (const size of ['100%', '200%']) {
        await page.evaluate(scale => { document.documentElement.style.fontSize = scale; }, size);
        const inset = await page.locator('.plot svg').evaluate(svg => {
            const { width, height } = svg.viewBox.baseVal;
            return Math.min(...Array.from(svg.querySelectorAll('text'), text => {
                const box = text.getBBox();
                return Math.min(box.x, box.y, width - box.x - box.width, height - box.y - box.height);
            }));
        });
        assert.ok(Number.isFinite(inset) && inset > 0, 'plot labels clear all four edges at ' + size);
    }
    await page.evaluate(() => { document.documentElement.style.fontSize = ''; });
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

async function tabGeometry(page) {
    await page.evaluate(() => document.fonts.ready);
    const precise = await page.evaluate(() => matchMedia('(any-pointer: fine)').matches);
    for (const [density, target, main, local] of [
        ['touch', 48, 36, 32], ['comfortable', 36, 32, 28], ['compact', 28, 26, 24]
    ]) {
        await page.evaluate(value => { document.body.dataset.density = value; }, density);
        for (const [mainTab, height] of [[true, main], [false, local]]) {
            const strip = page.locator(mainTab ? 'header [role="tablist"]' : '.panel-head [role="tablist"]');
            const hovered = strip.locator('[aria-selected=false]').first();
            await hovered.hover();
            const actual = await strip.evaluate(list => {
                const container = list.closest('.panel-head') ?? list;
                const band = container.getBoundingClientRect();
                return Array.from(list.querySelectorAll('[aria-selected=true], [role=tab]:hover'), button => {
                    const box = button.getBoundingClientRect();
                    const surface = getComputedStyle(button, '::before');
                    return {
                        bar: band.height,
                        hit: box.height,
                        face: parseFloat(surface.height),
                        corners: [surface.borderTopLeftRadius, surface.borderTopRightRadius,
                            surface.borderBottomRightRadius, surface.borderBottomLeftRadius],
                        bottom: band.bottom - box.bottom + parseFloat(surface.bottom),
                        painted: surface.backgroundColor !== 'rgba(0, 0, 0, 0)'
                    };
                });
            });
            const hit = precise ? target : 48;
            const face = precise ? height : mainTab ? 36 : 32;
            assert.equal(actual.length, 2);
            for (const tab of actual) {
                assert.deepEqual(tab, {
                    bar: hit, hit, face, corners: ['2px', '2px', '0px', '0px'], bottom: 0, painted: true
                }, density + ' tabs');
            }
        }
    }
    await page.evaluate(() => {
        delete document.body.dataset.density;
        document.documentElement.style.fontSize = '200%';
    });
    const main = page.locator('#records-tab');
    assert.ok(await main.evaluate(tab => parseFloat(getComputedStyle(tab, '::before').height) >= 64));
    await page.evaluate(() => { document.documentElement.style.fontSize = ''; });
    await page.mouse.move(0, 0);
}

async function states(page) {
    await page.selectOption('#mode', 'dark');
    const before = await page.locator('#records-tab').evaluate(button => getComputedStyle(button, '::before').borderTopColor);
    for (const [selector, edge] of [['#records-tab', '3px'], ['#drafts-tab', '2px']]) {
        const tab = page.locator(selector);
        await tab.hover();
        await tab.focus();
        const style = await tab.evaluate(button => {
            const face = getComputedStyle(button, '::before');
            const focus = getComputedStyle(button, '::after');
            const clearance = parseFloat(focus.top) - parseFloat(face.top) - parseFloat(face.borderTopWidth);
            return [face.borderTopWidth, face.borderTopColor, getComputedStyle(button).fontWeight,
                focus.borderTopWidth, focus.borderTopLeftRadius, clearance];
        });
        const marker = selector === '#records-tab' ? before : 'rgb(192, 200, 211)';
        assert.deepEqual(style, [edge, marker, '600', '2px', '0px', 1], 'selected and focused ' + selector);
    }
    const row = page.locator('#rows [aria-pressed=true]');
    assert.equal(await row.evaluate(node => getComputedStyle(node.closest('th')).borderInlineStartWidth), '4px');
    await page.focus('#filter');
    await page.keyboard.press('Tab');
    const action = page.locator('#add:focus-visible');
    assert.equal(await action.evaluate(node => getComputedStyle(node).borderRadius), '2px');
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
    await tabGeometry(page);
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
    await touch.tap('#analysis-tab', { position: { x: 8, y: 1 } });
    assert.equal(await touch.locator('#analysis-tab').getAttribute('aria-selected'), 'true');
    await touch.tap('#records-tab');
    await touch.tap('#history-tab', { position: { x: 8, y: 1 } });
    assert.equal(await touch.locator('#history-tab').getAttribute('aria-selected'), 'true');
    await touch.tap('#drafts-tab');
    const before = await touch.locator('#rows button').count();
    await touch.tap('#add');
    assert.equal(await touch.locator('#rows button').count(), before + 1);
    const target = await touch.locator('#add').boundingBox();
    assert.ok(target.height >= 48 && target.width >= 48);
    await touch.close();
};
