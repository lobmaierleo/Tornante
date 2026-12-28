import { defineConfig, devices } from '@playwright/test';
// Chrome kommt vom Rechner, WebKit von Playwright. Vorher `npm run build`.
export default defineConfig({
  testDir: 'pruefung', fullyParallel: true, workers: 6, timeout: 20_000, expect: { timeout: 2500 }, reporter: 'line',
  use: { baseURL: 'http://localhost:5190', actionTimeout: 3000 },
  webServer: { command: 'npm run preview', url: 'http://localhost:5190', reuseExistingServer: false },
  projects: [
    { name: 'chrome', use: { ...devices['Desktop Chrome'], channel: 'chrome', viewport: { width: 1440, height: 900 } } },
    { name: 'webkit', use: { ...devices['Desktop Safari'], viewport: { width: 1440, height: 900 } } },
  ],
});
