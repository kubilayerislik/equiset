// Yeni kabuk: adım göstergesi, tema seçimi (ayarlar panelinde; kalıcılık, sistem ayarı, depolama kapalıyken).
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test, expect, htmlYolu, ayarlariAc } from './yardimci';

test('kabuk açılır: başlık, adım göstergesi ve adres', async ({ page }) => {
  await page.goto(htmlYolu);
  await expect(page).toHaveTitle('Equiset');
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 1 / 5');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await expect(page).toHaveURL(/#adim-1$/);
});

test('WASM gömülü baytlardan Worker içinde başlar: blob Worker açılır, dosya okunur, ağ isteği yok', async ({ page }) => {
  const isci = page.waitForEvent('worker');
  await page.goto(htmlYolu);
  // Worker satır içi paketten (blob:) açılır; WASM baytları sayfaya gömülüdür ve Worker'a aktarılır
  // (ayrı .wasm isteği yok: ağ yasağını fikstür sökülmede denetler).
  expect((await isci).url()).toMatch(/^blob:/);
  await page.getByTestId('dosya-girdi').setInputFiles(
    path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'testdata', 'ornek-kucuk.xlsx'),
  );
  // Okuma Worker'daki WASM çekirdeğiyle yapılır: kart çekirdeğin sayımlarını gösterir.
  await expect(page.getByTestId('dosya-karti')).toContainText('25 kişi');
  await expect(page.getByTestId('dosya-karti')).toContainText('6 bilgi');
  await expect(page.getByTestId('hata-kutusu')).toHaveCount(0);
});

test('tema seçimi (ayarlar paneli) html[data-tema]yı değiştirir ve yenilemede korunur', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto(htmlYolu);
  const html = page.locator('html');
  await expect(html).toHaveAttribute('data-tema', 'acik');
  await ayarlariAc(page);
  const acik = page.getByRole('button', { name: 'Açık', exact: true });
  const koyu = page.getByRole('button', { name: 'Koyu', exact: true });
  await expect(acik).toHaveAttribute('aria-pressed', 'true');
  await expect(koyu).toHaveAttribute('aria-pressed', 'false');
  const zeminAcik = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);

  await koyu.click();
  await expect(html).toHaveAttribute('data-tema', 'koyu');
  await expect(koyu).toHaveAttribute('aria-pressed', 'true');
  const zeminKoyu = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  expect(zeminKoyu).not.toBe(zeminAcik);
  expect(await page.evaluate(() => localStorage.getItem('equiset-tema'))).toBe('koyu');

  await page.reload();
  await expect(html).toHaveAttribute('data-tema', 'koyu');
  await ayarlariAc(page);
  await expect(page.getByRole('button', { name: 'Koyu', exact: true })).toHaveAttribute('aria-pressed', 'true');

  await page.getByRole('button', { name: 'Açık', exact: true }).click();
  await expect(html).toHaveAttribute('data-tema', 'acik');
  await page.reload();
  await expect(html).toHaveAttribute('data-tema', 'acik');
});

test.describe('sistem koyu', () => {
  test.use({ colorScheme: 'dark' });

  test('kayıtlı seçim yoksa ilk açılış koyu; tema React öncesi uygulanır', async ({ page }) => {
    // Satır içi betik React'ten önce çalışır: ilk DOMContentLoaded anında data-tema hazırdır.
    await page.addInitScript(() => {
      document.addEventListener('DOMContentLoaded', () => {
        (window as unknown as { __ilkTema: string | null }).__ilkTema =
          document.documentElement.getAttribute('data-tema');
      });
    });
    await page.goto(htmlYolu);
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'koyu');
    expect(await page.evaluate(() => (window as unknown as { __ilkTema: string | null }).__ilkTema)).toBe('koyu');
    await ayarlariAc(page);
    await expect(page.getByRole('button', { name: 'Koyu', exact: true })).toHaveAttribute('aria-pressed', 'true');
  });
});

test.describe('depolama kapalı', () => {
  test.use({ colorScheme: 'dark' });

  test('localStorage istisna atarken sayfa hatasız açılır ve sistem temasını kullanır', async ({ page }) => {
    await page.addInitScript(() => {
      const engel = () => {
        throw new DOMException('Depolama kapalı', 'SecurityError');
      };
      Storage.prototype.getItem = engel;
      Storage.prototype.setItem = engel;
    });
    await page.goto(htmlYolu);
    const html = page.locator('html');
    await expect(html).toHaveAttribute('data-tema', 'koyu');
    await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 1 / 5');
    // Seçim yalnız bu oturum için geçerli; tıklama yine çalışır.
    await ayarlariAc(page);
    await page.getByRole('button', { name: 'Açık', exact: true }).click();
    await expect(html).toHaveAttribute('data-tema', 'acik');
    // Sayfa hatası olmadığını yardimci.ts fikstürü sökülmede denetler.
  });
});

test('açılmamış adıma adresle gidilirse izin verilen en ileri adıma yönlenir', async ({ page }) => {
  await page.goto(htmlYolu);
  await expect(page).toHaveURL(/#adim-1$/);
  await page.evaluate(() => {
    location.hash = '#adim-3';
  });
  await expect(page).toHaveURL(/#adim-1$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 1 / 5');
  await expect(page.getByTestId('devam')).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Önce bir dosya seçin.');
});

test('kaldırılan #deneme adresi Dosya ekranını açar', async ({ page }) => {
  await page.goto(htmlYolu + '#deneme');
  await expect(page).toHaveURL(/#adim-1$/);
  await expect(page.getByTestId('adim-gostergesi')).toContainText('Adım 1 / 5');
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
});
