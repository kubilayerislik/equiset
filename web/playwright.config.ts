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
    // İngilizce ve öteki diller kendi testlerinde `test.use({ locale })` ya da dil düğmesiyle seçilir
    // (dil.spec.ts; Görev 15: akis.spec.ts ana akışı ve kontrast.spec.ts iki dilde). Dil bir Playwright
    // projesi değildir: proje adları tarayıcı adıdır (CI matrisi, ölçüm özeti, motor denetimleri) ve
    // bütün takımı dil başına çiftlemek gerekmez.
    locale: 'tr-TR',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
  ],
});
