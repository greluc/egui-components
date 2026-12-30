const fs = require('node:fs');
const path = require('node:path');

// Browsers can report a light scheme even with no configured preference.
module.exports = async function noColourScheme(page) {
    await page.addInitScript(() => {
        const match = window.matchMedia.bind(window);
        window.matchMedia = query => match(query.replaceAll('prefers-color-scheme:', 'unsupported-scheme:'));
    });
    await page.reload();
    for (const file of ['../tokens.css', '../../documents/site/publication.css']) {
        const sheet = page.locator('link[href$="' + path.basename(file) + '"]');
        if (await sheet.count() === 0) continue;
        const css = fs.readFileSync(path.resolve(__dirname, file), 'utf8');
        await sheet.evaluate((link, content) => {
            const style = document.createElement('style');
            style.textContent = content.replaceAll('prefers-color-scheme:', 'unsupported-scheme:');
            link.replaceWith(style);
        }, css);
    }
};
