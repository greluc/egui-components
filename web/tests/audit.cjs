const assert = require('node:assert/strict');

async function audit(page) {
    await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') });
    const violations = await page.evaluate(async () => {
        const report = await window.axe.run({
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] }
        });
        return report.violations.map(v => [v.id, v.nodes.map(n => [n.target, n.failureSummary])]);
    });
    assert.deepEqual(violations, [], 'axe findings');
}

module.exports = audit;
