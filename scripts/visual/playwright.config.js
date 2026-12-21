const { defineConfig } = require('@playwright/test');

module.exports = defineConfig({
  globalSetup: './build.js',
  workers: 1,
  outputDir: '../../output/playwright/results',
  snapshotPathTemplate: '{testDir}/baselines/{projectName}/{arg}{ext}',
  updateSnapshots: 'none',
  expect: { toHaveScreenshot: { threshold: 0.1, maxDiffPixels: 20 } },
  use: {
    deviceScaleFactor: 1,
    launchOptions: { args: ['--enable-unsafe-swiftshader'] },
  },
  projects: [
    { name: 'desktop', use: { viewport: { width: 1000, height: 700 } } },
    { name: 'portrait', use: { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true } },
    { name: 'landscape', use: { viewport: { width: 844, height: 390 }, isMobile: true, hasTouch: true } },
  ],
});
