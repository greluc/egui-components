const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const path = require('node:path');

const demo = pathToFileURL(path.resolve(__dirname, '../workspace.html')).href;

function traceWasm() {
    window.inputModules = 0;
    WebAssembly.Instance = new Proxy(WebAssembly.Instance, {
        construct(target, args) {
            const instance = Reflect.construct(target, args);
            window.inputModules++;
            return instance;
        }
    });
}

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

async function refresh(page, event, points) {
    await page.evaluate(({ event, points }) => {
        Object.defineProperty(navigator, 'maxTouchPoints', { value: points, configurable: true });
        window.dispatchEvent(new Event(event));
    }, { event, points });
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

function prohibitWasm() {
    const policy = document.createElement('meta');
    policy.httpEquiv = 'Content-Security-Policy';
    policy.content = "script-src 'self'";
    const observer = new MutationObserver(() => {
        if (document.head) {
            observer.disconnect();
            document.head.prepend(policy);
        }
    });
    observer.observe(document, { childList: true, subtree: true });
}

async function desktopFallback(browser, disableWasm) {
    const page = await browser.newPage({ offline: true, hasTouch: true });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(disableWasm);
    await page.goto(demo);
    await page.tap('#settings-tab');
    await page.evaluate(() => new Promise(requestAnimationFrame));
    assert.equal(await page.getAttribute('#settings-tab', 'aria-selected'), 'true');
    await targets(page, 'automatic', 36, ['touch']);
    await page.selectOption('#density', 'compact');
    await page.selectOption('#mode', 'light');
    assert.equal(await page.getAttribute('html', 'data-mode'), 'light');
    await targets(page, 'compact', 28, ['touch']);
    assert.deepEqual(errors, [], 'a failed WebAssembly start must not interrupt the host');
    await page.close();
}

async function rebindDuringRelease(browser) {
    const page = await browser.newPage({ offline: true, hasTouch: true });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => Object.defineProperty(navigator, 'maxTouchPoints', { value: 0 }));
    await page.addInitScript(traceWasm);
    await page.goto(demo);
    await page.evaluate(() => {
        const root = document.body;
        const previous = fliederInput(root);
        root.addEventListener('pointerup', () => {
            window.releaseBinding = fliederInput(root);
            previous();
        }, { once: true });
    });
    await page.tap('#settings-tab');
    await page.evaluate(() => new Promise(requestAnimationFrame));
    assert.match(await page.getAttribute('body', 'data-input'), /^(unknown|precise)$/);
    assert.equal(await page.evaluate(() => window.inputModules), 1);
    await page.tap('#records-tab');
    await page.waitForFunction(() => ['touch', 'hybrid'].includes(document.body.dataset.input));
    await page.evaluate(() => window.releaseBinding());
    assert.equal(await page.getAttribute('body', 'data-input'), null);
    assert.deepEqual(errors, [], 'detaching cancels a pending resize');
    await page.close();
}

async function independentRoot(page) {
    const initial = await page.evaluate(() => {
        const panel = document.createElement('section');
        panel.className = 'flieder';
        document.body.append(panel);
        window.panel = panel;
        window.disconnect = fliederInput(panel);
        return panel.dataset.input;
    });
    assert.equal(initial, 'hybrid');
    await report(page, true, false, 0);
    assert.equal(await page.evaluate(() => window.panel.dataset.input), 'precise');
    await page.evaluate(() => {
        window.disconnect();
        window.disconnect();
    });
    await report(page, true, true, 5);
    assert.equal(await page.evaluate(() => window.panel.hasAttribute('data-input')), false);
    await targets(page, 'touch', 48, []);
}

module.exports = async function input(browser) {
    const page = await browser.newPage({ offline: true, viewport: { width: 390, height: 844 } });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => {
        const original = window.matchMedia.bind(window);
        window.pointers = { fine: new EventTarget(), coarse: new EventTarget() };
        window.matchMedia = query => Object.entries(window.pointers)
            .find(([pointer]) => query === '(any-pointer: ' + pointer + ')')?.[1] ?? original(query);
        Object.defineProperty(navigator, 'maxTouchPoints', { value: 0, configurable: true });
    });
    await page.addInitScript(traceWasm);
    await page.goto(demo);
    assert.equal(await page.evaluate(() => window.inputModules), 1, 'one offline WebAssembly instance');
    await targets(page, 'automatic', 36, ['touch']);
    await report(page, false, true, 0);
    await page.dispatchEvent('#records-tab', 'pointerup', { pointerType: 'touch' });
    await page.evaluate(() => new Promise(requestAnimationFrame));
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
    await refresh(page, 'focus', 0);
    await targets(page, 'comfortable', 36, ['touch']);
    await refresh(page, 'pageshow', 5);
    await targets(page, 'touch', 48, []);
    await independentRoot(page);
    assert.deepEqual(errors, [], 'input capability changes and cleanup');
    await page.close();
    await desktopFallback(browser, () => Object.defineProperty(window, 'WebAssembly', { value: undefined }));
    await desktopFallback(browser, prohibitWasm);
    await rebindDuringRelease(browser);
    await desktopFallback(browser, () => {
        const original = window.matchMedia.bind(window);
        window.matchMedia = query => {
            if (query.startsWith('(any-pointer:')) throw new Error('device reports unavailable');
            return original(query);
        };
    });
};
