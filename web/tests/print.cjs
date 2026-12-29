const assert = require('node:assert/strict');
const { chromium } = require('playwright');
const noColourScheme = require('./no-colour-scheme.cjs');
const { modes } = require('../../tokens/flieder.tokens.json');

function rgb(colour) {
    return 'rgb(' + colour.$value.components.map(x => Math.round(x * 255)).join(', ') + ')';
}

async function palette(page, surface, mode) {
    const actual = await page.locator(surface).evaluate(element => {
        const style = getComputedStyle(element);
        return [style.backgroundColor, style.color];
    });
    assert.deepEqual(actual, [rgb(modes[mode].canvas), rgb(modes[mode].text)], mode + ' ' + surface);
}

module.exports = async function printAppearance(browser, entry, surface, image) {
    const page = await browser.newPage({ colorScheme: 'light' });
    page.setDefaultTimeout(5000);
    await page.goto(entry);
    assert.equal(await page.inputValue('#mode'), 'system');

    async function check(media, expected, options = {}) {
        await page.emulateMedia({ media, ...options });
        await palette(page, surface, expected);
        if (image) await image(page, expected);
    }

    await check('screen', 'light');
    await check('print', 'dark');
    await check('screen', 'dark', { colorScheme: 'dark' });
    if (browser.browserType() === chromium) {
        await check('screen', 'light-contrast', { colorScheme: 'light', contrast: 'more' });
        await check('print', 'dark-contrast');
    }
    await page.emulateMedia({ media: 'screen', contrast: 'no-preference', colorScheme: 'light' });
    for (const mode of Object.keys(modes)) {
        await page.selectOption('#mode', mode);
        await check('screen', mode);
        await check('print', mode);
        await page.emulateMedia({ media: 'screen' });
    }
    await page.selectOption('#mode', 'system');
    await check('screen', 'light');
    await noColourScheme(page);
    await check('screen', 'dark');
    await page.selectOption('#mode', 'light');
    await check('screen', 'light');
    await page.selectOption('#mode', 'system');
    await check('screen', 'dark');
    if (browser.browserType() === chromium) {
        await page.emulateMedia({ media: 'print', forcedColors: 'active' });
        assert.equal(await page.locator(surface).evaluate(element =>
            getComputedStyle(element).getPropertyValue('--flieder-canvas').trim()), 'Canvas');
    }
    await page.close();

    const reading = await browser.newPage({ javaScriptEnabled: false, colorScheme: 'light' });
    await reading.goto(entry);
    await palette(reading, surface, 'light');
    await reading.emulateMedia({ media: 'print' });
    await palette(reading, surface, 'dark');
    await reading.close();
};
