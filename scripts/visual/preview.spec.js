const { test, expect } = require('@playwright/test');
const { join, resolve } = require('node:path');

const root = resolve(__dirname, '../..');
const origin = 'http://localhost';

for (const scene of ['gameplay', 'gallery']) {
  test(`${scene} in German and English`, async ({ page }) => {
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    page.on('console', message => {
      if (message.type() === 'error') errors.push(message.text());
    });
    const files = new Map([
      ['/', 'web/index.html'],
      ['/mq_js_bundle.js', 'target/preview/mq_js_bundle.js'],
      ['/Seppong.wasm', `target/preview/${scene}.wasm`],
    ]);
    await page.route('**/*', route => {
      const url = new URL(route.request().url());
      const file = files.get(url.pathname) ?? (url.pathname.startsWith('/assets/') && url.pathname);
      if (url.origin !== origin || !file) return route.abort();
      return route.fulfill({ path: join(root, file) });
    });
    const ready = page.waitForEvent('console', {
      predicate: message => message.text().includes('Seppong preview ready'), timeout: 10000,
    });
    await Promise.all([page.goto(origin), ready]).catch(error => {
      throw errors.length ? new Error(errors.join('\n')) : error;
    });
    for (const lang of ['de', 'en']) {
      if (lang === 'en') await page.keyboard.press('l');
      // Allow the WASM update and canvas presentation to complete.
      await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
      expect(errors).toEqual([]);
      await expect(page).toHaveScreenshot(`${scene}-${lang}.png`);
    }
  });
}
