import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './e2e',
  testMatch: '**/*.spec.ts',
  // Playwright her koşuda outputDir'i temizler; iptal girdisi önbelleği (test-results/girdi) silinmesin.
  outputDir: './test-results/calisma',
  globalSetup: './e2e/genel-kurulum.ts',
  workers: 1,
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  reporter: [['list'], ['json', { outputFile: './test-results/olcumler/e2e-rapor.json' }]],
  use: {
    trace: 'retain-on-failure',
    acceptDownloads: true,
    // Arayüz ilk açılışta tarayıcı dilini seçer (v0.4.0): Türkçe testler Türkçe tarayıcıda koşar.
    // İngilizce ve öteki diller kendi testlerinde `test.use({ locale })` ile seçilir (dil.spec.ts).
    locale: 'tr-TR',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
  ],
});
