// Dört uyarı metninin Sonuç ekranında son hâlleri (sentetik, bellekte üretilen girdilerle).
// `UYARI_PNG_DIZINI` verilirse her durumun ekran görüntüsü o dizine de kaydedilir.
import type { Page } from '@playwright/test';
import { test, expect, htmlYolu } from './yardimci';
import { xlsxDosyasi, type Hucre } from './xlsx-uret.ts';

const PNG = process.env.UYARI_PNG_DIZINI;
const kimlik = (i: number) => `K${String(i + 1).padStart(3, '0')}`;

const satir = (page: Page, baslik: string) =>
  page.locator(`[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`);

async function sonucaGit(
  page: Page,
  dosya: ReturnType<typeof xlsxDosyasi>,
  ayarla: (p: Page) => Promise<void>,
  gruplar: (p: Page) => Promise<void> = async () => {},
) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await ayarla(page);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  await gruplar(page);
  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: 'Normal' }).click();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 60_000 });
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
}

async function raporuAc(page: Page) {
  await page.getByText('Ayrıntılı denge raporu').click();
  await expect(page.getByTestId('uyari-listesi')).toBeVisible();
}

async function goruntu(page: Page, ad: string) {
  if (PNG) await page.screenshot({ path: `${PNG}/${ad}.png`, fullPage: true });
}

const kapat = (page: Page, baslik: string) => page.getByRole('switch', { name: `${baslik} dengelensin` }).click();
const tabaka = (page: Page, baslik: string) =>
  satir(page, baslik).getByRole('checkbox', { name: 'Her seçeneği gruplara birebir eşit dağıt' }).check();

const OLCUT_SON =
  'Seçtiğiniz bilgiler ya herkeste aynı ya da birebir eşit dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.';

test('OLCUT_YOK: tabakasız', async ({ page }) => {
  const s: Hucre[][] = [['Kimlik', 'Sabit', 'Yaş']];
  for (let i = 0; i < 20; i++) s.push([kimlik(i), 5, 20 + i]);
  await sonucaGit(page, xlsxDosyasi('olcut-yok.xlsx', s), async (p) => {
    await kapat(p, 'Yaş');
    const sabit = p.getByRole('switch', { name: 'Sabit dengelensin' });
    if ((await sabit.getAttribute('aria-checked')) !== 'true') await sabit.click();
  });
  await raporuAc(page);
  await expect(page.getByTestId('uyari-listesi')).toContainText(
    `Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu. ${OLCUT_SON}`,
  );
  await goruntu(page, '1-olcut-yok-tabakasiz');
});

test('OLCUT_YOK: tabakalı', async ({ page }) => {
  const s: Hucre[][] = [['Kimlik', 'Cinsiyet']];
  for (let i = 0; i < 20; i++) s.push([kimlik(i), i % 2 ? 'Erkek' : 'Kadın']);
  await sonucaGit(page, xlsxDosyasi('olcut-yok-tabakali.xlsx', s), (p) => tabaka(p, 'Cinsiyet'));
  await raporuAc(page);
  await expect(page.getByTestId('uyari-listesi')).toContainText(
    `Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre birebir eşit dağıtıldı; geri kalanı rastgele belirlendi. ${OLCUT_SON}`,
  );
  await goruntu(page, '2-olcut-yok-tabakali');
});

test('RANK_DUSUK', async ({ page }) => {
  const s: Hucre[][] = [['Kimlik', 'A', 'B', 'Toplam']];
  for (let i = 0; i < 40; i++) {
    const a = ((i * 37) % 101) + 0.5;
    const b = ((i * 53) % 97) + 0.25;
    s.push([kimlik(i), a, b, a + b]);
  }
  await sonucaGit(page, xlsxDosyasi('rank-dusuk.xlsx', s), async () => {});
  await raporuAc(page);
  await expect(page.getByTestId('uyari-listesi')).toContainText(
    'Seçtiğiniz bilgilerden bazıları birbirini tekrarlıyor: biri bilinince diğeri de biliniyor. Bunlar dengelemeye bir kez katıldı; bu sonucu etkilemez. İsterseniz tekrarlayan bilgilerden birini kapatabilirsiniz.',
  );
  await goruntu(page, '3-rank-dusuk');
});

test('TABAKALAMA_KAPALI', async ({ page }) => {
  const s: Hucre[][] = [['Kimlik', 'Yaş', 'Kod']];
  // Her seçenekte yalnız 2 kişi: gruplara bölünemez.
  for (let i = 0; i < 20; i++) s.push([kimlik(i), 20 + ((i * 7) % 30), `S${Math.floor(i / 2)}`]);
  await sonucaGit(page, xlsxDosyasi('tabakalama-kapali.xlsx', s), (p) => tabaka(p, 'Kod'), async (p) => {
    await p.getByRole('spinbutton', { name: 'Birinci grubun kişi sayısı' }).fill('5');
    await p.getByRole('spinbutton', { name: 'İkinci grubun kişi sayısı' }).fill('5');
  });
  await raporuAc(page);
  const ortak =
    'bazı seçenekler çok az kişide olduğu için gruplar bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. Birebir eşitlik gerekiyorsa az kişili seçenekleri birleştirmeyi ya da birebir eşit dağıtımı daha az bilgiyle yapmayı deneyin.';
  const tek = `“Kod” bilgisine göre birebir eşit dağıtım yapılamadı: ${ortak}`;
  await expect(page.getByTestId('uyari-listesi')).toContainText(tek);
  await expect(page.locator('[data-testid="durum-satiri"][data-baslik="Kod"]')).toContainText(tek);
  await goruntu(page, '4-tabakalama-kapali');
});

test('BIRLESIK_HUCRE', async ({ page }) => {
  const s: Hucre[][] = [['Kimlik', 'Cinsiyet', 'Yaş']];
  for (let i = 0; i < 20; i++) s.push([kimlik(i), i % 4 === 0 ? (i % 8 === 0 ? 'Kadın' : 'Erkek') : null, 20 + ((i * 3) % 17)]);
  await sonucaGit(page, xlsxDosyasi('birlesik.xlsx', s, ['B2:B5', 'B6:B9']), async () => {});
  await raporuAc(page);
  await expect(page.getByTestId('uyari-listesi')).toContainText(
    "Dosyada 2 birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.",
  );
  await goruntu(page, '5-birlesik-hucre');
});
