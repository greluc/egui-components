const assert = require('node:assert/strict');

module.exports = async function hostLayout(page, landscape) {
    const width = landscape ? 257 : 170;
    const result = await page.locator('article').evaluate((article, mm) => {
        const sample = document.createElement('section');
        sample.style.inlineSize = mm + 'mm';
        sample.innerHTML = '<h1>Title</h1><p>Text</p><nav>Contents</nav><div class="page"></div><div class="bar"></div>';
        article.append(sample);
        const title = sample.querySelector('h1');
        const text = sample.querySelector('p');
        const gap = text.getBoundingClientRect().top - title.getBoundingClientRect().bottom;
        const displays = Array.from(sample.querySelectorAll('nav, .page, .bar'), el => getComputedStyle(el).display);
        const widths = [2, 3, 6].map(count => {
            const table = document.createElement('table');
            table.style.tableLayout = 'fixed';
            const row = table.createTHead().insertRow();
            for (let i = 0; i < count; i++) row.append(document.createElement('th'));
            sample.append(table);
            return Array.from(row.cells, cell => cell.getBoundingClientRect().width);
        });
        const after = getComputedStyle(title).marginBlockEnd;
        sample.remove();
        return { gap, after, widths, displays };
    }, width);
    for (const columns of result.widths) {
        const expected = width * 96 / 25.4 / columns.length;
        assert.ok(columns.every(value => Math.abs(value - expected) < 1),
            width + ' mm shared equally by ' + columns.length + ' columns, measured ' + columns.join(', '));
    }
    const gap = 14 * 96 / 72;
    assert.ok(Math.abs(parseFloat(result.after) - gap) < 0.1, 'title margin without a cover');
    assert.ok(Math.abs(result.gap - gap) < 0.1, 'visible 14 pt gap before the first paragraph');
    assert.deepEqual(result.displays, ['block', 'block', 'block'], 'the host owns the page layout');
};
