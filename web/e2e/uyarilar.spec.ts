// Dört uyarı metninin Sonuç ekranında son hâlleri (sentetik, bellekte üretilen girdilerle).
// `UYARI_PNG_DIZINI` verilirse her durumun ekran görüntüsü o dizine de kaydedilir.
import type { Page } from '@playwright/test';
import { test, expect, htmlYolu, sabitTohum } from './yardimci';
import { xlsxDosyasi, type Hucre } from './xlsx-uret.ts';

/** `Şube`'yi (herkeste aynı sütun) kategorik olarak açık tutan sentetik ayar şablonu. */
const SABIT_SABLON = {
  name: 'sabit-sablon.json',
  mimeType: 'application/json',
  buffer: Buffer.from(
    JSON.stringify({
      sablon_surumu: 1,
      sutunlar: [
        { baslik: 'Kimlik', rol: 'id', birlestirmeler: [], ondalik_ayirici: 'otomatik' },
        { baslik: 'Yaş', rol: 'numeric', birlestirmeler: [], ondalik_ayirici: 'otomatik' },
        { baslik: 'Şube', rol: 'categorical', birlestirmeler: [], ondalik_ayirici: 'otomatik' },
      ],
      p_a: '0.01',
      eksik: 'mean_indicator',
      grup_etiketleri: ['Deney', 'Kontrol'],
    }),
  ),
};

const PNG = process.env.UYARI_PNG_DIZINI;
const kimlik = (i: number) => `K${String(i + 1).padStart(3, '0')}`;

const satir = (page: Page, baslik: string) =>
  page.locator(`[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`);

async function sonucaGit(
  page: Page,
  dosya: ReturnType<typeof xlsxDosyasi>,
  ayarla: (p: Page) => Promise<void>,
  gruplar: (p: Page) => Promise<void> = async () => {},
  sablon = false,
) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto(htmlYolu);
  if (sablon) {
    await page.getByTestId('sablon-girdi').setInputFiles(SABIT_SABLON);
    await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  }
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await ayarla(page);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  await gruplar(page);
  const gelismis = page.locator('details', { has: page.locator('summary', { hasText: 'Gelişmiş' }) });
  if ((await gelismis.getAttribute('open')) === null) await gelismis.locator('summary').click();
  await page.getByRole('group', { name: 'Denge hassasiyeti' }).getByRole('button', { name: '0,05', exact: true }).click();
  await sabitTohum(page);
  await expect(page.getByTestId('devam')).toBeEnabled();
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

const tabaka = (page: Page, baslik: string) =>
  satir(page, baslik).getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' }).check();

const OLCUT_SON =
  'Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.';

test('OLCUT_YOK: tabakasız', async ({ page }) => {
  // v0.3.1: herkeste aynı sütun şablonla da açık kalamaz (kullanılamaz, kilitli). Tek değer +
  // boşlar olan tek bilgi "Gruplara alma" ile atananlarda herkeste aynı olur; dengelenecek
  // başka bilgi yok.
  const s: Hucre[][] = [['Kimlik', 'Şube']];
  for (let i = 0; i < 24; i++) s.push([kimlik(i), i % 3 === 0 ? null : 'A']);
  await sonucaGit(
    page,
    xlsxDosyasi('olcut-yok.xlsx', s),
    async (p) => {
      await p.getByRole('switch', { name: 'Şube dengelensin' }).click();
      await expect(p.getByRole('switch', { name: 'Şube dengelensin' })).toHaveAttribute('aria-checked', 'true');
    },
    async (p) => {
      await p.locator('summary', { hasText: 'Gelişmiş' }).click();
      await p.getByRole('group', { name: 'Bilgisi eksik kişiler' }).getByRole('button', { name: 'Gruplara alma' }).click();
    },
  );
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
    `Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre orantılı dağıtıldı; geri kalanı rastgele belirlendi. ${OLCUT_SON}`,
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
    'bazı seçenekler çok az kişide olduğu için gruplar bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.';
  const tek = `“Kod” bilgisine göre orantılı dağıtım yapılamadı: ${ortak}`;
  await expect(page.getByTestId('uyari-listesi')).toContainText(tek);
  await expect(page.locator('[data-testid="durum-satiri"][data-baslik="Kod"]')).toContainText(tek);
  // Çöktüğünde ekranda yalnız TABAKALAMA_KAPALI kalır; çıktı dosyası ikisini de taşır.
  await expect(page.getByTestId('uyari-listesi')).toContainText('TABAKALAMA_KAPALI');
  await expect(page.getByText('TABAKA_BIRLESTIRILDI')).toHaveCount(0);
  await expect(page.getByTestId('durum-listesi')).not.toContainText('az kişi olduğu için');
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

test('şablonun açık tuttuğu herkeste aynı bilgi: kapalı, kilitli, gözden geçirilip onaylanır; sonuçta yer almaz', async ({ page }) => {
  // v0.3.1 (tasarım §4.2): şablon seçenek derken dosya kullanılamaz öneriyorsa sütun kullanılamaz,
  // kapalı ve "gözden geçirin" olur. Sayım onu "yeni" diye anmaz.
  const s: Hucre[][] = [['Kimlik', 'Yaş', 'Şube']];
  for (let i = 0; i < 24; i++) s.push([kimlik(i), 18 + ((i * 7) % 40), 'A']);
  await sonucaGit(page, xlsxDosyasi('sabit-sablonlu.xlsx', s), async (p) => {
    const sube = p.getByRole('switch', { name: 'Şube dengelensin' });
    await expect(sube).toHaveAttribute('aria-checked', 'false');
    await expect(sube).toBeDisabled();
    await expect(satir(p, 'Şube').getByTestId('rozet')).toHaveText('Gözden geçirin');
    await expect(p.getByTestId('devam-nedeni')).toHaveText('1 bilgiyi gözden geçirip onaylayın.');
    for (const b of await p.getByRole('button', { name: /^Onayla:/ }).all()) await b.click();
  }, async () => {}, true);
  await expect(page.locator('[data-testid="durum-satiri"][data-baslik="Şube"]')).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('● Gruplar dengeli');
  await page.getByText('Ayrıntılı denge raporu').click();
  await expect(page.getByTestId('love-okunan').filter({ hasText: /^Yaş: (küçük fark; )?fark / })).toHaveCount(1);
  await expect(page.getByTestId('love-okunan').filter({ hasText: /^Şube/ })).toHaveCount(0);
});

test('tek değer + boşlar: Bilgiler kilitlemez; "Gruplara alma" ile atananlarda herkeste aynı olur', async ({ page }) => {
  const s: Hucre[][] = [['Kimlik', 'Yaş', 'Şube']];
  for (let i = 0; i < 24; i++) s.push([kimlik(i), 18 + ((i * 7) % 40), i % 3 === 0 ? null : 'A']);
  await sonucaGit(
    page,
    xlsxDosyasi('tek-deger-bos.xlsx', s),
    async (p) => {
      const sube = p.getByRole('switch', { name: 'Şube dengelensin' });
      await expect(sube).toBeEnabled();
      await sube.click();
      await expect(sube).toHaveAttribute('aria-checked', 'true');
    },
    async (p) => {
      await p.locator('summary', { hasText: 'Gelişmiş' }).click();
      await p.getByRole('group', { name: 'Bilgisi eksik kişiler' }).getByRole('button', { name: 'Gruplara alma' }).click();
    },
  );
  await expect(page.locator('[data-testid="durum-satiri"][data-baslik="Şube"]')).toContainText('— Herkeste aynı');
  await expect(page.locator('[data-testid="durum-satiri"][data-baslik="Yaş"]')).not.toContainText('Herkeste aynı');
  await page.getByText('Ayrıntılı denge raporu').click();
  await expect(page.getByTestId('love-okunan').filter({ hasText: /^Yaş: (küçük fark; )?fark / })).toHaveCount(1);
  await expect(page.getByTestId('love-okunan').filter({ hasText: /^Şube/ })).toHaveCount(0);
});
