const fs = require('node:fs');
const path = require('node:path');

// Browsers can report a light scheme even with no configured preference.
module.exports = async function noColourScheme(page) {
    await page.addInitScript(() => {
        const match = window.matchMedia.bind(window);
        window.matchMedia = query => match(query.replaceAll('prefers-color-scheme:', 'unsupported-scheme:'));
    });
    await page.reload();
    const tokens = fs.readFileSync(path.resolve(__dirname, '../tokens.css'), 'utf8');
    const css = tokens.replaceAll('prefers-color-scheme:', 'unsupported-scheme:');
    await page.locator('link[href$="tokens.css"]').evaluate((link, content) => {
        const style = document.createElement('style');
        style.textContent = content;
        link.replaceWith(style);
    }, css);
};
