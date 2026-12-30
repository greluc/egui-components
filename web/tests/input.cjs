const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const path = require('node:path');

const demo = pathToFileURL(path.resolve(__dirname, '../workspace.html')).href;

async function report(page, fine, coarse, points) {
    await page.evaluate(({ fine, coarse, points }) => {
        Object.defineProperty(navigator, 'maxTouchPoints', { value: points, configurable: true });
        for (const [pointer, matches] of Object.entries({ fine, coarse })) {
            const query = window.pointers[pointer];
            query.matches = matches;
            query.dispatchEvent(new Event('change'));
        }
    }, { fine, coarse, points });
}

async function targets(page, value, target, disabled) {
    const actual = await page.evaluate(() => {
        const picker = document.querySelector('#density');
        return {
            value: picker.value,
            target: parseFloat(getComputedStyle(document.querySelector('#records-tab')).minBlockSize),
            disabled: Array.from(picker.options).filter(option => option.disabled).map(option => option.value)
        };
    });
    assert.deepEqual(actual, { value, target, disabled });
}

module.exports = async function input(browser) {
    const page = await browser.newPage({ offline: true, viewport: { width: 390, height: 844 } });
    await page.addInitScript(() => {
        const original = window.matchMedia.bind(window);
        window.pointers = { fine: new EventTarget(), coarse: new EventTarget() };
        window.matchMedia = query => Object.entries(window.pointers)
            .find(([pointer]) => query === '(any-pointer: ' + pointer + ')')?.[1] ?? original(query);
        Object.defineProperty(navigator, 'maxTouchPoints', { value: 0, configurable: true });
    });
    await page.goto(demo);
    await targets(page, 'automatic', 36, ['touch']);
    await report(page, false, true, 0);
    await page.dispatchEvent('#records-tab', 'pointerup', { pointerType: 'touch' });
    await targets(page, 'automatic', 36, ['touch']);
    await report(page, true, false, 15);
    await targets(page, 'automatic', 36, ['touch']);
    await report(page, true, true, 5);
    await targets(page, 'automatic', 48, []);
    await page.click('#settings-tab');
    await page.selectOption('#density', 'compact');
    await targets(page, 'compact', 28, []);
    await report(page, false, true, 5);
    await targets(page, 'touch', 48, ['compact', 'comfortable']);
    await report(page, true, true, 5);
    await targets(page, 'compact', 28, []);
    await page.selectOption('#density', 'touch');
    await report(page, true, false, 0);
    await targets(page, 'comfortable', 36, ['touch']);
    assert.equal(await page.getAttribute('body', 'data-density'), 'touch');
    await report(page, true, true, 5);
    await targets(page, 'touch', 48, []);
    await page.close();
};
