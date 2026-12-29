const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const { modes } = require('../../tokens/flieder.tokens.json');

async function sheet(page, dimensions, margins) {
    // A link covering the page area exposes the four printable edges in PDF points.
    const probe = await page.evaluateHandle(() => {
        const link = document.createElement('a');
        link.textContent = 'Page area';
        link.href = 'https://example.invalid/page';
        link.style.cssText = 'position:fixed;inset:0;display:block';
        return document.body.appendChild(link);
    });
    const pdf = await page.pdf({ preferCSSPageSize: true, printBackground: true });
    await probe.evaluate(node => node.remove());
    await probe.dispose();
    const contents = pdf.toString('latin1');
    const media = [...contents.matchAll(/\/MediaBox\s*\[0 0 ([\d.]+) ([\d.]+)\]/g)];
    assert.equal(media.length, 1, 'one printable page');
    const millimetres = points => points.map(value => Math.round(value * 25.4 / 72));
    const [width, height] = media[0].slice(1).map(Number);
    assert.deepEqual(millimetres([width, height]), dimensions, 'page in mm');
    const area = contents.match(/\/Rect\s*\[([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)\]/);
    assert.ok(area, 'printable page area');
    const [left, bottom, right, top] = area.slice(1).map(Number);
    assert.deepEqual(millimetres([height - top, width - right, bottom, left]), margins, 'margins in mm');
}

function canvas(page) {
    return page.evaluate(() => getComputedStyle(document.body).getPropertyValue('--flieder-canvas').trim());
}

async function preview(page, print, format, measure) {
    await page.emulateMedia({ media: 'print' });
    assert.equal(await page.locator('fieldset:visible').count(), 0);
    assert.equal(await canvas(page), print === 'light' ? '#FFFFFF' : modes[print].canvas.$value.hex, print);
    if (await page.evaluate(() => CSS.supports('page', 'named'))) {
        assert.equal(await page.evaluate(() => getComputedStyle(document.documentElement).page), 'flieder-' + format);
    }
    if (measure) {
        if (format === 'portrait') await sheet(page, [210, 297], [20, 20, 20, 20]);
        else await sheet(page, [297, 210], [15, 20, 15, 20]);
    }
    await page.emulateMedia({ media: 'screen' });
}

async function otherSizes(page) {
    await page.emulateMedia({ media: 'print' });
    await page.evaluate(() => {
        document.documentElement.removeAttribute('data-flieder-page');
        document.body.replaceChildren(document.querySelector('[name=orientation][value=landscape]'));
        document.querySelector('input').checked = true;
    });
    for (const [width, height] of [[420, 297], [80, 55]]) {
        await page.evaluate(([w, h]) => {
            const style = document.createElement('style');
            style.textContent = `@page { size: ${w}mm ${h}mm; margin: 4mm; }`;
            document.head.append(style);
        }, [width, height]);
        await sheet(page, [width, height], [4, 4, 4, 4]);
    }
}

module.exports = async function pageFormat(browser) {
    const page = await browser.newPage({ offline: true, javaScriptEnabled: false, colorScheme: 'light' });
    page.setDefaultTimeout(5000);
    await page.goto(pathToFileURL(path.resolve(__dirname, '../print.html')).href);
    assert.equal(await page.locator('script').count(), 0);
    const selected = () => page.locator(':checked').evaluateAll(nodes => nodes.map(node => node.value));
    assert.deepEqual(await selected(), ['system', 'light', 'portrait']);
    const palettes = ['light', 'dark', 'dark-contrast', 'light-contrast'];
    const measure = browser.browserType() === chromium;
    for (const screen of ['system', 'dark']) {
        await page.focus('[name=scheme]:checked');
        if (screen === 'dark') await page.keyboard.press('ArrowDown');
        const initial = await canvas(page);
        assert.equal(initial, modes[screen === 'system' ? 'light' : screen].canvas.$value.hex);
        await page.keyboard.press('Tab');
        const order = screen === 'system' ? palettes : palettes.toReversed();
        for (const [index, print] of order.entries()) {
            if (index) await page.keyboard.press(screen === 'system' ? 'ArrowDown' : 'ArrowUp');
            await page.keyboard.press('Tab');
            for (const format of ['portrait', 'landscape']) {
                assert.deepEqual(await selected(), [screen, print, format]);
                assert.equal(await canvas(page), initial, 'the screen palette is independent');
                await preview(page, print, format, measure);
                await page.focus('[name=orientation]:checked');
                await page.keyboard.press(format === 'portrait' ? 'ArrowDown' : 'ArrowUp');
            }
            await page.keyboard.press('Shift+Tab');
        }
    }
    if (measure) await otherSizes(page);
    await page.close();
};
