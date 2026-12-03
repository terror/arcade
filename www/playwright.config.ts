import { defineConfig, devices } from '@playwright/test';

const local = 'http://localhost:4173';

const remote = process.env.ARCADE_URL;

export default defineConfig({
  expect: { timeout: 20_000 },
  forbidOnly: !!process.env.CI,
  fullyParallel: true,
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        launchOptions: {
          args: [
            '--enable-unsafe-swiftshader',
            '--ignore-gpu-blocklist',
            '--use-angle=swiftshader',
          ],
        },
      },
    },
  ],
  reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
  testDir: './e2e',
  timeout: 90_000,
  use: {
    baseURL: remote ?? local,
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
  },
  webServer: remote
    ? undefined
    : {
        command: 'bun run preview --port 4173 --strictPort',
        reuseExistingServer: !process.env.CI,
        url: local,
      },
});
