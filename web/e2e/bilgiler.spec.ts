// "Hangi bilgiler dengelensin?" ekranı (tasarım §5.2, §6.3): ayırıcı sorusu, çelişki, Tümü,
// tabaka, "Diğer", şablon eşleştirmesi, kimlik sorusu; adım geçişi ve odak.
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Page } from '@playwright/test';
import { test, expect, htmlYolu } from './yardimci';
import {
  belirsizDosya,
  bilinmiyorDosyasi,
  bosSutunluDosya,
  kimlikBenzeriDosyasi,
  kimlikBenzeriSecenekDosyasi,
  kimlikDosyasi,
  sabitSutunluDosya,
  tekDegerBosDosyasi,
} from './fikstur/bilgiler.ts';
import AxeBuilder from '@axe-core/playwright';
import { tr } from '../src/metin/tr.ts';

// metinler-v031.ts kalktı (Görev 7b); metinler Türkçe metin kümesinde, adlar aynı.
const COK_SECENEK_BILGISI = tr.bilgiler.cokSecenekBilgisi;
const KIMLIK_BENZERI_NEDENI = tr.bilgiler.kimlikBenzeriNedeni;

const buDizin = path.dirname(fileURLToPath(import.meta.url));
const testdata = (ad: string) => path.resolve(buDizin, '..', '..', 'testdata', ad);
const SURUM_SONUCU = testdata('surumler/v0.1.0-ornek-kucuk-sonuc.xlsx');

type Girdi = string | ReturnType<typeof belirsizDosya>;

/** Dosyayı (isteğe bağlı şablonla) okur ve Bilgiler ekranına geçer. */
async function bilgilereGec(page: Page, dosya: Girdi, sablon = false) {
  await page.goto(htmlYolu);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
  if (sablon) {
    await page.getByTestId('sablon-girdi').setInputFiles(SURUM_SONUCU);
    await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  }
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible();
  await expect(page.getByTestId('devam')).toBeEnabled();
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Hangi bilgiler dengelensin?');
}

const satir = (page: Page, baslik: string) =>
  page.locator(`[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`);
const anahtar = (page: Page, baslik: string) => page.getByRole('switch', { name: `${baslik} dengelensin` });
const tumu = (page: Page) => page.getByRole('switch', { name: 'Tüm bilgileri aç ya da kapat' });

/** Ekran kökünün (main) aldığı bütün sınıf değerlerini kaydeder. */
async function siniflariKaydet(page: Page) {
  await page.evaluate(() => {
    const w = window as unknown as { __ekranSiniflari: string[] };
    w.__ekranSiniflari = [];
    const kaydet = (el: Element) => w.__ekranSiniflari.push(el.className);
    new MutationObserver((kayitlar) => {
      for (const k of kayitlar) {
        if (k.type === 'attributes' && (k.target as Element).matches?.('[data-testid="ekran"]'))
          kaydet(k.target as Element);
        for (const n of k.addedNodes)
          if (n instanceof Element) n.querySelectorAll('[data-testid="ekran"]').forEach(kaydet);
        for (const n of k.addedNodes)
          if (n instanceof Element && n.matches('[data-testid="ekran"]')) kaydet(n);
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] });
  });
}
const kaydedilenSiniflar = (page: Page) =>
  page.evaluate(() => (window as unknown as { __ekranSiniflari: string[] }).__ekranSiniflari.join(' | '));

test('belirsiz ayırıcı: soru ve okunuş düğmeleri; seçim sonrası çelişki engeli; kapatınca Devam etkin', async ({ page }) => {
  await bilgilereGec(page, belirsizDosya());
  const maas = satir(page, 'Maaş');
  await expect(maas).toContainText('Sayı');
  const soru = maas.getByTestId('ayirici-sorusu');
  await expect(soru).toContainText('Maaş sütununda 12.500 yazıyor. Bu 12 bin 500 mü, yoksa 12,5 mi?');
  const devam = page.getByTestId('devam');
  await expect(devam).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Maaş sütunu için bir seçim yapın.');
  const binlik = soru.getByRole('button', { name: '12 bin 500' });
  const ondalik = soru.getByRole('button', { name: '12,5' });
  await expect(binlik).toHaveAttribute('aria-pressed', 'false');
  await ondalik.click();
  await expect(ondalik).toHaveAttribute('aria-pressed', 'true');
  await expect(binlik).toHaveAttribute('aria-pressed', 'false');

  // Çelişkili sütun açıkken Devam pasif; danger kutusu ve kod.
  await expect(page.getByTestId('devam-nedeni')).toHaveText(
    'Puan sütunundaki sayılar okunamıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.',
  );
  const celiski = satir(page, 'Puan').getByTestId('hata-kutusu');
  await expect(celiski.locator('p').first()).toHaveText(
    '“Puan” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.',
  );
  // Yönlendirme (spec §7): kod satırı yok.
  await expect(celiski.locator('code')).toHaveCount(0);
  await anahtar(page, 'Puan').click();
  await expect(anahtar(page, 'Puan')).toHaveAttribute('aria-checked', 'false');
  await expect(satir(page, 'Puan').getByTestId('hata-kutusu')).toHaveCount(0);
  // Kapalı sayı sütununda çelişki kilitlemez; uyarı ve ayırıcı seçimi kalır (APA tablosu için).
  await expect(satir(page, 'Puan').getByTestId('kapali-celiski')).toBeVisible();
  await expect(devam).toBeEnabled();

  // Türü değiştir: sayısal ↔ kategorik; kategorikte çelişki engel değildir.
  await anahtar(page, 'Puan').click();
  await expect(devam).toBeDisabled();
  await satir(page, 'Puan').getByRole('button', { name: 'türü değiştir: Puan' }).click();
  await expect(satir(page, 'Puan')).toContainText('20 seçenek');
  await expect(satir(page, 'Puan').getByText('Her seçeneği gruplara orantılı dağıt')).toBeVisible();
  await expect(devam).toBeEnabled();
  await devam.click();
  await expect(page).toHaveURL(/#adim-3$/);
});

test('Tümü anahtarı hepsini kapatıp açar; durum metni; hiç bilgi yoksa Devam pasif', async ({ page }) => {
  await bilgilereGec(page, testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('kimlik-satiri')).toContainText('Kişileri tanıtan sütun: Kimlik');
  // Kimlik sütunu listede yer almaz.
  await expect(page.getByTestId('bilgi-satiri')).toHaveCount(5);
  await expect(satir(page, 'Kimlik')).toHaveCount(0);
  await expect(satir(page, 'Cinsiyet')).toContainText('2 seçenek');
  await expect(satir(page, 'Yaş')).toContainText('Sayı');
  const durum = page.getByTestId('tumu-durumu');
  await expect(durum).toHaveText('Açık: 5 / 5');
  await expect(tumu(page)).toHaveAttribute('aria-checked', 'true');

  await tumu(page).click();
  await expect(durum).toHaveText('Açık: 0 / 5');
  await expect(tumu(page)).toHaveAttribute('aria-checked', 'false');
  await expect(page.getByTestId('devam')).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('En az bir bilgi seçin.');
  // Kapalı kategorikte tabaka kutusu yok.
  await expect(
    satir(page, 'Cinsiyet').getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' }),
  ).toHaveCount(0);

  await tumu(page).click();
  await expect(durum).toHaveText('Açık: 5 / 5');
  await anahtar(page, 'Şube').click();
  await expect(durum).toHaveText('Açık: 4 / 5');
  await expect(tumu(page)).toHaveAttribute('aria-checked', 'false');
  await expect(page.getByTestId('devam')).toBeEnabled();

  const tabaka = satir(page, 'Cinsiyet').getByRole('checkbox', { name: 'Her seçeneği gruplara orantılı dağıt' });
  await expect(tabaka).not.toBeChecked();
  // Kutunun altındaki yardım satırı (metin tablosu c); kutunun açıklaması olarak bağlı.
  const yardim =
    'İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir.';
  await expect(satir(page, 'Cinsiyet').getByTestId('esit-dagit-yardimi')).toHaveText(yardim);
  await expect(tabaka).toHaveAccessibleDescription(yardim);
  await expect(satir(page, 'Yaş').getByTestId('esit-dagit-yardimi')).toHaveCount(0);
  await tabaka.check();
  await expect(tabaka).toBeChecked();
});

// Görev 24 (metin tablosu a, b): başlığın altındaki iki satır; anahtarın yanındaki durum yazısı
// 900 pikselde ve üstünde görünür, altında gizlenir (yalnızca alt satır kalır). Erişilebilir ad değişmez.
test('başlık altı iki satır; anahtarın yanında "dengelenir / dengelenmez", 900 pikselin altında gizli', async ({ page }) => {
  await page.setViewportSize({ width: 1000, height: 900 });
  await bilgilereGec(page, testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('bilgiler-alt-satiri')).toHaveText(
    'Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır.',
  );
  await expect(page.getByTestId('tur-yardimi')).toHaveText(
    '“türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır.',
  );
  const yas = satir(page, 'Yaş').getByTestId('anahtar-durumu');
  await expect(yas).toBeVisible();
  await expect(yas).toHaveText('dengelenir');
  await anahtar(page, 'Yaş').click();
  await expect(anahtar(page, 'Yaş')).toHaveAttribute('aria-checked', 'false');
  await expect(yas).toHaveText('dengelenmez');
  // Ekran okuyucu durumu anahtardan (aria-checked) duyar; yazı yinelenmez, ad aynı kalır.
  await expect(anahtar(page, 'Yaş')).toHaveAccessibleName('Yaş dengelensin');
  await expect(yas).toHaveAttribute('aria-hidden', 'true');

  await page.setViewportSize({ width: 800, height: 900 });
  await expect(yas).toBeHidden();
  await expect(page.getByTestId('anahtar-durumu').first()).toBeHidden();
  await expect(page.getByTestId('bilgiler-alt-satiri')).toBeVisible();
  await expect(page.getByTestId('tur-yardimi')).toBeVisible();

  await page.setViewportSize({ width: 900, height: 900 });
  await expect(yas).toBeVisible();
});

test('kişileri tanıtan sütun değiştirilir; yoksa satır numarası metni ve "seç"', async ({ page }) => {
  await bilgilereGec(page, testdata('ornek-kucuk.xlsx'));
  const ust = page.getByTestId('kimlik-satiri');
  await ust.getByRole('button', { name: 'Kişileri tanıtan sütunu değiştir' }).click();
  await ust.getByTestId('kimlik-secimi').selectOption({ label: 'Yok (Excel satır numarası)' });
  await expect(ust).toContainText(
    'Kişileri tanıtan bir sütun bulunamadı; kişiler Excel satır numarasıyla tanınacak.',
  );
  // Eski kimlik listeye kapalı bilgi olarak döner.
  await expect(anahtar(page, 'Kimlik')).toHaveAttribute('aria-checked', 'false');
  await expect(page.getByTestId('devam')).toBeEnabled();
  await ust.getByRole('button', { name: 'Kişileri tanıtan sütunu seç' }).click();
  await ust.getByTestId('kimlik-secimi').selectOption({ label: 'Kimlik' });
  await expect(ust).toContainText('Kişileri tanıtan sütun: Kimlik');
  await expect(satir(page, 'Kimlik')).toHaveCount(0);
});

test('liste 900 px üstünde iki sütun, altında tek sütun', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await bilgilereGec(page, testdata('ornek-kucuk.xlsx'));
  const sutunSayisi = () =>
    page
      .getByTestId('bilgi-listesi')
      .evaluate((el) => getComputedStyle(el).gridTemplateColumns.split(' ').filter(Boolean).length);
  expect(await sutunSayisi()).toBe(2);
  await page.setViewportSize({ width: 600, height: 900 });
  await expect.poll(sutunSayisi).toBe(1);
  // Dar ekranda yatay kaydırma yok.
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});

test('"Diğer" önerisi: Ayrı tut / Birleştir; çok düzeyli sütunun uyarısı satırın altında', async ({ page }) => {
  await bilgilereGec(page, testdata('tabakali-600.xlsx'));
  const il = satir(page, 'İl');
  const diger = il.getByTestId('diger-onerisi');
  await expect(diger).toContainText('Az görülen 2 seçenek (Bursa, Trabzon) “Diğer” adıyla birlikte ele alınacak.');
  await diger.getByRole('button', { name: 'Ayrı tut' }).click();
  await expect(diger).toContainText('Az görülen 2 seçenek (Bursa, Trabzon) ayrı tutulacak.');
  await diger.getByRole('button', { name: 'Birleştir' }).click();
  await expect(diger).toContainText('“Diğer” adıyla birlikte ele alınacak.');
  // Öneri, ayrıca "az kişide görülen seçenekler" uyarısıyla yinelenmez.
  await expect(il).not.toContainText('çok az kişide görülen');

  await page.goto('about:blank');
  await bilgilereGec(page, testdata('cok-duzeyli.xlsx'));
  const meslek = satir(page, 'Meslek');
  await expect(anahtar(page, 'Meslek')).toHaveAttribute('aria-checked', 'false');
  await expect(meslek.getByTestId('sutun-uyarisi')).toHaveText(
    '“Meslek” sütununda 40 farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; bu bilgiyi açmadan önce az kişili seçenekleri birleştirmeyi düşünün.',
  );
});

test('şablonla: bilgi bandı, "Yeni" rozeti; onaylanmadan Devam pasif', async ({ page }) => {
  await bilgilereGec(page, testdata('tabakali-600.xlsx'), true);
  await expect(page.getByTestId('sablon-bandi')).toHaveText(
    'Önceki ayarlar uygulandı. Bu dosyada 2 yeni bilgi var; gözden geçirip onaylayın.',
  );
  const devam = page.getByTestId('devam');
  await expect(devam).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Yeni 2 bilgiyi onaylayın.');
  await expect(satir(page, 'Puan').getByTestId('rozet')).toHaveText('Yeni');
  await expect(satir(page, 'Yaş').getByTestId('rozet')).toHaveCount(0);
  await satir(page, 'Puan').getByRole('button', { name: 'Onayla: Puan' }).click();
  await expect(satir(page, 'Puan').getByTestId('rozet')).toHaveCount(0);
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Yeni 1 bilgiyi onaylayın.');
  await satir(page, 'Gelir').getByRole('button', { name: 'Onayla: Gelir' }).click();
  await expect(devam).toBeEnabled();
});

test('kimlik çakışması: tek düz soru, iki düğme; yanıtlanmadan Devam pasif; yanıt tek kimlik bırakır', async ({ page }) => {
  await bilgilereGec(page, kimlikDosyasi(true), true);
  const soru = page.getByTestId('kimlik-sorusu');
  await expect(soru).toHaveText(/^Kişileri tanıtan sütun hangisi: “Kimlik” mi, “Öğrenci No” mu\?/);
  await expect(soru.getByRole('button')).toHaveText(['Kimlik', 'Öğrenci No']);
  await expect(soru).toHaveClass(/bg-warning-bg/);
  await expect(page.getByTestId('devam')).toBeDisabled();
  await expect(page.getByTestId('devam-nedeni')).toHaveText('Kişileri tanıtan sütunu seçin.');
  // Soruyla birlikte ayrı bir bant ya da açıklama yok: yalnız şablon bandı.
  // Bant yalnız eşleşmeyi özetler; sorudaki yeni kimlik "yeni bilgi" sayılmaz.
  await expect(page.getByTestId('sablon-bandi')).toHaveText(
    'Önceki ayarlar uygulandı. “Öğrenim düzeyi”, “İl” ve “Şube” bu dosyada yok, atlandı.',
  );
  await expect(page.getByTestId('kimlik-satiri')).not.toContainText('bulunamadı');
  // Sorudaki sütunlar soruyla onaylanır: listede ayrıca rozet ya da Onayla yok.
  await expect(satir(page, 'Öğrenci No').getByTestId('rozet')).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^Onayla/ })).toHaveCount(0);

  await soru.getByRole('button', { name: 'Öğrenci No' }).click();
  await expect(page.getByTestId('kimlik-sorusu')).toHaveCount(0);
  await expect(page.getByTestId('kimlik-satiri')).toContainText('Kişileri tanıtan sütun: Öğrenci No');
  await expect(satir(page, 'Öğrenci No')).toHaveCount(0);
  await expect(anahtar(page, 'Kimlik')).toHaveAttribute('aria-checked', 'false');
  await expect(page.getByTestId('devam')).toBeEnabled();
});

test('şablonun kimliği dosyada yoksa yeni kimlik sütunu üst satırda onaylanır', async ({ page }) => {
  await bilgilereGec(page, kimlikDosyasi(false), true);
  await expect(page.getByTestId('kimlik-sorusu')).toHaveCount(0);
  const ust = page.getByTestId('kimlik-satiri');
  await expect(ust).toContainText('Kişileri tanıtan sütun: Öğrenci No');
  await expect(satir(page, 'Öğrenci No')).toHaveCount(0);
  await expect(page.getByTestId('sablon-bandi')).toHaveText(
    'Önceki ayarlar uygulandı. 1 bilgiyi gözden geçirip onaylayın. “Kimlik”, “Öğrenim düzeyi”, “İl” ve “Şube” bu dosyada yok, atlandı.',
  );
  // Gözden geçirilecek sütun "yeni" diye sayılmaz (bandın sözüyle).
  await expect(page.getByTestId('devam-nedeni')).toHaveText('1 bilgiyi gözden geçirip onaylayın.');
  await ust.getByRole('button', { name: 'Onayla: Öğrenci No' }).click();
  await expect(ust.getByRole('button', { name: /^Onayla/ })).toHaveCount(0);
  await expect(page.getByTestId('devam')).toBeEnabled();
});

test('adım değişince yönlü geçiş sınıfı ve h1 odağı; aynı adımda anahtar (Boşluk) geçiş eklemez, odak yerinde', async ({ page }) => {
  await page.goto(htmlYolu);
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('devam')).toBeEnabled();
  await siniflariKaydet(page);
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  expect(await kaydedilenSiniflar(page)).toContain('ekran-gecis-ileri');
  await expect(page.getByRole('heading', { level: 1 })).toBeFocused();

  await siniflariKaydet(page);
  const ekran = await page.getByTestId('ekran').elementHandle();
  const yas = anahtar(page, 'Yaş');
  await yas.focus();
  await page.keyboard.press('Space');
  await expect(yas).toHaveAttribute('aria-checked', 'false');
  await expect(yas).toBeFocused();
  await page.keyboard.press('Space');
  await expect(yas).toHaveAttribute('aria-checked', 'true');
  await expect(yas).toBeFocused();
  expect(await kaydedilenSiniflar(page)).not.toContain('ekran-gecis');
  await expect(page.getByTestId('ekran')).not.toHaveClass(/ekran-gecis/);
  // Ekran yeniden kurulmadı (aynı öğe).
  expect(await ekran!.evaluate((el) => el.isConnected)).toBe(true);

  // Geri: yön geri.
  await siniflariKaydet(page);
  await page.getByRole('button', { name: 'Geri' }).click();
  await expect(page).toHaveURL(/#adim-1$/);
  expect(await kaydedilenSiniflar(page)).toContain('ekran-gecis-geri');
  await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
});

test.describe('hareketi azalt', () => {
  test.use({ reducedMotion: 'reduce' });

  test('adım değişince geçiş sınıfı eklenmez; odak yine h1', async ({ page }) => {
    await page.goto(htmlYolu);
    await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
    await expect(page.getByTestId('devam')).toBeEnabled();
    await siniflariKaydet(page);
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-2$/);
    await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
    expect(await kaydedilenSiniflar(page)).not.toContain('ekran-gecis');
  });
});

test('kimlik seçim listesi klavyeyle gezilir: oklar seçer, liste odaktan çıkana dek kalır; Escape odağı "değiştir"e verir', async ({ page }) => {
  await bilgilereGec(page, testdata('ornek-kucuk.xlsx'));
  const ust = page.getByTestId('kimlik-satiri');
  await ust.getByRole('button', { name: 'Kişileri tanıtan sütunu değiştir' }).click();
  const secim = ust.getByTestId('kimlik-secimi');
  await expect(secim).toBeFocused();
  // Windows/Linux'ta odaktaki <select>'te Aşağı ok değeri hemen değiştirir (change). macOS'ta
  // Chromium ve WebKit oklarla açılır menüyü açar; orada aynı değişiklik selectOption ile yapılır.
  const sonraki = async () => {
    if (process.platform === 'darwin') {
      const i = await secim.evaluate((el: HTMLSelectElement) => el.selectedIndex);
      await secim.selectOption({ index: i + 1 });
    } else await secim.press('ArrowDown');
  };
  // Başta "Kimlik" (2. seçenek) seçili: iki adım → 4. seçenek "Cinsiyet".
  await sonraki();
  await expect(ust).toContainText('Kişileri tanıtan sütun: Yaş');
  await expect(secim).toBeVisible();
  await expect(secim).toBeFocused();
  await sonraki();
  await expect(ust).toContainText('Kişileri tanıtan sütun: Cinsiyet');
  await expect(secim).toBeFocused();
  expect(await secim.evaluate((el: HTMLSelectElement) => el.selectedIndex)).toBe(3);
  await secim.press('Escape');
  await expect(ust.getByTestId('kimlik-secimi')).toHaveCount(0);
  await expect(ust.getByRole('button', { name: 'Kişileri tanıtan sütunu değiştir' })).toBeFocused();

  // Odaktan çıkınca kapanır.
  await ust.getByRole('button', { name: 'Kişileri tanıtan sütunu değiştir' }).click();
  await expect(secim).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(ust.getByTestId('kimlik-secimi')).toHaveCount(0);
});

test('klavyeyle Onayla ve kimlik sorusu yanıtı: odak body\'ye düşmez, yakındaki denetime geçer', async ({ page }) => {
  const odakBodyMi = () => page.evaluate(() => document.activeElement === document.body);

  await bilgilereGec(page, testdata('tabakali-600.xlsx'), true);
  const onayla = satir(page, 'Puan').getByRole('button', { name: 'Onayla: Puan' });
  await onayla.focus();
  await page.keyboard.press('Enter');
  await expect(onayla).toHaveCount(0);
  expect(await odakBodyMi()).toBe(false);
  await expect(anahtar(page, 'Puan')).toBeFocused();

  await page.goto('about:blank');
  await bilgilereGec(page, kimlikDosyasi(true), true);
  await page.getByTestId('kimlik-sorusu').getByRole('button', { name: 'Kimlik' }).focus();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('kimlik-sorusu')).toHaveCount(0);
  expect(await odakBodyMi()).toBe(false);
  await expect(page.getByRole('button', { name: 'Kişileri tanıtan sütunu değiştir' })).toBeFocused();

  await page.goto('about:blank');
  await bilgilereGec(page, kimlikDosyasi(false), true);
  const ustOnay = page.getByTestId('kimlik-satiri').getByRole('button', { name: 'Onayla: Öğrenci No' });
  await ustOnay.focus();
  await page.keyboard.press('Space');
  await expect(ustOnay).toHaveCount(0);
  expect(await odakBodyMi()).toBe(false);
  await expect(page.getByRole('button', { name: 'Kişileri tanıtan sütunu değiştir' })).toBeFocused();
});

test('sayı olmayan değerler okuma sırasında sütunun altında görünür; kategorik yapınca kalkar', async ({ page }) => {
  await bilgilereGec(page, bilinmiyorDosyasi());
  const metin = '3 kişide “Gelir” yerine “bilinmiyor” yazıyor. Bu kişilerin “Gelir” bilgisi boş sayılacak.';
  const uyari = satir(page, 'Gelir').getByTestId('sutun-uyarisi');
  // Öneri kategorik: sayısal yapınca uyarı çıkar.
  await expect(uyari).toHaveCount(0);
  await page.getByRole('button', { name: 'türü değiştir: Gelir' }).click();
  await expect(uyari).toHaveText(metin);
  await expect(page.getByText(metin)).toHaveCount(1);
  // Kapatınca kalkar, açınca gelir.
  await anahtar(page, 'Gelir').click();
  await expect(uyari).toHaveCount(0);
  await anahtar(page, 'Gelir').click();
  await expect(uyari).toHaveText(metin);
  // Kategorik yapınca kalkar.
  await page.getByRole('button', { name: 'türü değiştir: Gelir' }).click();
  await expect(uyari).toHaveCount(0);
});

// Görev 33 (proje sahibi, 20 Aralık 2026): uyarı o anki eksik veri yöntemiyle kurulur; Gruplar
// adımında yöntem değişip Bilgiler'e dönülünce metin güncellenir.
test('sayı olmayan değer uyarısı: "Gruplara alma" seçilip Bilgiler\'e dönülünce ek cümle; geri alınınca kalkar', async ({
  page,
}) => {
  await bilgilereGec(page, bilinmiyorDosyasi());
  const temel = '3 kişide “Gelir” yerine “bilinmiyor” yazıyor. Bu kişilerin “Gelir” bilgisi boş sayılacak.';
  const ek = 'Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak.';
  const uyari = satir(page, 'Gelir').getByTestId('sutun-uyarisi');
  await page.getByRole('button', { name: 'türü değiştir: Gelir' }).click();
  // Varsayılan yöntem "Gruplara al": metin değişmez.
  await expect(uyari).toHaveText(temel);

  const yontemSec = async (ad: 'Gruplara al' | 'Gruplara alma') => {
    await page.getByTestId('devam').click();
    await expect(page).toHaveURL(/#adim-3$/);
    const gelismis = page.locator('details', { has: page.locator('summary', { hasText: 'Gelişmiş' }) });
    if (!(await gelismis.evaluate((el) => (el as HTMLDetailsElement).open)))
      await page.locator('summary', { hasText: 'Gelişmiş' }).click();
    const grup = page.getByRole('group', { name: 'Bilgisi eksik kişiler' });
    await grup.getByRole('button', { name: ad, exact: true }).click();
    await expect(grup.getByRole('button', { name: ad, exact: true })).toHaveAttribute('aria-pressed', 'true');
    await page.getByRole('button', { name: 'Geri' }).click();
    await expect(page).toHaveURL(/#adim-2$/);
  };

  await yontemSec('Gruplara alma');
  await expect(uyari).toHaveText(`${temel} ${ek}`);
  await yontemSec('Gruplara al');
  await expect(uyari).toHaveText(temel);
});

test('herkeste aynı sütun: anahtar kapalı ve pasif, açıklama yazılı; Tümü açmaz', async ({ page }) => {
  await bilgilereGec(page, sabitSutunluDosya());
  const sabit = anahtar(page, 'Şube');
  await expect(sabit).toHaveAttribute('aria-checked', 'false');
  await expect(sabit).toBeDisabled();
  await expect(sabit).toHaveAttribute('aria-describedby', 'sabit-2');
  await expect(page.locator('#sabit-2')).toHaveText('Herkeste aynı değer.');
  await expect(satir(page, 'Şube')).toContainText('Herkeste aynı değer.');
  await expect(satir(page, 'Yaş')).not.toContainText('Herkeste aynı değer var');
  await expect(page.getByTestId('tumu-durumu')).toHaveText('Açık: 1 / 1');
  await tumu(page).click();
  await tumu(page).click();
  await expect(sabit).toHaveAttribute('aria-checked', 'false');
  await expect(anahtar(page, 'Yaş')).toHaveAttribute('aria-checked', 'true');
});

test('boş sütun kilitli; tek dolu seçenek + boş hücreli sütun açılabilir', async ({ page }) => {
  await bilgilereGec(page, bosSutunluDosya());
  const bos = anahtar(page, 'Not');
  await expect(bos).toHaveAttribute('aria-checked', 'false');
  await expect(bos).toBeDisabled();
  await expect(satir(page, 'Not').getByTestId('sabit-aciklama')).toHaveText('Hiç değer yok; dengelemeye katılamaz.');
  const gonullu = anahtar(page, 'Gönüllü');
  await expect(gonullu).toHaveAttribute('aria-checked', 'false');
  await expect(gonullu).toBeEnabled();
  await gonullu.click();
  await expect(gonullu).toHaveAttribute('aria-checked', 'true');
  // Tek seçenekli sütun "çok seçenek" bilgisi almaz.
  await expect(satir(page, 'Gönüllü').getByTestId('cok-secenek-bilgisi')).toHaveCount(0);
  await expect(page.getByTestId('tumu-durumu')).toHaveText('Açık: 2 / 2');
});

// Görev 33: herkeste aynı sütunun satırında anahtar, sütun adıyla aynı satırda ve sağ uçta durur;
// altına düşmez. 900 px, Bilgiler listesinin iki sütuna geçtiği kırılma noktasıdır (`min-[900px]:`).
// Açıklama (proje sahibi kararı, seçenek 1): 899 ve 1280 px'te tek satır; 901 px'te en çok 2 satır
// (iki sütunlu listenin en dar satırında ad + açıklamaya ~201 px kalır; ad 79 + metin 132,5 px sığmaz).
const EN_COK_SATIR: Record<number, number> = { 899: 1, 901: 2, 1280: 1 };
for (const genislik of [899, 901, 1280]) {
  test(`herkeste aynı sütun: anahtar ad satırında, sağ uçta (${genislik} px)`, async ({ page }) => {
    await page.setViewportSize({ width: genislik, height: 900 });
    await bilgilereGec(page, sabitSutunluDosya());
    const sube = satir(page, 'Şube');
    await expect(sube.getByTestId('sabit-aciklama')).toBeVisible();
    // Üç kutu tek seferde ölçülür: ekran geçişi (kayma) sürerken ayrı ölçümler farklı karelere düşer.
    const { satirKutusu, adKutusu, anahtarKutusu } = await sube.evaluate((el) => {
      const kutu = (e: Element | null) => {
        if (!e) throw new Error('kutu ölçülemedi');
        const r = e.getBoundingClientRect();
        return { x: r.x, y: r.y, width: r.width, height: r.height };
      };
      return {
        satirKutusu: kutu(el),
        adKutusu: kutu(el.querySelector('.font-medium')),
        anahtarKutusu: kutu(el.querySelector('[role="switch"]')),
      };
    });
    // Aynı satır: anahtar adın altında başlamaz, adın üstünde de bitmez (dikeyde örtüşür).
    expect(anahtarKutusu.y).toBeLessThan(adKutusu.y + adKutusu.height);
    expect(anahtarKutusu.y + anahtarKutusu.height).toBeGreaterThan(adKutusu.y);
    // Sağ uç: anahtarın sağ kenarı satırın sağ kenarında.
    expect(Math.abs(anahtarKutusu.x + anahtarKutusu.width - (satirKutusu.x + satirKutusu.width))).toBeLessThanOrEqual(1);
    const { yukseklik, satirYuksekligi } = await sube.getByTestId('sabit-aciklama').evaluate((el) => ({
      yukseklik: el.getBoundingClientRect().height,
      satirYuksekligi: parseFloat(getComputedStyle(el).lineHeight),
    }));
    expect(satirYuksekligi).toBeGreaterThan(0);
    const enCok = EN_COK_SATIR[genislik]!;
    console.log(`${genislik} px: açıklama ${Math.round(yukseklik / satirYuksekligi)} satır (en çok ${enCok})`);
    expect(yukseklik).toBeLessThanOrEqual(satirYuksekligi * enCok + 1);
  });
}

// Görev 17: tek dolu değer + boş hücreli sütun herkeste aynı değildir (spec §7.1); satırın altında
// "herkeste aynı" uyarısı çıkmaz, anahtar açılabilir. Herkeste aynı sütunda uyarı sürer.
test('tek dolu değer + boş hücreli sütunda "herkeste aynı" uyarısı yok; anahtar açılabilir', async ({ page }) => {
  await bilgilereGec(page, bosSutunluDosya());
  const gonullu = satir(page, 'Gönüllü');
  await expect(gonullu).toBeVisible();
  await expect(gonullu.getByTestId('sutun-uyarisi')).toHaveCount(0);
  await expect(gonullu).not.toContainText('herkeste aynı');
  await expect(gonullu.getByTestId('sabit-aciklama')).toHaveCount(0);
  const a = anahtar(page, 'Gönüllü');
  await expect(a).toBeEnabled();
  await a.click();
  await expect(a).toHaveAttribute('aria-checked', 'true');
  await expect(gonullu.getByTestId('sutun-uyarisi')).toHaveCount(0);

  await bilgilereGec(page, sabitSutunluDosya());
  await expect(satir(page, 'Şube').getByTestId('sutun-uyarisi')).toContainText('herkeste aynı değer var');
});

// Görev 31a: tek değer + boş hücreli sütunun altında ileti (sütun adı ve değer dosyadan); iki değer +
// boşta ileti yok; boşsuz tek değerde Görev 17'nin "herkeste aynı" kilidi değişmez.
test('tek değer + boş hücreli sütunda ileti; iki değer + boşta yok; boşsuz tek değer kilitli', async ({ page }) => {
  await bilgilereGec(page, tekDegerBosDosyasi());
  const burs = satir(page, 'Burs');
  const ileti = burs.getByTestId('tek-deger-bos-iletisi');
  await expect(ileti).toHaveText(
    '“Burs” sütununda tek bir değer (“Evet”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar başka bir değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın.',
  );
  await expect(ileti).toBeVisible();
  await expect(burs).not.toContainText('herkeste aynı');
  // Satır açılınca da ileti kalır.
  await anahtar(page, 'Burs').click();
  await expect(anahtar(page, 'Burs')).toHaveAttribute('aria-checked', 'true');
  await expect(ileti).toHaveCount(1);

  await expect(satir(page, 'Kulüp')).toBeVisible();
  await expect(satir(page, 'Kulüp').getByTestId('tek-deger-bos-iletisi')).toHaveCount(0);
  await expect(page.getByTestId('tek-deger-bos-iletisi')).toHaveCount(1);

  const sube = anahtar(page, 'Şube');
  await expect(sube).toHaveAttribute('aria-checked', 'false');
  await expect(sube).toBeDisabled();
  await expect(satir(page, 'Şube').getByTestId('sabit-aciklama')).toHaveText('Herkeste aynı değer.');
  await expect(satir(page, 'Şube').getByTestId('sutun-uyarisi')).toContainText('herkeste aynı değer var');
  await expect(satir(page, 'Şube').getByTestId('tek-deger-bos-iletisi')).toHaveCount(0);
});

test('tarih ve 20\'den fazla seçenekli sütun: açılınca seçenek sayısı bilgisi görünür, kapatılınca kaybolur', async ({ page }) => {
  await bilgilereGec(page, testdata('eksik-veri.xlsx'));
  const tarih = satir(page, 'Kayıt tarihi');
  const bilgi = tarih.getByTestId('cok-secenek-bilgisi');
  await expect(anahtar(page, 'Kayıt tarihi')).toHaveAttribute('aria-checked', 'false');
  await expect(bilgi).toHaveCount(0);
  await anahtar(page, 'Kayıt tarihi').click();
  await expect(anahtar(page, 'Kayıt tarihi')).toHaveAttribute('aria-checked', 'true');
  await expect(tarih).toContainText('40 seçenek');
  await expect(bilgi).toHaveText(COK_SECENEK_BILGISI('Kayıt tarihi', 40));
  await expect(page.getByTestId('devam')).toBeEnabled();
  await anahtar(page, 'Kayıt tarihi').click();
  await expect(bilgi).toHaveCount(0);

  // Çok düzeyli uyarısı kapalıyken görünür; açıkken yerini bilgi satırı alır, yinelenmez.
  await page.goto('about:blank');
  await bilgilereGec(page, testdata('cok-duzeyli.xlsx'));
  const meslek = satir(page, 'Meslek');
  const uyari = '“Meslek” sütununda 40 farklı seçenek var.';
  await expect(meslek).toContainText(uyari);
  await expect(meslek.getByTestId('cok-secenek-bilgisi')).toHaveCount(0);
  await anahtar(page, 'Meslek').click();
  await expect(meslek.getByTestId('cok-secenek-bilgisi')).toHaveText(COK_SECENEK_BILGISI('Meslek', 40));
  await expect(meslek).not.toContainText(uyari);
  await anahtar(page, 'Meslek').click();
  await expect(meslek.getByTestId('cok-secenek-bilgisi')).toHaveCount(0);
  await expect(meslek).toContainText(uyari);
});

// Görev 24 (metin tablosu bölüm 4, 1. gözlem): kapalı ve kullanılamaz sütunda tür yazısı
// "kullanılamaz"; açılınca seçenek sayısı, kapatılınca yine "kullanılamaz".
test('kapalı ve kullanılamaz sütunda tür yazısı "kullanılamaz"', async ({ page }) => {
  await bilgilereGec(page, testdata('eksik-veri.xlsx'));
  const tarih = satir(page, 'Kayıt tarihi');
  await expect(anahtar(page, 'Kayıt tarihi')).toHaveAttribute('aria-checked', 'false');
  await expect(tarih).toContainText('kullanılamaz');
  await expect(tarih).not.toContainText('seçenek');
  await anahtar(page, 'Kayıt tarihi').click();
  await expect(tarih).toContainText('40 seçenek · türü değiştir');
  await expect(tarih).not.toContainText('kullanılamaz');
  await anahtar(page, 'Kayıt tarihi').click();
  await expect(tarih).toContainText('kullanılamaz');

  await page.goto('about:blank');
  await bilgilereGec(page, testdata('cok-duzeyli.xlsx'));
  await expect(anahtar(page, 'Meslek')).toHaveAttribute('aria-checked', 'false');
  await expect(satir(page, 'Meslek')).toContainText('kullanılamaz');

  // Boş (kilitli) sütun da kapalı ve kullanılamaz; kapalı ama kullanılabilir sütun türünü gösterir.
  await page.goto('about:blank');
  await bilgilereGec(page, bosSutunluDosya());
  await expect(satir(page, 'Not')).toContainText('kullanılamaz');
  await expect(anahtar(page, 'Gönüllü')).toHaveAttribute('aria-checked', 'false');
  await expect(satir(page, 'Gönüllü')).toContainText('1 seçenek · türü değiştir');
});

// Görev 24c: "türü değiştir" yalnızca türü "kullanılamaz" olan satırlarda gizlenir.
test('"türü değiştir" türü "kullanılamaz" olan satırda yok', async ({ page }) => {
  await bilgilereGec(page, testdata('eksik-veri.xlsx'));
  const tarih = satir(page, 'Kayıt tarihi');
  await expect(anahtar(page, 'Kayıt tarihi')).toHaveAttribute('aria-checked', 'false');
  await expect(tarih).toContainText('kullanılamaz');
  await expect(tarih.getByRole('button', { name: 'türü değiştir: Kayıt tarihi' })).toHaveCount(0);
  await expect(tarih).not.toContainText('türü değiştir');
  // Açılınca tür seçenek olur; bağlantı görünür, kapatılınca yine gizlenir.
  await anahtar(page, 'Kayıt tarihi').click();
  await expect(tarih.getByRole('button', { name: 'türü değiştir: Kayıt tarihi' })).toBeVisible();
  await anahtar(page, 'Kayıt tarihi').click();
  await expect(tarih.getByRole('button', { name: 'türü değiştir: Kayıt tarihi' })).toHaveCount(0);

  // Boş (kilitli) sütun: kapalı ve kullanılamaz.
  await page.goto('about:blank');
  await bilgilereGec(page, bosSutunluDosya());
  await expect(satir(page, 'Not')).toContainText('kullanılamaz');
  await expect(satir(page, 'Not').getByRole('button', { name: 'türü değiştir: Not' })).toHaveCount(0);
});

test('"türü değiştir" kapalı ama kullanılabilir satırda kalır; tür APA gösterimini belirler', async ({ page }) => {
  await bilgilereGec(page, testdata('eksik-veri.xlsx'));
  const gelir = satir(page, 'Gelir');
  await anahtar(page, 'Gelir').click();
  await expect(anahtar(page, 'Gelir')).toHaveAttribute('aria-checked', 'false');
  await expect(gelir).toContainText('Sayı · türü değiştir');
  await gelir.getByRole('button', { name: 'türü değiştir: Gelir' }).click();
  await expect(gelir).toContainText('seçenek · türü değiştir');
  await expect(gelir).not.toContainText('kullanılamaz');

  await page.goto('about:blank');
  await bilgilereGec(page, bosSutunluDosya());
  await expect(anahtar(page, 'Gönüllü')).toHaveAttribute('aria-checked', 'false');
  await expect(satir(page, 'Gönüllü').getByRole('button', { name: 'türü değiştir: Gönüllü' })).toBeVisible();
});

// v0.4.0 B1: ızgaranın aynı satırındaki kartlar satır yüksekliğine uzar; alt çizgiler aynı hizada.
test('aynı satırdaki kartların alt çizgileri aynı hizada; 900 px altında tek sütun', async ({ page }) => {
  await bilgilereGec(page, testdata('el-denetimi.xlsx'));
  const satirlar = () =>
    page.getByTestId('bilgi-satiri').evaluateAll((kartlar) => {
      const sira = new Map<number, { baslik: string; alt: number }[]>();
      for (const k of kartlar) {
        const r = k.getBoundingClientRect();
        const ust = Math.round(r.top);
        sira.set(ust, [...(sira.get(ust) ?? []), { baslik: (k as HTMLElement).dataset.baslik!, alt: r.bottom }]);
      }
      return [...sira.values()];
    });
  const ikili = [['Yaş', 'Burs'], ['Puan', 'Dönem'], ['Meslek']];
  const tekli = [['Yaş'], ['Burs'], ['Puan'], ['Dönem'], ['Meslek']];
  for (const [genislik, beklenen] of [[899, tekli], [901, ikili], [1280, ikili]] as const) {
    await page.setViewportSize({ width: genislik, height: 900 });
    const olculen = await satirlar();
    expect(olculen.map((s) => s.map((k) => k.baslik)), `${genislik} px`).toEqual(beklenen);
    for (const s of olculen) for (const k of s) expect(k.alt, `${genislik} px ${k.baslik}`).toBeCloseTo(s[0]!.alt, 1);
  }
});

// v0.4.0 B1: kartların uzaması klavye sırasını değiştirmez.
test('bilgi listesinde klavye sırası üç genişlikte aynı', async ({ page }, info) => {
  await bilgilereGec(page, testdata('el-denetimi.xlsx'));
  // macOS WebKit'te Tab yalnız metin alanlarında gezer.
  const tus = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  const beklenen = [
    'Yaş:button', 'Yaş:switch',
    'Burs:button', 'Burs:checkbox', 'Burs:switch',
    'Puan:button', 'Puan:checkbox', 'Puan:switch',
    'Meslek:switch',
    'devam değil', // Geri
  ];
  for (const genislik of [899, 901, 1280]) {
    await page.setViewportSize({ width: genislik, height: 900 });
    await tumu(page).focus();
    const sira: string[] = [];
    for (let i = 0; i < beklenen.length; i++) {
      await page.keyboard.press(tus);
      sira.push(
        await page.evaluate(() => {
          const e = document.activeElement as HTMLInputElement;
          const kart = e.closest<HTMLElement>('[data-testid="bilgi-satiri"]');
          if (!kart) return e.dataset.testid === 'devam' ? 'devam' : 'devam değil';
          return `${kart.dataset.baslik}:${e.getAttribute('role') ?? (e.type === 'checkbox' ? 'checkbox' : 'button')}`;
        }),
      );
    }
    expect(sira, `${genislik} px`).toEqual(beklenen);
    await page.keyboard.press(tus);
    await expect(page.getByTestId('devam')).toBeFocused();
  }
});

// v0.4.0 B2(a) (proje sahibinin kararları 2 ve 3, 26 Aralık): "türü değiştir" ile 20'den fazla
// seçenekli olan sütunda Meslek'teki gibi: açıkken açık hâlin bilgisi, kapalıyken kapalı hâlin
// uyarısı; sütunun durumu değişince ileti de değişir, aynı uyarı iki kez görünmez.
test('sayı sütunu seçeneğe çevrilip 20\'den fazla seçenekli olunca açıkken bilgi, kapalıyken uyarı çıkar', async ({ page }) => {
  await bilgilereGec(page, testdata('el-denetimi.xlsx'));
  const yas = satir(page, 'Yaş');
  const uyari = yas.getByTestId('sutun-uyarisi');
  const bilgi = yas.getByTestId('cok-secenek-bilgisi');
  await expect(yas).toContainText('Sayı');
  await expect(uyari).toHaveCount(0);
  await expect(bilgi).toHaveCount(0);
  await yas.getByRole('button', { name: 'türü değiştir: Yaş' }).click();
  await expect(yas).toContainText('34 seçenek');
  await expect(bilgi).toHaveText(COK_SECENEK_BILGISI('Yaş', 34));
  await expect(uyari).toHaveCount(0);
  // Kapalı: kapalı hâlin uyarısı, bir kez.
  await anahtar(page, 'Yaş').click();
  await expect(uyari).toHaveText(tr.uyari.cokDuzeyli('Yaş', 34));
  await expect(bilgi).toHaveCount(0);
  // Yeniden açık: bilgi döner.
  await anahtar(page, 'Yaş').click();
  await expect(bilgi).toHaveText(COK_SECENEK_BILGISI('Yaş', 34));
  await expect(uyari).toHaveCount(0);
  await yas.getByRole('button', { name: 'türü değiştir: Yaş' }).click();
  await expect(yas).toContainText('Sayı');
  await expect(uyari).toHaveCount(0);
  await expect(bilgi).toHaveCount(0);
});

test('kapalı sayı sütununda ondalık sorusu cevaplanabilir; Devam etkin kalır', async ({ page }) => {
  await bilgilereGec(page, belirsizDosya());
  const devam = page.getByTestId('devam');
  await anahtar(page, 'Puan').click();
  await anahtar(page, 'Maaş').click();
  await expect(anahtar(page, 'Maaş')).toHaveAttribute('aria-checked', 'false');
  await expect(devam).toBeEnabled();
  // Belirsizlik: aynı soru kapalı sütunda da; cevap Devam'ı etkilemez.
  const soru = satir(page, 'Maaş').getByTestId('ayirici-sorusu');
  await expect(soru).toContainText('Maaş sütununda 12.500 yazıyor. Bu 12 bin 500 mü, yoksa 12,5 mi?');
  const ondalik = soru.getByRole('button', { name: '12,5' });
  await ondalik.click();
  await expect(ondalik).toHaveAttribute('aria-pressed', 'true');
  await expect(devam).toBeEnabled();
  // Çelişki: uyarı (hata değil) ve ayırıcı seçimi.
  const celiski = satir(page, 'Puan').getByTestId('kapali-celiski');
  await expect(celiski.locator('p')).toHaveText(
    '“Puan” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor. Bu bilgi dengelenmiyor; APA tablosunda yer alması için ondalık ayırıcıyı seçin. Seçime uymayan sayılar boş sayılır.',
  );
  await expect(celiski).toHaveClass(/bg-warning-bg/);
  const virgul = celiski.getByRole('button', { name: 'Virgül' });
  await expect(virgul).toHaveAttribute('aria-pressed', 'false');
  await virgul.click();
  await expect(virgul).toHaveAttribute('aria-pressed', 'true');
  await expect(celiski.getByRole('button', { name: 'Nokta' })).toHaveAttribute('aria-pressed', 'false');
  await expect(devam).toBeEnabled();
  await devam.click();
  await expect(page).toHaveURL(/#adim-3$/);
});

// Görev 18 (spec §13): kimlik benzeri sütun kapalı başlar; kapalı satırda "APA tablosunda göster"
// kutusu ve neden satırı; kutu açılınca neden satırı kalkar; açık satırda kutu yok; axe geçer.
/** Ekran geçişleri bitince (yarı saydam metin ihlal sayılmasın) axe ihlalleri. */
async function axeIhlalleri(page: Page) {
  await page.evaluate(() => Promise.all(document.getAnimations().map((a) => a.finished)));
  return (await new AxeBuilder({ page }).analyze()).violations;
}

test('15 kişilik listede ad soyad, e-posta ve "+90" telefonu kimlik benzeri: kapalı, kutu kapalı, neden satırı var', async ({ page }) => {
  await bilgilereGec(page, kimlikBenzeriSecenekDosyasi(15));
  const kutu = (baslik: string) => satir(page, baslik).getByRole('checkbox', { name: 'APA tablosunda göster' });
  for (const b of ['Ad soyad', 'E-posta', 'Telefon']) {
    await expect(anahtar(page, b)).toHaveAttribute('aria-checked', 'false');
    await expect(kutu(b)).not.toBeChecked();
    await expect(satir(page, b).getByTestId('apa-nedeni')).toHaveText(KIMLIK_BENZERI_NEDENI);
  }
  // 3 seçenekli cinsiyet ve 0–8 ön test etkilenmez: açık, kutu ve neden yok.
  for (const b of ['Cinsiyet', 'Ön test']) {
    await expect(anahtar(page, b)).toHaveAttribute('aria-checked', 'true');
    await expect(kutu(b)).toHaveCount(0);
    await expect(satir(page, b).getByTestId('apa-nedeni')).toHaveCount(0);
  }
  // Kullanıcı iki yönde geçersiz kılabilir.
  await kutu('Ad soyad').check();
  await expect(satir(page, 'Ad soyad').getByTestId('apa-nedeni')).toHaveCount(0);
  await anahtar(page, 'E-posta').click();
  await expect(anahtar(page, 'E-posta')).toHaveAttribute('aria-checked', 'true');
  await expect(kutu('E-posta')).toHaveCount(0);
  expect(await axeIhlalleri(page)).toEqual([]);
});

test('20\'den fazla satırda aynı sütunlar kullanılamaz: kapalı, kutu yok', async ({ page }) => {
  await bilgilereGec(page, kimlikBenzeriSecenekDosyasi(25));
  for (const b of ['Ad soyad', 'E-posta', 'Telefon']) {
    await expect(anahtar(page, b)).toHaveAttribute('aria-checked', 'false');
    await expect(satir(page, b).getByRole('checkbox', { name: 'APA tablosunda göster' })).toHaveCount(0);
  }
});

test('kimlik benzeri sütun kapalı başlar; "APA tablosunda göster" kutusu ve neden satırı', async ({ page }) => {
  await bilgilereGec(page, kimlikBenzeriDosyasi());
  const tc = satir(page, 'TC');
  const kutu = (baslik: string) => satir(page, baslik).getByRole('checkbox', { name: 'APA tablosunda göster' });
  await expect(anahtar(page, 'TC')).toHaveAttribute('aria-checked', 'false');
  await expect(anahtar(page, 'Telefon')).toHaveAttribute('aria-checked', 'false');
  await expect(kutu('TC')).not.toBeChecked();
  await expect(tc.getByTestId('apa-nedeni')).toHaveText(KIMLIK_BENZERI_NEDENI);
  // Metin tablosu 10.
  expect(KIMLIK_BENZERI_NEDENI).toBe(
    'Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı.',
  );
  // Açık satırda kutu yok.
  await expect(anahtar(page, 'Gelir')).toHaveAttribute('aria-checked', 'true');
  await expect(kutu('Gelir')).toHaveCount(0);
  await expect(kutu('Yaş')).toHaveCount(0);

  expect(await axeIhlalleri(page)).toEqual([]);

  // Kutu açılınca neden satırı kalkar.
  await kutu('TC').check();
  await expect(kutu('TC')).toBeChecked();
  await expect(tc.getByTestId('apa-nedeni')).toHaveCount(0);
  await kutu('TC').uncheck();
  await expect(tc.getByTestId('apa-nedeni')).toHaveText(KIMLIK_BENZERI_NEDENI);

  // Açılan kimlik benzeri sütun dengelenir; kutu ve neden kalkar. Kapatınca kutu kapalı döner.
  await anahtar(page, 'Telefon').click();
  await expect(anahtar(page, 'Telefon')).toHaveAttribute('aria-checked', 'true');
  await expect(kutu('Telefon')).toHaveCount(0);
  await expect(satir(page, 'Telefon').getByTestId('apa-nedeni')).toHaveCount(0);
  await anahtar(page, 'Telefon').click();
  await expect(kutu('Telefon')).not.toBeChecked();
  await expect(satir(page, 'Telefon').getByTestId('apa-nedeni')).toHaveText(KIMLIK_BENZERI_NEDENI);

  // Sıradan sütun kapatılınca kutu açık gelir, neden satırı yok.
  await anahtar(page, 'Gelir').click();
  await expect(kutu('Gelir')).toBeChecked();
  await expect(satir(page, 'Gelir').getByTestId('apa-nedeni')).toHaveCount(0);

  expect(await axeIhlalleri(page)).toEqual([]);
});
