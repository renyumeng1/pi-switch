import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests/e2e',
  outputDir: './test-results',
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 2 : 0,
  reporter: process.env.CI ? 'github' : 'list',
  preserveOutput: 'always',
  use: {
    baseURL: 'http://127.0.0.1:1420',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    ...devices['Desktop Chrome'],
    channel: process.env.CI ? undefined : 'chrome',
  },
  webServer: {
    command: 'npm run dev -- --mode test',
    url: 'http://127.0.0.1:1420',
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
  projects: [
    {
      name: 'standard-light-zh',
      use: { viewport: { width: 1280, height: 800 }, colorScheme: 'light', locale: 'zh-CN' },
    },
    {
      name: 'compact-dark-en',
      use: { viewport: { width: 960, height: 640 }, colorScheme: 'dark', locale: 'en-US' },
    },
  ],
});
