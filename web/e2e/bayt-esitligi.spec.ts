// Tarayıcı = yerel bayt eşitliği (Faz 2c, Task 4): arayüzde uçtan uca üretilen sonuç dosyası, yerel
// çekirdeğin (`crates/core/examples/yeniden_uret.rs`) aynı girdi ve dosyadaki yapılandırmayla ürettiğiyle
// bayt bayt aynı olmalı. Oluşturulma zamanı `page.clock` ile sabitlenir; üretim koduna test kancası yok.
// Ayrıca (a) dosyadaki yapılandırma, burada arayüzden bağımsız elle yazılan beklenen yapılandırmayla
// alan alan aynı; (b) dosyadaki girdi özeti, yüklenen dosyanın Node'da hesaplanan SHA-256'sıyla aynı.
// Her senaryo iki saat diliminde koşar.
import { spawnSync, execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { deepStrictEqual } from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Page, TestInfo } from '@playwright/test';
import { test, expect, htmlYolu } from './yardimci';
import type { AllocationConfig } from '../src/tipler/cekirdek/AllocationConfig.ts';

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const KOK = path.resolve(buDizin, '..', '..');
const testdata = (ad: string) => path.resolve(KOK, 'testdata', ad);

const SABIT_SAAT = 1_700_000_000_000;
const TOHUM = '20261212';
const HUKUMLER = /^(● Gruplar dengeli|▲ Bir bilgide küçük fark var|▲ \d+ bilgide küçük fark var|● Gruplar oluşturuldu)$/;
const ORNEK = ['run', '-q', '--locked', '--release', '-p', 'equiset-core', '--example', 'yeniden_uret', '--'];

const sha256 = (yol: string) => createHash('sha256').update(readFileSync(yol)).digest('hex');
const satir = (page: Page, baslik: string) => page.locator(`[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`);

type Sutun = AllocationConfig['columns'][number];
/** Sütun kısaltması (v0.3.0 rol adları; çekirdekte artık serileştirilmiyor). */
type Role = 'id' | 'unused' | 'numeric' | 'categorical' | 'stratum';
/**
 * Rol kısaltması: kimlik ve kapalı bilgi kullanılamaz + kapalı (buradaki fikstürlerde kimlik ve
 * kapalı sütunların önerisi kullanılamaz); tabaka seçenek + orantılı dağıt.
 */
const ALANLAR: Record<Role, Pick<Sutun, 'tur' | 'dengelensin' | 'esit_dagit'>> = {
  id: { tur: 'kullanilamaz', dengelensin: false, esit_dagit: false },
  unused: { tur: 'kullanilamaz', dengelensin: false, esit_dagit: false },
  numeric: { tur: 'sayi', dengelensin: true, esit_dagit: false },
  categorical: { tur: 'secenek', dengelensin: true, esit_dagit: false },
  stratum: { tur: 'secenek', dengelensin: true, esit_dagit: true },
};
const sutun = (index: number, header: string, rol: Role, merges: Sutun['merges'] = []): Sutun => ({
  index,
  header,
  ...ALANLAR[rol],
  merges,
  ondalik_ayirici: 'otomatik',
  apa_goster: true,
});

type Senaryo = {
  ad: string;
  dosya: string;
  /** Bilgiler ekranında (önerilenlerin üstüne) yapılacak değişiklik. */
  bilgiler?: (page: Page) => Promise<void>;
  /** Gruplar ekranında (Gelişmiş'ten önce) yapılacak değişiklik. */
  gruplar?: (page: Page) => Promise<void>;
  /** Gruplar → Gelişmiş'te başlangıç sayısından başka yapılacak değişiklik. */
  gelismis?: (page: Page) => Promise<void>;
  /** Sonuç ekranında ek denetim. */
  sonuc?: (page: Page) => Promise<void>;
  /** Elle yazılmış beklenen yapılandırma (arayüzden bağımsız). */
  beklenen: AllocationConfig;
  sure: number;
};

const ortak = {
  header_row: 1,
  // Bütün senaryolarda kimlik ilk sütun.
  kimlik_sutunu: 0,
  alfa: '0.05' as const,
  group_labels: ['Deney', 'Kontrol'] as [string, string],
  seed: TOHUM,
  created_at_unix_ms: SABIT_SAAT,
  dil: 'tr' as const,
};

const ORNEK_KUCUK: Senaryo = {
  ad: 'ornek-kucuk, önerilen ayarlar',
  dosya: 'ornek-kucuk.xlsx',
  beklenen: {
    ...ortak,
    input_name: 'ornek-kucuk.xlsx',
    sheet: 'Katılımcılar',
    columns: [
      sutun(0, 'Kimlik', 'id'),
      sutun(1, 'Yaş', 'numeric'),
      sutun(2, 'Cinsiyet', 'categorical'),
      sutun(3, 'Öğrenim düzeyi', 'categorical'),
      sutun(4, 'İl', 'categorical'),
      sutun(5, 'Şube', 'categorical'),
    ],
    n_t: 12,
    n_c: 12,
    p_a: '0.01',
    missing: 'mean_indicator',
  },
  sure: 120_000,
};

const SENARYOLAR: Senaryo[] = [
  ORNEK_KUCUK,
  {
    // Aynı senaryo, Sonuç ekranında seçilen α ile (v0.3.1 §6.1): yerel çekirdek atamayı baştan
    // `alfa = 0.01` yapılandırmasıyla koşar; tarayıcı aynı atamanın α = 0,01 kopyasını yazar.
    ...ORNEK_KUCUK,
    ad: 'ornek-kucuk, α = 0,01',
    sonuc: async (page) => {
      await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
      const a01 = page.getByRole('group', { name: 'Anlamlılık düzeyi (α)' }).getByRole('button', { name: '0,01', exact: true });
      await a01.click();
      await expect(a01).toHaveAttribute('aria-pressed', 'true');
    },
    beklenen: { ...ORNEK_KUCUK.beklenen, alfa: '0.01' },
  },
  {
    ad: 'tabakali-600, İl orantılı dağıtım (Az kişili seçenekler), hassasiyet 0,01',
    dosya: 'tabakali-600.xlsx',
    bilgiler: async (page) => {
      const il = satir(page, 'İl');
      // "Diğer" önerisi (Bursa, Trabzon) ayrı tutulur; aksi hâlde ikisi tek seçenek olur ve
      // tabaka birleşmesi doğmaz.
      await il.getByTestId('diger-onerisi').getByRole('button', { name: 'Ayrı tut' }).click();
      await expect(il.getByTestId('diger-onerisi')).toContainText('ayrı tutulacak');
      await il.getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' }).check();
    },
    gruplar: async (page) => {
      // 50 + 50: Trabzon (6 kişi; 6 · 50 < 600) küçük kalır ve çekirdek onu "Az kişili seçenekler"
      // olarak en küçük seçenekle (Bursa) birleştirir (crates/core/tests/strata.rs ile aynı durum).
      for (const ad of ['Birinci grubun kişi sayısı', 'İkinci grubun kişi sayısı'])
        await page.getByRole('spinbutton', { name: ad }).fill('50');
    },
    gelismis: async (page) => {
      await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,01', exact: true }).click();
    },
    sonuc: async (page) => {
      await expect(page.locator('body')).toContainText(
        '“Trabzon” seçeneğinde az kişi olduğu için “Bursa” ile birlikte orantılı dağıtıldı.',
      );
    },
    beklenen: {
      ...ortak,
      input_name: 'tabakali-600.xlsx',
      sheet: 'Sheet1',
      columns: [
        sutun(0, 'Kimlik', 'id'),
        sutun(1, 'Yaş', 'numeric'),
        sutun(2, 'Puan', 'numeric'),
        sutun(3, 'Gelir', 'numeric'),
        sutun(4, 'Cinsiyet', 'categorical'),
        sutun(5, 'Öğrenim düzeyi', 'categorical'),
        sutun(6, 'İl', 'stratum'),
        sutun(7, 'Şube', 'categorical'),
      ],
      n_t: 50,
      n_c: 50,
      p_a: '0.01',
      missing: 'mean_indicator',
    },
    sure: 420_000,
  },
  {
    ad: 'eksik-veri, Gruplara alma',
    dosya: 'eksik-veri.xlsx',
    gelismis: async (page) => {
      const alma = page.getByRole('group', { name: 'Bilgisi eksik kişiler' }).getByRole('button', { name: 'Gruplara alma' });
      await alma.click();
      await expect(alma).toHaveAttribute('aria-pressed', 'true');
    },
    beklenen: {
      ...ortak,
      input_name: 'eksik-veri.xlsx',
      sheet: 'Sheet1',
      columns: [
        sutun(0, 'Kimlik', 'id'),
        sutun(1, 'Yaş', 'numeric'),
        sutun(2, 'Gelir', 'numeric'),
        sutun(3, 'Cinsiyet', 'categorical'),
        // Arayüzün ön seçili "Diğer" önerisi (az görülen Merkez, Ada).
        sutun(4, 'Bölge', 'categorical', [{ from: ['Merkez', 'Ada'], to: { ozel: 'diger' } }]),
        sutun(5, 'Kayıt tarihi', 'unused'),
        sutun(6, 'Gönüllü', 'categorical'),
      ],
      n_t: 14,
      n_c: 14,
      p_a: '0.01',
      missing: 'exclude_rows',
    },
    sure: 120_000,
  },
];

// Örnek program bir kez derlenir; testler yalnız çalıştırır.
test.beforeAll(() => {
  test.setTimeout(600_000);
  execFileSync('cargo', ['build', '-q', '--locked', '--release', '-p', 'equiset-core', '--example', 'yeniden_uret'], {
    cwd: KOK,
    stdio: 'inherit',
  });
});

async function akis(page: Page, info: TestInfo, s: Senaryo) {
  await page.clock.setFixedTime(SABIT_SAAT);
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata(s.dosya));
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 60_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await s.bilgiler?.(page);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 60_000 });
  await s.gruplar?.(page);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await s.gelismis?.(page);
  await page.getByRole('textbox', { name: 'Başlangıç sayısı' }).fill(TOHUM);
  await expect(page.getByTestId('devam')).toBeEnabled();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: s.sure });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
  await s.sonuc?.(page);

  const indirme = page.waitForEvent('download', { timeout: 30_000 });
  await page.getByRole('button', { name: "Excel'i indir" }).click();
  const yol = info.outputPath('tarayici.xlsx');
  await (await indirme).saveAs(yol);
  return yol;
}

function senaryolar(timezoneId: string) {
  test.describe(`saat dilimi ${timezoneId}`, () => {
    test.use({ timezoneId });
    for (const s of SENARYOLAR) {
      test(`${s.ad}: tarayıcının sonuç dosyası yerel çekirdekle bayt bayt aynı`, async ({ page }, info) => {
        test.setTimeout(s.sure + 120_000);
        const sonuc = await akis(page, info, s);
        // Saat dilimi sayfada gerçekten etkin.
        expect(await page.evaluate(() => Intl.DateTimeFormat().resolvedOptions().timeZone)).toBe(timezoneId);
        const girdi = testdata(s.dosya);
        const dokum = info.outputPath('yapilandirma.json');
        const r = spawnSync('cargo', [...ORNEK, girdi, sonuc, '--yapilandirma-yaz', dokum], {
          cwd: KOK,
          encoding: 'utf8',
          timeout: 300_000,
        });
        const cikti = `${r.stdout}${r.stderr}`.trim();
        console.log(`[${info.project.name}, ${timezoneId}] ${s.dosya}: ${cikti}`);

        // Örnek program dökümü yazamadıysa (çıkış 3) tanısı gösterilir.
        expect(r.status, `örnek program hatası: ${cikti}`).not.toBe(3);
        expect(existsSync(dokum), `yapılandırma dökümü yazılmadı: ${cikti}`).toBe(true);
        const d = JSON.parse(readFileSync(dokum, 'utf8')) as { config: AllocationConfig; girdi_sha256: string };
        // (b) dosyadaki girdi özeti = yüklenen dosyanın SHA-256'sı.
        expect(d.girdi_sha256, 'girdi_sha256').toBe(sha256(girdi));
        // (a) dosyadaki yapılandırma = elle yazılan beklenen yapılandırma.
        deepStrictEqual(d.config, s.beklenen);
        // Bayt eşitliği.
        expect(r.status, cikti).toBe(0);
        expect(cikti).toBe(`ayni ${sha256(sonuc)}`);
      });
    }
  });
}

senaryolar('Europe/Istanbul');
senaryolar('America/New_York');
