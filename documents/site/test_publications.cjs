const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium, firefox, webkit } = require('playwright');
const audit = require('../../web/tests/audit.cjs');

const hostLayout = require('./host-layout.cjs');
const printAppearance = require('../../web/tests/print.cjs');
const { brand, modes } = require('../../tokens/flieder.tokens.json');
const articles = ['report', 'guide', 'technical'].flatMap(family =>
    ['example', 'template'].map(edition => family + '-' + edition));

async function layout(page, width, minimum = 48) {
    await page.setViewportSize({ width, height: width < 600 ? 720 : 1030 });
    const dimensions = await page.evaluate(async target => {
        await document.fonts.ready;
        const root = document.documentElement;
        const controls = Array.from(document.querySelectorAll('nav a, footer a, button, select'));
        return {
            overflow: root.scrollWidth - root.clientWidth,
            undersized: controls.filter(el => Math.min(el.offsetWidth, el.offsetHeight) < target).map(el => el.outerHTML),
        };
    }, minimum);
    assert.deepEqual(dimensions, { overflow: 0, undersized: [] }, 'viewport ' + width);
}

async function paperSize(page, landscape) {
    await page.emulateMedia({ media: 'print' });
    const starts = await page.locator('main > section').evaluateAll(sections =>
        sections.map(section => getComputedStyle(section).breakBefore));
    const expected = starts.map((_, index) => landscape && index === starts.length - 1 ? 'page' : 'auto');
    assert.deepEqual(starts, expected, 'only the final landscape chapter starts a new page');
    await publicationStyle(page, 'dark');
    const edges = await page.locator('.article-table thead th:is(:first-child, :last-child)')
        .evaluateAll(cells => cells.map(cell => Math.round(cell.getBoundingClientRect().width * 25.4 / 96)));
    assert.deepEqual(edges, landscape ? [62, 143] : [46, 84], 'article columns in mm');
    await checkPages(page, landscape, landscape ? 2 : 1);
    await page.emulateMedia({ media: 'screen' });
}

async function checkPages(page, landscape, count) {
    const pdf = await page.pdf({ preferCSSPageSize: true, printBackground: true });
    const boxes = Array.from(pdf.toString('latin1').matchAll(/\/MediaBox\s*\[0 0 ([\d.]+) ([\d.]+)\]/g));
    assert.equal(boxes.length, count, 'A4 page count ' + page.url());
    const dimensions = landscape ? [297, 210] : [210, 297];
    for (const [, width, height] of boxes) {
        for (const [index, points] of [width, height].entries()) {
            assert.ok(Math.abs(Number(points) * 25.4 / 72 - dimensions[index]) < 0.5,
                'A4 ' + dimensions.join(' × ') + ' mm at 100%');
        }
    }
}

function rgb(mode, role) {
    return 'rgb(' + (modes[mode][role] ?? brand[role]).$value.components
        .map(x => Math.round(x * 255)).join(', ') + ')';
}

function points(actual, expected, label) {
    const pt = parseFloat(actual) * 72 / 96;
    assert.ok(Math.abs(pt - expected) < 0.05, label + ': ' + pt + 'pt');
}

async function headingLayout(page) {
    return page.evaluate(() => {
        const sample = document.createElement('section');
        sample.innerHTML = '<h4>A</h4><p>Paragraph</p><h5>B</h5><ol><li>List</li></ol>' +
            '<h6>C</h6><pre><code>cargo test --locked</code></pre>' +
            '<div role="heading" aria-level="7">D</div><table><tbody><tr><td>Data</td></tr></tbody></table>';
        document.querySelector('main').append(sample);
        const rules = ['.cover h1', 'nav strong', 'main h2', 'main h3', 'main h4', 'main h5',
            'main h6', 'main [aria-level="7"]'].map(selector => {
            const style = getComputedStyle(document.querySelector(selector));
            return [selector, style.marginBlockStart, style.marginBlockEnd, style.breakAfter];
        });
        const titles = document.querySelectorAll('main h1, h2, h3, h4, h5, h6, [role="heading"], nav strong');
        const colours = Array.from(titles, node => getComputedStyle(node).color);
        const gaps = Array.from(sample.querySelectorAll('p, ol, pre, table'), element => {
            const bottom = element.previousElementSibling.getBoundingClientRect().bottom;
            return [element.localName, element.getBoundingClientRect().top - bottom];
        });
        sample.remove();
        return { rules, gaps, colours: [...new Set(colours)] };
    });
}

async function headings(page, mode) {
    const { rules, gaps, colours } = await headingLayout(page);
    for (const [name, gap] of gaps) points(gap, 10, 'visible gap before ' + name);
    assert.deepEqual(colours, [rgb(mode, 'document-heading')], mode + ' headings and contents title');
    const spacing = [[0, 14], [24, 14], [24, 14], [20, 12], [16, 10], [14, 10], [14, 10], [14, 10]];
    for (const [index, [title, before, after, breakAfter]] of rules.entries()) {
        points(before, spacing[index][0], title + ' before');
        points(after, spacing[index][1], title + ' after');
        assert.equal(breakAfter, 'avoid', title + ' stays with following text');
    }
}

async function tableRules(page, mode) {
    const table = await page.locator('table').evaluate(element => {
        const header = getComputedStyle(element.tHead);
        const thickness = getComputedStyle(element).getPropertyValue('--document-table-rule');
        return {
            thickness,
            surface: getComputedStyle(element).backgroundColor,
            border: getComputedStyle(element).borderWidth,
            header: [header.backgroundColor, header.color, header.display, header.breakAfter],
            rows: Array.from(element.rows, row => ({
                background: getComputedStyle(row).backgroundColor,
                split: getComputedStyle(row).breakInside,
                cells: Array.from(row.cells, cell => {
                    const css = getComputedStyle(cell);
                    return {
                        numeric: cell.classList.contains('numeric'),
                        alignment: css.textAlign,
                        padding: [css.paddingBlockStart, css.paddingBlockEnd,
                            css.paddingInlineStart, css.paddingInlineEnd],
                        edges: [css.borderInlineStartWidth, css.borderInlineEndWidth, css.borderBlockEndWidth],
                        rule: [css.borderBlockStartWidth, css.borderBlockStartColor],
                        weight: css.fontWeight,
                        colour: css.color,
                    };
                }),
            })),
        };
    });
    const light = mode.startsWith('light');
    const paper = rgb(mode, light ? 'panel' : 'canvas');
    const band = rgb(mode, light ? 'canvas' : 'panel');
    assert.equal(table.surface, paper, mode + ' table paper');
    assert.equal(table.thickness.trim(), '0.75pt', 'shared print rule');
    assert.equal(table.border, '0px', 'no table frame');
    assert.deepEqual(table.header, [rgb(mode, 'field'), rgb(mode, 'highlight'), 'table-header-group', 'avoid']);
    const [header] = table.rows;
    for (const [index, row] of table.rows.entries()) {
        if (index) assert.equal(row.background, index % 2 ? paper : band, mode + ' row ' + index);
        assert.equal(row.split, 'avoid', 'short rows print together');
        for (const [column, cell] of row.cells.entries()) {
            assert.equal(cell.numeric, header.cells[column].numeric, 'numeric heading agrees with data');
            assert.equal(cell.alignment, cell.numeric ? 'end' : 'start');
            cell.padding.forEach((value, edge) => points(value, edge < 2 ? 6 : 8, 'cell padding'));
            assert.deepEqual(cell.edges, ['0px', '0px', '0px'], 'no vertical or bottom borders');
            if (index > 1) {
                assert.equal(cell.rule[1], rgb(mode, 'divider'));
                assert.ok(parseFloat(cell.rule[0]) * 25.4 / 96 >= 0.25, 'at least 0.25 mm at actual size');
            } else assert.equal(cell.rule[0], '0px', 'no line above heading or first data row');
            assert.equal(cell.colour, rgb(mode, index ? 'text' : 'highlight'));
            if (!index) assert.equal(cell.weight, '600');
        }
    }
}

async function publicationStyle(page, mode) {
    await headings(page, mode);
    await tableRules(page, mode);
    const colours = await page.evaluate(() => {
        const link = getComputedStyle(document.querySelector('nav a'));
        return {
            cover: getComputedStyle(document.querySelector('.cover h1')).color,
            screen: matchMedia('screen').matches,
            background: getComputedStyle(document.querySelector('.cover')).backgroundColor,
            body: getComputedStyle(document.querySelector('main p')).color,
            link: link.color,
            decoration: link.textDecorationLine,
        };
    });
    const colour = role => rgb(mode, role);
    const violetCover = colours.screen && mode === 'dark';
    if (colours.screen) {
        assert.equal(colours.background, colour(violetCover ? 'field' : 'canvas'), mode + ' cover paper');
    }
    assert.equal(colours.cover, colour(violetCover ? 'highlight' : 'document-heading'), mode + ' cover');
    assert.equal(colours.body, colour('text'), mode + ' paragraph');
    assert.equal(colours.link, colour('document-link'), mode + ' contents link');
    assert.match(colours.decoration, /underline/, mode + ' contents link');
}

async function linksAndPrint(page) {
    await page.focus('.skip');
    await page.keyboard.press('Enter');
    await page.waitForSelector('#content:focus');
    const first = page.locator('nav a').first();
    const target = await first.getAttribute('href');
    await first.tap();
    await page.waitForURL(url => url.hash === target);
    await page.locator('footer a').tap();
    await page.waitForURL(url => url.hash === '#start');
    await page.evaluate(() => { window.print = () => { document.body.dataset.printed = 'yes'; }; });
    await page.locator('#print').click();
    assert.equal(await page.locator('body').getAttribute('data-printed'), 'yes');
    await page.emulateMedia({ media: 'print' });
    assert.equal(await page.locator('label:visible, nav:visible, footer:visible').count(), 0, 'print controls');
    assert.equal(await page.locator('main:visible').count(), 1);
    await page.emulateMedia({ media: 'screen' });
}

async function publication(page, name, engine) {
    const failures = [];
    const record = request => failures.push(request.url());
    page.on('requestfailed', record);
    await page.goto(pathToFileURL(path.resolve(__dirname, name + '.html')).href);
    await linksAndPrint(page);
    await page.waitForFunction(() => ['touch', 'hybrid'].includes(document.body.dataset.input));
    // axe separately probes linked stylesheets via XHR, which file URLs disallow.
    page.off('requestfailed', record);
    assert.deepEqual(failures, [], 'publication loading');
    const sheets = await page.evaluate(() => Array.from(document.styleSheets, sheet => sheet.href.split('/').pop()));
    assert.deepEqual(sheets, ['tokens.css', 'flieder.css', 'layout.css', 'publication.css', 'article.css']);
    if (name.startsWith('report-')) {
        assert.equal(await page.locator('thead th.numeric').count(), 1);
        assert.equal(await page.locator('tbody td.numeric').count(), 3);
    }
    for (const mode of Object.keys(modes)) {
        await page.selectOption('#mode', mode);
        assert.equal(await page.locator('html').getAttribute('data-mode'), mode);
        await publicationStyle(page, mode);
        for (const [selector, role] of [['header', 'header'], ['#print', 'control']]) {
            const actual = await page.locator(selector).first().evaluate(node => getComputedStyle(node).backgroundColor);
            assert.equal(actual, rgb(mode, role), selector + ' in ' + mode);
        }
        for (const width of [320, 600, 768, 1024, 1920, 3840, 5120]) await layout(page, width);
        if (engine === chromium) await audit(page);
    }
    await page.evaluate(() => {
        document.documentElement.dir = 'rtl';
        document.documentElement.style.fontSize = '200%';
        document.querySelector('h1').textContent = 'مشروع 12 · 資料 ' + 'Überprüfung'.repeat(10);
    });
    await layout(page, 320);
}

async function withoutWasm(browser, entry) {
    const page = await browser.newPage({ offline: true, hasTouch: true });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => Object.defineProperty(window, 'WebAssembly', { value: undefined }));
    await page.goto(entry);
    await linksAndPrint(page);
    await page.selectOption('#mode', 'light');
    assert.equal(await page.locator('html').getAttribute('data-mode'), 'light');
    assert.equal(await page.locator('#print').evaluate(el => getComputedStyle(el).minHeight), '36px');
    assert.deepEqual(errors, [], 'article without WebAssembly');
    await page.close();
}

async function screenTables(page, engine) {
    for (const colorScheme of ['light', 'dark']) {
        await page.emulateMedia({ media: 'screen', colorScheme });
        await page.check('[name=scheme][value=system]');
        await tableRules(page, colorScheme);
        if (engine === chromium) {
            await page.emulateMedia({ contrast: 'more' });
            await tableRules(page, colorScheme + '-contrast');
            await page.emulateMedia({ contrast: 'no-preference' });
        }
        for (const mode of Object.keys(modes)) {
            await page.check('[name=scheme][value=' + mode + ']');
            await tableRules(page, mode);
        }
    }
}

async function radioTables(page, table, engine) {
    await page.goto(pathToFileURL(path.resolve(__dirname, '../../web/print.html')).href);
    for (const sheet of ['layout.css', 'publication.css']) {
        await page.addStyleTag({ url: pathToFileURL(path.resolve(__dirname, sheet)).href });
    }
    await page.locator('article').evaluate((node, html) => { node.innerHTML = html; }, table);
    await screenTables(page, engine);
    await page.emulateMedia({ media: 'print' });
    for (const format of ['portrait', 'landscape', 'system-screen']) {
        await page.evaluate(value => {
            if (value === 'system-screen') {
                document.documentElement.removeAttribute('data-flieder-page');
                document.documentElement.dataset.fliederForcedColors = value;
            } else {
                document.querySelector('[name=orientation][value=' + value + ']').checked = true;
            }
        }, format);
        const landscape = format === 'landscape';
        if (format !== 'system-screen') await hostLayout(page, landscape);
        for (const mode of Object.keys(modes)) {
            await page.evaluate(print => {
                const screen = print.startsWith('dark') ? 'light' : 'dark';
                document.querySelector('[name=scheme][value=' + screen + ']').checked = true;
                document.querySelector('[name=print][value=' + print + ']').checked = true;
            }, mode);
            const paper = rgb(mode, mode === 'light' ? 'panel' : 'canvas');
            const backgrounds = await page.locator('html, body').evaluateAll(nodes =>
                nodes.map(node => getComputedStyle(node).backgroundColor));
            assert.deepEqual(backgrounds, [paper, paper], format + ' paper for ' + mode);
            await tableRules(page, mode);
            if (engine === chromium && format !== 'system-screen') await checkPages(page, landscape, 1);
        }
    }
}

async function verify(engine) {
    const executablePath = process.env['FLIEDER_' + engine.name().toUpperCase()];
    const browser = await engine.launch({ executablePath });
    try {
        const page = await browser.newPage({ hasTouch: true, reducedMotion: 'reduce' });
        page.setDefaultTimeout(5000);
        const errors = [];
        page.on('pageerror', err => errors.push(err.message));
        for (const name of articles) await publication(page, name, engine);
        if (engine === chromium) {
            await page.emulateMedia({ forcedColors: 'active' });
            assert.equal(await page.locator('.cover').evaluate(el =>
                getComputedStyle(el).getPropertyValue('--banner').trim()), 'Canvas');
            const fills = await page.locator('table').evaluate(el =>
                ['paper', 'stripe'].map(role => getComputedStyle(el)
                    .getPropertyValue('--flieder-document-' + role).trim()));
            assert.deepEqual(fills, ['Canvas', 'Canvas']);
        }
        const reading = await browser.newPage({ javaScriptEnabled: false });
        const entry = pathToFileURL(path.resolve(__dirname, 'guide-example.html')).href;
        const desktop = await browser.newPage({ hasTouch: false });
        desktop.setDefaultTimeout(5000);
        for (const name of articles) {
            await desktop.goto(pathToFileURL(path.resolve(__dirname, name + '.html')).href);
            assert.ok(['unknown', 'precise'].includes(await desktop.getAttribute('body', 'data-input')));
            assert.equal(await desktop.locator('#print').evaluate(el => getComputedStyle(el).minHeight), '36px');
            for (const width of [320, 1920]) await layout(desktop, width, 36);
        }
        const table = await desktop.locator('table').evaluate(node => node.outerHTML);
        await radioTables(desktop, table, engine);
        await desktop.close();
        await withoutWasm(browser, entry);
        await printAppearance(browser, entry, 'body', publicationStyle);
        await reading.goto(entry);
        assert.equal(await reading.locator('#mode:visible, #print:visible').count(), 0);
        assert.equal(await reading.locator('nav a:visible').count(), 4);
        if (engine === chromium) await printLayouts(reading);
        assert.deepEqual(errors, [], 'publication errors');
        console.log(engine.name(), browser.version(), 'passed');
    } finally {
        await browser.close();
    }
}

async function printLayouts(page) {
    for (const name of articles) {
        await page.goto(pathToFileURL(path.resolve(__dirname, name + '.html')).href);
        await paperSize(page, false);
        await page.getByLabel('Print layout').focus();
        await page.keyboard.press('End');
        await paperSize(page, true);
        await page.getByLabel('Print layout').focus();
        await page.keyboard.press('Home');
        await paperSize(page, false);
    }
}

(async () => {
    for (const engine of [chromium, firefox, webkit]) await verify(engine);
})();
