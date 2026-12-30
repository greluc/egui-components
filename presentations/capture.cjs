const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

const source = pathToFileURL(path.resolve(__dirname, '../web/index.html')).href;
const output = process.argv[2] || __dirname;

async function capture(page, mode) {
    await page.selectOption('#mode', mode);
    await page.fill('#title', '');
    await page.focus('#preview');
    await page.keyboard.press('Enter');
    await page.locator('#error').waitFor();
    assert.equal(await page.locator('#title:focus-visible').count(), 1);
    assert.equal(await page.locator('#error').innerText(), 'Enter a title for the document.');
    await page.evaluate(() => document.fonts.ready);
    await page.locator('#review').evaluate(form => form.scrollIntoView({ block: 'start' }));
    const form = await page.locator('#review').boundingBox();
    assert.ok(form.y >= -1, 'include the form heading');
    const message = await page.locator('#error').boundingBox();
    const audience = await page.locator('fieldset').boundingBox();
    const bottom = (message.y + message.height + audience.y) / 2;
    const inset = 5;
    const clip = {
        x: form.x + inset,
        y: form.y + inset,
        width: form.width - 2 * inset,
        height: bottom - form.y - inset,
    };
    await page.screenshot({ path: path.join(output, 'review-' + mode + '.png'), clip, caret: 'hide' });
}

(async () => {
    const browser = await chromium.launch({ executablePath: process.env.FLIEDER_CHROMIUM });
    try {
        const page = await browser.newPage({
            viewport: { width: 512, height: 1200 },
            deviceScaleFactor: 2,
            reducedMotion: 'reduce',
        });
        await page.goto(source);
        await page.selectOption('#language', 'en-GB');
        for (const mode of ['light', 'dark', 'light-contrast', 'dark-contrast']) await capture(page, mode);
    } finally {
        await browser.close();
    }
})();
