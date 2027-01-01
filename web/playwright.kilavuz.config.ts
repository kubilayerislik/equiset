// Kılavuz görsellerinin üreticisi (tasarım §7.1, §10.5): normal e2e takımının (`./e2e`) dışında,
// yalnız Chromium, sabit pencere, ölçek, tema ve dil. `pnpm kilavuz:gorseller` ile çalışır.
// Dil (Görev 16): arayüz tarayıcının diliyle açılır; `EQUISET_KILAVUZ_DIL=en` İngilizce (en-US), verilmezse Türkçe.
import { defineConfig, devices } from '@playwright/test';

const ingilizce = process.env.EQUISET_KILAVUZ_DIL?.trim() === 'en';

export default defineConfig({
  testDir: './kilavuz',
  testMatch: '**/*.gorsel.ts',
  outputDir: './test-results/kilavuz',
  workers: 1,
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  timeout: 300_000,
  reporter: [['list']],
  use: {
    trace: 'retain-on-failure',
    acceptDownloads: true,
    viewport: { width: 1280, height: 800 },
    deviceScaleFactor: 2,
    colorScheme: 'light',
    reducedMotion: 'reduce',
    locale: ingilizce ? 'en-US' : 'tr-TR',
    timezoneId: 'Europe/Istanbul',
  },
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        viewport: { width: 1280, height: 800 },
        deviceScaleFactor: 2,
      },
    },
  ],
});
