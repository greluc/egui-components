const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const { brand, modes } = require('../../tokens/flieder.tokens.json');
const audit = require('./audit.cjs');
const printAppearance = require('./print.cjs');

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

async function surfaces(page) {
    const roles = [
        ['header', 'backgroundColor', 'header'],
        ['#records-tab', 'borderBottomColor', 'nav-marker', '::before'],
        ['#drafts-tab', 'borderBottomColor', 'marker', '::before'],
        ['#drafts-tab', 'backgroundColor', 'selection', '::before'],
        ['#inspector', 'borderTopColor', 'marker'],
        ['#compare', 'backgroundColor', 'accent-fill'],
        ['#table-view thead', 'backgroundColor', 'plot']
    ];
    for (const [mode, palette] of Object.entries(modes)) {
        await page.selectOption('#mode', mode);
        const actual = await page.evaluate(rules => rules.map(([selector, property, , pseudo]) =>
            getComputedStyle(document.querySelector(selector), pseudo)[property]), roles);
        const expected = roles.map(([, , role]) => {
            const channels = palette[role].$value.components.map(value => Math.round(value * 255));
            return 'rgb(' + channels.join(', ') + ')';
        });
        assert.deepEqual(actual, expected, mode + ' workspace roles');
    }
    await page.evaluate(() => document.body.style.setProperty('--flieder-nav-marker', '#04C5A3'));
    const line = await page.locator('#records-tab').evaluate(button => getComputedStyle(button, '::before').borderBottomColor);
    assert.equal(line, 'rgb(4, 197, 163)', 'personal navigation marker');
    await page.evaluate(() => document.body.style.removeProperty('--flieder-nav-marker'));
}

async function tabGeometry(page) {
    await page.evaluate(() => document.fonts.ready);
    const original = await page.getAttribute('body', 'data-input');
    for (const [input, density, hit, main, local] of [
        ['unknown', 'automatic', 36, 32, 28],
        ['precise', 'touch', 36, 32, 28],
        ['hybrid', 'automatic', 48, 36, 32],
        ['hybrid', 'comfortable', 36, 32, 28],
        ['hybrid', 'compact', 28, 26, 24],
        ['touch', 'compact', 48, 36, 32]
    ]) {
        await page.evaluate(values => Object.assign(document.body.dataset, values), { input, density });
        for (const [mainTab, height] of [[true, main], [false, local]]) {
            const strip = page.locator(mainTab ? 'header [role="tablist"]' : '.panel-head [role="tablist"]');
            const hovered = strip.locator('[aria-selected=false]').first();
            await hovered.hover();
            const actual = await strip.evaluate(list => {
                const container = list;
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
                        painted: surface.backgroundColor !== 'rgba(0, 0, 0, 0)' || surface.borderBottomColor !== 'rgba(0, 0, 0, 0)'
                    };
                });
            });
            assert.equal(actual.length, 2);
            for (const tab of actual) {
                assert.deepEqual(tab, {
                    bar: hit, hit, face: height, corners: Array(4).fill('2px'), bottom: 0, painted: true
                }, input + ' ' + density + ' tabs');
            }
        }
    }
    await page.evaluate(input => {
        document.body.dataset.input = input;
        delete document.body.dataset.density;
        document.documentElement.style.fontSize = '200%';
    }, original);
    const main = page.locator('#records-tab');
    assert.ok(await main.evaluate(tab => parseFloat(getComputedStyle(tab, '::before').height) >= 64));
    await page.evaluate(() => { document.documentElement.style.fontSize = ''; });
    await page.mouse.move(0, 0);
}

async function views(page) {
    const active = id => page.locator('#' + id + ' [data-record][aria-pressed=true]:visible');
    assert.equal(await page.locator('#cards article:visible').count(), 12);
    await page.click('#cards [data-record="D-101"]');
    assert.equal(await page.locator('#reference').textContent(), 'D-101');
    await page.focus('#drafts-tab');
    await page.keyboard.press('ArrowRight');
    assert.equal(await active('rows').getAttribute('data-record'), 'D-101');
    await page.keyboard.press('ArrowRight');
    assert.equal(await active('rail').getAttribute('data-record'), 'D-101');
    await page.click('#rail [data-record="D-102"]');
    await page.click('#drafts-tab');
    assert.equal(await active('cards').getAttribute('data-record'), 'D-102');
    await page.selectOption('#review-filter', 'reviewed');
    assert.equal(await page.locator('#cards article:visible').count(), 6);
    await page.fill('#filter', 'D-102');
    assert.equal(await page.locator('#empty:visible').count(), 1);
    await page.fill('#filter', '');
    await page.selectOption('#review-filter', 'all');
    assert.equal(await active('cards').getAttribute('data-record'), 'D-102');
    await page.click('#cards [data-compare="D-101"]');
    await page.click('#compare');
    assert.equal(await page.locator('#comparison[open] tbody tr').count(), 2);
    await page.keyboard.press('Escape');
    await page.locator('#compare:focus').waitFor();
    assert.equal(await page.locator('#comparison[open]').count(), 0);
    await page.click('#cards [data-compare="D-101"]');
    await page.click('#table-tab');
}

async function states(page) {
    await page.selectOption('#mode', 'dark');
    for (const [selector, marker] of [['#records-tab', 'rgb(178, 236, 94)'], ['#drafts-tab', 'rgb(189, 117, 255)']]) {
        const tab = page.locator(selector);
        await tab.hover();
        await tab.focus();
        const style = await tab.evaluate(button => {
            const face = getComputedStyle(button, '::before');
            const focus = getComputedStyle(button, '::after');
            const clearance = parseFloat(focus.bottom) - parseFloat(face.bottom) - parseFloat(face.borderBottomWidth);
            return [face.borderBottomWidth, face.borderBottomColor, getComputedStyle(button).fontWeight,
                focus.borderTopWidth, focus.borderTopLeftRadius, clearance];
        });
        assert.deepEqual(style, ['3px', marker, '600', '2px', '0px', 1], 'selected and focused ' + selector);
    }
    const row = page.locator('#rows [aria-pressed=true]');
    assert.equal(await row.evaluate(node => getComputedStyle(node.closest('th')).borderInlineStartWidth), '4px');
        await page.focus('#compare');
    await page.keyboard.press('Shift+Tab');
    await page.keyboard.press('Tab');
    const action = page.locator('#compare:focus-visible');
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
    await surfaces(page);
    await tabGeometry(page);
    await states(page);
    await views(page);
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
    await touch.addInitScript(() => Object.defineProperty(navigator, 'maxTouchPoints', { value: 0 }));
    await touch.goto(demo);
    assert.equal(await touch.locator('#records-tab').evaluate(button => button.offsetHeight), 36);
    await touch.evaluate(() => {
        window.addEventListener('pointerup', event => {
            window.firstRelease = [event.pointerType, event.target.id, document.querySelector('#records-tab').offsetHeight];
        }, { once: true });
    });
    await touch.tap('#details');
    assert.deepEqual(await touch.evaluate(() => window.firstRelease), ['touch', 'details', 36]);
    assert.ok(await touch.isVisible('#back'), 'the first tap opens the intended inspector');
    await touch.waitForFunction(() => document.body.dataset.input === 'touch', null, { timeout: 4000 });
    assert.equal(await touch.locator('#records-tab').evaluate(button => button.offsetHeight), 48);
    await touch.tap('#table-tab');
    assert.equal(await touch.locator('#rows:visible').count(), 1);
    await touch.tap('#sheet-tab');
    await touch.tap('#rail [data-record="D-101"]');
    assert.equal(await touch.locator('#inspector:visible #reference').textContent(), 'D-101');
    await touch.tap('#back');
    await touch.tap('#analysis-tab', { position: { x: 8, y: 1 } });
    assert.equal(await touch.locator('#analysis-tab').getAttribute('aria-selected'), 'true');
    await touch.tap('#records-tab');
    await touch.tap('#table-tab', { position: { x: 8, y: 1 } });
    assert.equal(await touch.locator('#table-tab').getAttribute('aria-selected'), 'true');
    await touch.tap('#drafts-tab');
    const before = await touch.locator('#rows button').count();
    await touch.tap('#add');
    assert.equal(await touch.locator('#rows button').count(), before + 1);
    const target = await touch.locator('#add').boundingBox();
    assert.ok(target.height >= 48 && target.width >= 48);
    await touch.close();
    await printAppearance(browser, demo, 'body');
};
