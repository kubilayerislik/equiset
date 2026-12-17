// Kılavuz görsellerinin ve metinler.json'un üreticisi (tasarım §7.2, §7.4, §10). Yayımlanan v0.3.0
// dosyasıyla, örnek dosya ve ondan bellekte türetilen beş varyantla akışı yürütür; ilgili bölgelerin
// görüntüsünü numaralı işaretlerle alır, ziyaret edilen her ekran durumunun görünür metnini yazar.
// Çalıştırma: `pnpm kilavuz:gorseller` (yalnız Chromium; bkz. playwright.kilavuz.config.ts).
import { mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import type { BrowserContext, Locator, Page } from '@playwright/test';
import { test, expect } from '../e2e/yardimci.ts';
import type { Metinler } from './denetim.ts';
import { DEPO_KOKU, KILAVUZ_SURUMU, kilavuzHtml } from './html.ts';
import {
  caplariDenetle,
  daireCapi,
  isaretKoy,
  isaretOlculeri,
  isaretleriKaldir,
  metinKutulari,
  ortulenMetinler,
  type Isaret,
} from './isaret.ts';
import { kenarDenetle, pngCoz, renkOku } from './kenar.ts';
import { sekilBaskiGenisligi } from './typst-derle.ts';
import { sekilGenisi } from './typst.ts';
import {
  ORNEK_YOLU,
  digerVaryanti,
  kimlikVaryanti,
  ondalikVaryanti,
  sabitVaryanti,
  turVaryanti,
  type VaryantDosyasi,
} from './varyantlar.ts';
import { duraganOlc, kullanilmayanIzinler, pencereDenetle, yerlesimKarsilastir, type Olcum } from './yerlesim.ts';

const CIKTI = path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu', 'gorseller');
const SAAT = new Date(2026, 11, 16, 12, 0, 0);
const TOHUM = '20261216';
const GORSEL_SINIRI = 300 * 1024;
const TOPLAM_SINIR = 5 * 1024 * 1024;
/** Akışın yürüdüğü ve yerleşimin karşılaştırıldığı pencere (playwright.kilavuz.config.ts). */
const TAM_PENCERE = 1280;
const PENCERE_YUKSEKLIGI = 800;
/**
 * Her görselin alındığı pencere genişliği (CSS px). Dar pencerede yazı baskıda büyür; yerleşim 1280 px ile
 * aynı kalmalıdır (yerlesim.ts denetler, farklıysa üretici durur). 1280'de kalanlar: yazısı zaten yeterince
 * büyük olan ya da daha dar pencerede satırı kırılan görseller ve sağ boşluğu kırpılan gruplar-gelismis.
 */
const PENCERELER: Record<string, number> = {
  'dosya-ekrani': 900,
  'dosya-ornek-karti': 900,
  'dosya-yuklendi': 900,
  'bilgiler-liste': 900,
  'bilgiler-esit-dagit': TAM_PENCERE,
  'gruplar-ekrani': 900,
  'gruplar-gelismis': TAM_PENCERE,
  'sonuc-karti': 900,
  // 900'de iki yön yazısı yeniden kırılır.
  'sonuc-grafik': 940,
  'sonuc-apa': TAM_PENCERE,
  'sonuc-teknik-ozet': 900,
  // Daha darında Onayla alt satıra iner.
  'sablon-bandi': 1020,
  'varyant-kimlik': 900,
  'varyant-tur-once': TAM_PENCERE,
  'varyant-tur-sonra': TAM_PENCERE,
  'varyant-ondalik': TAM_PENCERE,
  'varyant-diger': TAM_PENCERE,
  'varyant-sabit': TAM_PENCERE,
};
/** Proje sahibinin onayladığı izin: "paragraf içi satır kırılması serbest" (öğeler, sıra, satır ve sütunlar yine aynı). */
const KIRILMA_IZINLERI = ['sonuc-karti'];
const GORSEL_SAYISI = Object.keys(PENCERELER).length;
/** playwright.kilavuz.config.ts'teki aygıt ölçeği (deviceScaleFactor). */
const OLCEK = 2;
/** turVaryanti()'nin eklediği sütun (varyantlar.ts). */
const TUR_BASLIGI = 'Ön test';
const TUR_SECENEK = '9 seçenek';
const HUKUMLER = /^(● Gruplar dengeli|▲ Bir bilgide küçük fark var|▲ \d+ bilgide küçük fark var|● Gruplar oluşturuldu)$/;
/** Ekran ve kart görüntülerinde kenar payı (CSS px): soldaki işaretler bu payın içine düşer. */
const PAY = 36;
/**
 * Bilgi satırı görüntülerinde: yatayda işaret yeri; sağ sütundaki satırda sol sütun (32 px aralık)
 * görüntüye girmesin diye 31; dikeyde satırın kendisi.
 */
const SATIR_PAYI = { x: 31, y: 0 };
/** Komşu metne yakın bölgelerde: yatayda işaret yeri, dikeyde komşunun yarım kalmaması için az. */
const DAR_PAY = { x: 36, y: 10 };

type Dosya = string | VaryantDosyasi;
type Pay = number | { x: number; y: number };
/**
 * Kırpma: `ogeler`in birleşik kutusu, `pay` kadar genişletilmiş. `yatay` öğeleri yalnız genişliğe
 * katılır (ör. tablonun çerçevesi, alttaki dipnot alınmadan).
 */
type Kirp = {
  ogeler: Locator[];
  yatay?: Locator[];
  pay: Pay;
  /**
   * Kart görüntüsünde sağdaki boş alan alınmaz: kırpımın sağ kenarı, içeriğin (metin satırları, düğmeler,
   * alanlar) en sağ noktası + kartın kendi iç dolgusu olur; kenar yine kart yüzeyidir.
   */
  sagBosluguKirp?: boolean;
  /** Öğe sayfa zemini üzerinde (kart içinde değil) duran bir bileşimse: kart sınırına kıstırma ve kenar denetimi yok. */
  sayfa?: boolean;
};
/** Öğe görüntüsü (nesne payı, sayfa bileşimi değil): kart sınırına kıstırılır, kenarı denetlenir. */
const kartaKirpilirMi = (kirp: Kirp): boolean => typeof kirp.pay !== 'number' && !kirp.sayfa;

const ekranlar: Metinler['ekranlar'] = [];
const boyutlar: { ad: string; bayt: number }[] = [];
/** 1280 px ile karşılaştırılan (dar pencerede alınan) görseller. */
const karsilastirilan: string[] = [];

const tid = (ad: string) => `[data-testid="${ad}"]`;
const satirSecici = (baslik: string) => `[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`;
const satir = (page: Page, baslik: string) => page.locator(satirSecici(baslik));

/**
 * Ekranın görünür metni: `document.body.innerText`, kapalı `<details>` geçici olarak açılarak.
 * Açılanlar hemen eski hâline döner. İşaretler bu sırada sayfada olmaz.
 */
async function metinKaydet(page: Page, ad: string) {
  if (ekranlar.some((e) => e.ad === ad)) throw new Error(`metinler.json: yinelenen ad ${ad}`);
  const metin = await page.evaluate(() => {
    const kapali = [...document.querySelectorAll('details')].filter((d) => !d.open);
    for (const d of kapali) d.open = true;
    const m = document.body.innerText;
    for (const d of kapali) d.open = false;
    return m;
  });
  ekranlar.push({ ad, metin });
}

/** Görüntü öncesi sayfayı durağan kılar: odak, imleç, seçim ve fare üzerinde durma etkisi kalmaz. */
async function duraganYap(page: Page) {
  await page.mouse.move(0, 0);
  await page.evaluate(() => {
    const a = document.activeElement;
    if (a instanceof HTMLElement && a !== document.body) a.blur();
    window.getSelection()?.removeAllRanges();
  });
}

/** Belgedeki (kaydırmadan bağımsız) kutu. */
async function belgeKutusu(page: Page, o: Locator) {
  const k = await o.boundingBox();
  if (!k) throw new Error(`kırpılacak öğe görünür değil: ${o}`);
  const s = await page.evaluate(() => ({ x: window.scrollX, y: window.scrollY }));
  return { x1: k.x + s.x, y1: k.y + s.y, x2: k.x + k.width + s.x, y2: k.y + k.height + s.y };
}

/**
 * Pencereyi görselin genişliğine (PENCERELER) getirir. 1280'den darsa kırpılan bölgenin yerleşimi iki
 * genişlikte ölçülür ve karşılaştırılır; izinsiz fark üreticiyi durdurur.
 */
async function pencereyiDaralt(page: Page, ad: string, kirp: Kirp) {
  const pencere = PENCERELER[ad];
  if (pencere === undefined) throw new Error(`${ad}: pencere genişliği tanımlı değil (PENCERELER)`);
  if (pencere === TAM_PENCERE) return;
  const olc = async (beklenen: number): Promise<Olcum> => {
    pencereDenetle(ad, await page.evaluate(() => window.innerWidth), beklenen);
    return duraganOlc(ad, () => yerlesimOlc(page, kirp, ad), () => page.waitForTimeout(100));
  };
  const genis = await olc(TAM_PENCERE);
  await page.setViewportSize({ width: pencere, height: PENCERE_YUKSEKLIGI });
  const dar = await olc(pencere);
  const izin = KIRILMA_IZINLERI.includes(ad);
  const { paragrafFarki } = yerlesimKarsilastir(ad, genis, dar, izin);
  karsilastirilan.push(ad);
  const not = izin ? ` (izinli: paragraf içi satır kırılması, ${paragrafFarki} paragraf)` : '';
  console.log(`${ad}: ${pencere} px, yerleşim aynı${not}; ${genis.ogeler.length} öğe`);
}

/** Kırpılan bölge ve içindeki görünür öğeler, belge sırasıyla (yerlesim.ts). */
async function yerlesimOlc(page: Page, kirp: Kirp, ad: string): Promise<Olcum> {
  const { kutu } = await kirpKutusu(page, kirp, ad);
  const ogeler = await page.evaluate((k) => {
    const DENETIM = 'button, input, select, textarea, a, [role="switch"]';
    type Satir = { metin: string; x1: number; y1: number; x2: number; y2: number };
    // Metin düğümlerinin ekrandaki satırları: harf harf ölçülür, dikeyde yarıdan çok kayan harf yeni satırdır.
    const satirlar = (dugumler: Node[]): Satir[] => {
      const s: Satir[] = [];
      const r = document.createRange();
      for (const d of dugumler) {
        const t = d.textContent ?? '';
        for (let i = 0; i < t.length; i++) {
          r.setStart(d, i);
          r.setEnd(d, i + 1);
          const b = r.getBoundingClientRect();
          const son = s.at(-1);
          if (b.width === 0 || b.height === 0 || /\s/.test(t[i] as string)) {
            if (son) son.metin += ' ';
          } else if (son && Math.abs(b.top + b.bottom - son.y1 - son.y2) < b.height) {
            son.metin += t[i];
            son.x2 = Math.max(son.x2, b.right);
          } else {
            s.push({ metin: t[i] as string, x1: b.left, y1: b.top, x2: b.right, y2: b.bottom });
          }
        }
      }
      return s.map((x) => ({ ...x, metin: x.metin.replace(/\s+/g, ' ').trim() }));
    };
    type Sinir = { x1: number; y1: number; x2: number; y2: number };
    const sonuc: (Sinir & { tur: string; satirlar: string[]; paragraf: boolean; tam: Sinir })[] = [];
    const belgede = (b: Sinir): Sinir => ({
      x1: b.x1 + window.scrollX, y1: b.y1 + window.scrollY, x2: b.x2 + window.scrollX, y2: b.y2 + window.scrollY,
    });
    // `b`: ilk satırın (denetim ve resimde öğenin) kutusu; `tam`: metnin bütün satırlarının kutusu.
    const ekle = (tur: string, metinler: string[], paragraf: boolean, b: Sinir, tam = b) => {
      const o = { tur, satirlar: metinler, paragraf, ...belgede(b), tam: belgede(tam) };
      const [mx, my] = [(o.x1 + o.x2) / 2, (o.y1 + o.y2) / 2];
      if (mx >= k.x && mx <= k.x + k.width && my >= k.y && my <= k.y + k.height) sonuc.push(o);
    };
    const metinEkle = (dugumler: Node[], paragraf: boolean) => {
      const s = satirlar(dugumler);
      if (!s[0]) return;
      const tam = {
        x1: Math.min(...s.map((x) => x.x1)), y1: Math.min(...s.map((x) => x.y1)),
        x2: Math.max(...s.map((x) => x.x2)), y2: Math.max(...s.map((x) => x.y2)),
      };
      ekle('metin', s.map((x) => x.metin), paragraf, s[0], tam);
    };
    const gez = (el: Element) => {
      if (!el.checkVisibility()) return;
      const svgResmi = el.tagName.toLowerCase() === 'svg' && !el.querySelector('text');
      if (el.matches(DENETIM) || el.tagName === 'IMG' || svgResmi) {
        const b = el.getBoundingClientRect();
        const deger = el instanceof HTMLInputElement ? (el.type === 'checkbox' ? String(el.checked) : el.value) : '';
        const tur = el.getAttribute('role') ?? el.tagName.toLowerCase();
        if (b.width > 0 && b.height > 0) ekle(tur, [deger], false, { x1: b.left, y1: b.top, x2: b.right, y2: b.bottom });
        if (svgResmi) return;
      }
      if (el.tagName === 'P' && !el.querySelector(DENETIM)) {
        const dugumler: Node[] = [];
        const g = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
        while (g.nextNode()) dugumler.push(g.currentNode);
        metinEkle(dugumler, true);
        return;
      }
      // Art arda gelen metin düğümleri (React'in böldüğü tek metin) tek öğedir.
      let biriken: Node[] = [];
      for (const c of [...el.childNodes, null]) {
        if (c?.nodeType === Node.TEXT_NODE) {
          biriken.push(c);
          continue;
        }
        if (biriken.length > 0) metinEkle(biriken, false);
        biriken = [];
        if (c instanceof Element) gez(c);
      }
    };
    gez(document.body);
    return sonuc;
  }, kutu);
  return { bolge: { x1: kutu.x, x2: kutu.x + kutu.width }, ogeler };
}

/**
 * Bölge görüntüsü: `kirp`teki öğelerin birleşik kutusu paylı kırpılır. İşaretler yalnız bu sırada
 * sayfadadır; baskıdaki çapları bütün görsellerde ISARET_CAPI'dir ve hiçbiri metnin üzerine gelmez.
 * Pencere görsele göre daraltılır ve görüntüden sonra 1280'e döner.
 * `yedekOlcek`: görüntü tam ölçekte (2) bütçeyi aşarsa yalnız o görüntü bu ölçekle yeniden alınır
 * (tasarım §10.3: önce bölge daraltılır, yetmezse ölçek 1,5).
 */
async function goruntu(
  page: Page,
  ad: string,
  bolge: Locator,
  isaretler: Isaret[],
  kirp: Kirp,
  yedekOlcek?: number,
) {
  await expect(bolge).toBeVisible();
  await duraganYap(page);
  await pencereyiDaralt(page, ad, kirp);
  await bolge.scrollIntoViewIfNeeded();
  // Kırpım işaretlerden bağımsızdır: önce ölçülür, işaretlerin CSS boyu baskı ölçeğinden hesaplanır,
  // işaretler konduktan sonra kırpımın değişmediği denetlenir.
  const { kutu: clip, kose } = await kirpKutusu(page, kirp, ad);
  const baskiGenisligi = (png: number) => sekilBaskiGenisligi(sekilGenisi(`${ad}.png`, png));
  const olcu = isaretOlculeri(baskiGenisligi(clip.width * OLCEK), clip.width);
  // Kart sınırına kıstırılan görüntülerde soldaki işaretler kartın sol kenarının içinde kalır.
  const kartaKirpilir = kartaKirpilirMi(kirp);
  const kartSoli = kartaKirpilir ? (await kartKutusu(kirp.ogeler[0], ad)).x1 : undefined;
  const yerler = await isaretKoy(page, isaretler, olcu, kartSoli);
  expect((await kirpKutusu(page, kirp, ad)).kutu, `${ad}: kırpım işaretlerle değişti`).toEqual(clip);
  const metinler = await metinKutulari(page);
  for (const i of yerler) {
    const ortulen = ortulenMetinler({ x: i.x, y: i.y, r: olcu.cap / 2 + olcu.hale }, metinler);
    if (ortulen.length > 0) throw new Error(`${ad}: işaret ${i.numara} metnin üzerine geliyor: ${ortulen.join(' | ')}`);
  }
  const yol = path.join(CIKTI, `${ad}.png`);
  const enKucuk = await enKucukYazi(page, clip);
  // Ekran görüntülerinde (sayısal pay) kenardaki gri, uygulamanın gerçek sayfa zeminidir; kart
  // sınırına kıstırılan öğe görüntülerinde (nesne payı) kenarda sayfa zemini kalmamalı.
  await page.screenshot({ path: yol, clip, fullPage: true, animations: 'disabled', caret: 'hide' });
  olcekDenetle(yol, ad, clip.width, OLCEK);
  if (yedekOlcek !== undefined && statSync(yol).size > GORSEL_SINIRI) {
    const tam = (statSync(yol).size / 1024).toFixed(1);
    await olcekliCek(page, yol, clip, yedekOlcek);
    olcekDenetle(yol, ad, clip.width, yedekOlcek);
    console.log(`${ad}.png: ölçek ${OLCEK} ile ${tam} KB > 300 KB; ölçek ${yedekOlcek} ile yeniden alındı`);
  }
  const tema = (ad: string) =>
    page.evaluate((a) => getComputedStyle(document.documentElement).getPropertyValue(a), ad).then(renkOku);
  const png = pngCoz(readFileSync(yol));
  const olcek = png.genislik / clip.width;
  if (kartaKirpilir) {
    // Yuvarlak kart köşelerinde zemin görünür: köşe payı = kart yarıçapı (css px) x ölçek.
    const sayilar = kenarDenetle(ad, png, await tema('--bg'), Math.ceil(kose * olcek));
    console.log(`${ad}: kenar zemin pikseli ${JSON.stringify(sayilar)}`);
  }
  // Dairelerin gerçek çapı alınan PNG'de ölçülür ve baskı ölçüsüne çevrilir.
  const vurgu = await tema('--accent');
  const baski = baskiGenisligi(png.genislik);
  const caplar = yerler.map((i) => {
    const merkez = { x: (i.x - clip.x) * olcek, y: (i.y - clip.y) * olcek };
    const basilan = (daireCapi(png, merkez, (olcu.cap / 2 + olcu.hale * 0.75) * olcek, vurgu) * baski) / png.genislik;
    return { numara: i.numara, basilan };
  });
  caplariDenetle(ad, caplar);
  console.log(
    `${ad}: işaret ${olcu.cap.toFixed(2)} css px, ölçek ${(baski / clip.width).toFixed(4)} pt/px, baskıda ${caplar.map((c) => c.basilan.toFixed(2)).join(', ')} pt`,
  );
  await isaretleriKaldir(page);
  if (PENCERELER[ad] !== TAM_PENCERE) await page.setViewportSize({ width: TAM_PENCERE, height: PENCERE_YUKSEKLIGI });
  console.log(
    `${ad}: kırpım ${clip.width} x ${clip.height} css px, pencere ${PENCERELER[ad]}, en küçük yazı ${enKucuk}`,
  );
  boyutlar.push({ ad, bayt: statSync(yol).size });
}

type Kutu = { x: number; y: number; width: number; height: number };

/**
 * Bölgedeki en küçük yazı boyu (CSS px) ve metni; baskıdaki punto bundan hesaplanır. İşaretler ve üst/alt
 * simgeler (`<sup>`, `<sub>`) sayılmaz.
 */
async function enKucukYazi(page: Page, kutu: Kutu): Promise<string> {
  return page.evaluate((k) => {
    let boy = Infinity;
    let metin = '';
    const r = document.createRange();
    const g = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (g.nextNode()) {
      const p = g.currentNode.parentElement;
      const t = g.currentNode.textContent?.trim();
      if (!p || !t || !p.checkVisibility() || p.closest('sup, sub, [data-kilavuz-isaret]')) continue;
      r.selectNodeContents(g.currentNode);
      const b = r.getBoundingClientRect();
      const [x, y] = [(b.left + b.right) / 2 + window.scrollX, (b.top + b.bottom) / 2 + window.scrollY];
      if (b.width < 2 || x < k.x || x > k.x + k.width || y < k.y || y > k.y + k.height) continue;
      const px = parseFloat(getComputedStyle(p).fontSize);
      if (px < boy) [boy, metin] = [px, t.slice(0, 30)];
    }
    return `${boy} px ("${metin}")`;
  }, kutu);
}

/**
 * Bölgeyi `olcek` piksel yoğunluğunda yazar (yalnız Chromium; CDP `Page.captureScreenshot`).
 * Sayfanın düzeni ve aygıt ölçeği (2) değişmez; CDP'de `clip.scale` CSS pikseli başına çıktı
 * pikselidir (bu Chromium'da aygıt ölçeğiyle çarpılmadığı ölçülerek denetlenir: `olcekDenetle`).
 * (Aygıt ölçeğini CDP ile değiştirmek işe yaramaz: Playwright'ın tam sayfa görüntüsü kendi
 * ölçeğini yeniden uygular.)
 */
async function olcekliCek(page: Page, yol: string, clip: Kutu, olcek: number) {
  const cdp = await page.context().newCDPSession(page);
  try {
    const { data } = await cdp.send('Page.captureScreenshot', {
      format: 'png',
      clip: { ...clip, scale: olcek },
      captureBeyondViewport: true,
      fromSurface: true,
    });
    writeFileSync(yol, Buffer.from(data, 'base64'));
  } finally {
    await cdp.detach();
  }
}

/** PNG'nin piksel genişliği (IHDR), beklenen ölçekle (yuvarlama payı 2 piksel) uyuşmalı. */
function olcekDenetle(yol: string, ad: string, cssGenislik: number, olcek: number) {
  const piksel = readFileSync(yol).readUInt32BE(16);
  expect(Math.abs(piksel - cssGenislik * olcek), `${ad}: ${piksel} px, ölçek ${olcek} bekleniyordu`).toBeLessThanOrEqual(2);
}

/** Öğelerin birleşik belge kutusu, paylı ve tam piksele yuvarlanmış. */
async function kirpKutusu(page: Page, kirp: Kirp, ad: string): Promise<{ kutu: Kutu; kose: number }> {
  let x1 = Infinity;
  let y1 = Infinity;
  let x2 = -Infinity;
  let y2 = -Infinity;
  for (const o of kirp.ogeler) {
    const k = await belgeKutusu(page, o);
    x1 = Math.min(x1, k.x1);
    y1 = Math.min(y1, k.y1);
    x2 = Math.max(x2, k.x2);
    y2 = Math.max(y2, k.y2);
  }
  for (const o of kirp.yatay ?? []) {
    const k = await belgeKutusu(page, o);
    x1 = Math.min(x1, k.x1);
    x2 = Math.max(x2, k.x2);
  }
  const px = typeof kirp.pay === 'number' ? kirp.pay : kirp.pay.x;
  const py = typeof kirp.pay === 'number' ? kirp.pay : kirp.pay.y;
  let cx1 = Math.max(0, x1 - px);
  let cy1 = Math.max(0, y1 - py);
  let cx2 = x2 + px;
  let cy2 = y2 + py;
  let kose = 0;
  if (kartaKirpilirMi(kirp)) {
    // Öğe görüntüsü: kırpım, öğeyi içeren kartın (yüzey rengi dolgulu kap) sınırına kıstırılır.
    const kart = await kartKutusu(kirp.ogeler[0], ad);
    for (const o of kirp.ogeler) {
      const k = await belgeKutusu(page, o);
      if (k.x1 < kart.x1 - 0.5 || k.y1 < kart.y1 - 0.5 || k.x2 > kart.x2 + 0.5 || k.y2 > kart.y2 + 0.5) {
        throw new Error(`${ad}: kırpılan öğe kartın dışına taşıyor`);
      }
    }
    if (kirp.sagBosluguKirp) {
      if (kart.sagDolgu <= 0) throw new Error(`${ad}: kartın sağ iç dolgusu ölçülemedi`);
      const icerikSagi = Math.max(...(await Promise.all(kirp.ogeler.map(icerikSagKenari))));
      kart.x2 = Math.min(kart.x2, icerikSagi + kart.sagDolgu);
      console.log(`${ad}: içeriğin sağ kenarı ${icerikSagi.toFixed(1)}, kart dolgusu ${kart.sagDolgu} css px`);
    }
    // İşaret daireleri kartın içinde kalmalı (beyaz halka kart yüzeyinde görünmez, sayılmaz); yoksa
    // kırpım genişletilmez, hata verilir.
    const isaretler = await page.evaluate(() =>
      [...document.querySelectorAll('[data-kilavuz-isaret]')].map((d) => {
        const r = d.getBoundingClientRect();
        return {
          numara: d.getAttribute('data-kilavuz-isaret'),
          x1: r.left + window.scrollX,
          y1: r.top + window.scrollY,
          x2: r.right + window.scrollX,
          y2: r.bottom + window.scrollY,
        };
      }),
    );
    for (const i of isaretler) {
      if (i.x1 < kart.x1 - 0.5 || i.y1 < kart.y1 - 0.5 || i.x2 > kart.x2 + 0.5 || i.y2 > kart.y2 + 0.5) {
        throw new Error(`${ad}: işaret ${i.numara} kartın dışına düşüyor (kart ${JSON.stringify(kart)}, işaret ${JSON.stringify(i)})`);
      }
    }
    cx1 = Math.max(cx1, kart.x1);
    cy1 = Math.max(cy1, kart.y1);
    cx2 = Math.min(cx2, kart.x2);
    cy2 = Math.min(cy2, kart.y2);
    kose = kart.kose;
  }
  // Kart sınırı kesirli olabilir: içe doğru yuvarlanır, kenarda kart dışı piksel kalmaz.
  const aralik = kartaKirpilirMi(kirp);
  const x = aralik ? Math.ceil(cx1) : Math.floor(cx1);
  const y = aralik ? Math.ceil(cy1) : Math.floor(cy1);
  const sag = aralik ? Math.floor(cx2) : Math.ceil(cx2);
  const alt = aralik ? Math.floor(cy2) : Math.ceil(cy2);
  return { kutu: { x, y, width: sag - x, height: alt - y }, kose };
}

/** Öğedeki görünür içeriğin (metin satırları, düğmeler, alanlar) en sağ belge x'i; blok kutuları sayılmaz. */
async function icerikSagKenari(oge: Locator): Promise<number> {
  return oge.evaluate((el) => {
    const kutular: DOMRect[] = [...el.querySelectorAll('button, input')].map((d) => d.getBoundingClientRect());
    const gezgin = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    while (gezgin.nextNode()) {
      const aralik = document.createRange();
      aralik.selectNodeContents(gezgin.currentNode);
      kutular.push(...aralik.getClientRects());
    }
    return Math.max(...kutular.filter((k) => k.width > 0 && k.height > 0).map((k) => k.right)) + window.scrollX;
  });
}

/**
 * Öğeyi içeren kart: en yakın atadan, hesaplanmış arka planı `--surface` rengi olan (donuk) kap.
 * Bulunamazsa hata verir; kart kutusu, köşe yarıçapı ve sağ iç dolgusu (css px) döner.
 */
async function kartKutusu(oge: Locator, ad: string) {
  const bulgu = await oge.evaluate((el) => {
    const hex = getComputedStyle(document.documentElement).getPropertyValue('--surface').trim();
    const probe = document.createElement('div');
    probe.style.color = hex;
    document.body.appendChild(probe);
    const yuzey = getComputedStyle(probe).color;
    probe.remove();
    for (let a: Element | null = el; a; a = a.parentElement) {
      const cs = getComputedStyle(a);
      if (cs.backgroundColor === yuzey) {
        const r = a.getBoundingClientRect();
        return {
          x1: r.left + window.scrollX,
          y1: r.top + window.scrollY,
          x2: r.right + window.scrollX,
          y2: r.bottom + window.scrollY,
          kose: Math.max(parseFloat(cs.borderTopLeftRadius) || 0, parseFloat(cs.borderTopRightRadius) || 0),
          sagDolgu: parseFloat(cs.paddingRight) || 0,
        };
      }
    }
    return null;
  });
  if (!bulgu) throw new Error(`${ad}: öğeyi içeren yüzey rengi dolgulu kart bulunamadı`);
  return bulgu;
}

/** Ekran görüntüsü: başlıktan alt çubuğa (Devam) kadar, paylı. */
function ekranKirp(page: Page, ...ek: Locator[]): Kirp {
  return { ogeler: [page.getByRole('heading', { level: 1 }), page.getByTestId('devam'), ...ek], pay: PAY };
}

/** Sayfayı açar; sabit saat ve açık tema denetlenir. */
async function ac(page: Page, url: string) {
  await page.clock.setFixedTime(SAAT);
  await page.goto(url);
  await expect(page.getByTestId('birakma-alani')).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('data-tema', 'acik');
}

/** İsteğe bağlı şablonla dosyayı okur, kartı bekler. */
async function dosyaYukle(page: Page, dosya: Dosya, sablon?: string) {
  if (sablon) {
    await page.getByTestId('sablon-girdi').setInputFiles(sablon);
    await expect(page.getByTestId('sablon-durumu')).toBeVisible();
  }
  await page.getByTestId('dosya-girdi').setInputFiles(dosya);
  await expect(page.getByTestId('dosya-karti')).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
}

async function bilgilereGec(page: Page) {
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-2$/);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Hangi bilgiler dengelensin?');
}

/**
 * Fikstür yalnız kendi sayfasının CSP kaydını ve hatalarını denetler; üreticinin açtığı ek sayfalar
 * (ağ yasağı bağlam düzeyinde, onlara da uygulanır) kapatılmadan önce burada denetlenir.
 */
async function yeniSayfa(context: BrowserContext) {
  const p = await context.newPage();
  const hatalar: string[] = [];
  p.on('pageerror', (h) => hatalar.push(String(h)));
  const kapat = async () => {
    const ihlaller = await p.evaluate(
      () => (window as unknown as { __cspIhlalleri?: unknown[] }).__cspIhlalleri ?? [],
    );
    expect(ihlaller, 'CSP ihlali olmamalı').toEqual([]);
    expect(hatalar, 'sayfa hatası olmamalı').toEqual([]);
    await p.close();
  };
  return { p, kapat };
}

/** Bir varyantı (isteğe bağlı şablonla) yeni sayfada açıp Bilgiler'e geçer. */
async function varyantBilgiler(context: BrowserContext, url: string, dosya: VaryantDosyasi, sablon?: string) {
  const s = await yeniSayfa(context);
  await ac(s.p, url);
  await dosyaYukle(s.p, dosya, sablon);
  await bilgilereGec(s.p);
  return s;
}

/** Bilgi satırı görüntüsü (yalnız satır, yatayda paylı). */
async function satirGoruntusu(page: Page, ad: string, baslik: string, isaretler: Isaret[]) {
  const s = satir(page, baslik);
  await goruntu(page, ad, s, isaretler, { ogeler: [s], pay: SATIR_PAYI });
}

test('kılavuz görselleri ve metinler.json', async ({ page, context }, info) => {
  const html = kilavuzHtml();
  mkdirSync(CIKTI, { recursive: true });

  // --- Adım 1 · Dosya ---------------------------------------------------------------------------
  await ac(page, html.url);
  await expect(page).toHaveURL(/#adim-1$/);
  await expect(page.getByTestId('ornek-karti')).toBeVisible();
  await metinKaydet(page, 'dosya');
  await goruntu(
    page,
    'dosya-ekrani',
    page.getByTestId('ekran'),
    [
      { secici: tid('birakma-alani'), numara: 1, yer: 'sol' },
      { secici: tid('ornek-karti'), numara: 2, yer: 'sol' },
      { secici: 'role=button[name="Önceki bir çalışmanın ayarlarını kullan"]', numara: 3, yer: 'sol' },
      { secici: tid('devam-nedeni'), numara: 4, yer: 'sol' },
    ],
    ekranKirp(page),
  );
  const ornekKarti = page.getByTestId('ornek-karti');
  await goruntu(
    page,
    'dosya-ornek-karti',
    ornekKarti,
    [
      { secici: `${tid('ornek-karti')} table`, numara: 1, yer: 'sol' },
      { secici: `${tid('ornek-karti')} ul`, numara: 2, yer: 'sol' },
      { secici: 'role=button[name="Örnek dosyayı indir"]', numara: 3, yer: 'sol' },
    ],
    { ogeler: [ornekKarti], pay: DAR_PAY },
  );

  await dosyaYukle(page, ORNEK_YOLU);
  const kart = page.getByTestId('dosya-karti');
  await expect(kart).toContainText('equiset-ornek.xlsx');
  await expect(kart).toContainText('55 kişi');
  await expect(kart).toContainText('5 bilgi');
  await metinKaydet(page, 'dosya-yuklendi');
  await goruntu(
    page,
    'dosya-yuklendi',
    kart,
    [
      { secici: tid('dosya-karti'), numara: 1, yer: 'sol' },
      { secici: 'role=button[name="Başka dosya"]', numara: 2, yer: 'sol' },
      { secici: 'role=button[name="Başlık satırı değiştir"]', numara: 3, yer: 'sag' },
      { secici: tid('devam'), numara: 4, yer: 'sol' },
    ],
    ekranKirp(page),
  );

  // --- Adım 2 · Bilgiler ------------------------------------------------------------------------
  await bilgilereGec(page);
  const liste = page.getByTestId('bilgi-listesi');
  await expect(liste).toBeVisible();
  await expect(page.getByTestId('bilgi-satiri')).toHaveCount(4);
  await metinKaydet(page, 'bilgiler');
  await goruntu(
    page,
    'bilgiler-liste',
    liste,
    [
      { secici: tid('kimlik-satiri'), numara: 1, yer: 'sol' },
      { secici: `${satirSecici('Yaş')} [role="switch"]`, numara: 2, yer: 'sol' },
      { secici: `${satirSecici('Yaş')} button:has-text("türü değiştir")`, numara: 3, yer: 'sag' },
      { secici: `${satirSecici('Cinsiyet')} label`, numara: 4, yer: 'sol' },
      { secici: tid('tumu-durumu'), numara: 5, yer: 'sol' },
    ],
    { ogeler: [page.getByRole('heading', { level: 1 }), liste.locator('..')], pay: PAY },
  );

  const cinsiyet = satir(page, 'Cinsiyet');
  const esit = cinsiyet.getByRole('checkbox', { name: 'Her seçeneği gruplara birebir eşit dağıt' });
  await esit.check();
  await expect(esit).toBeChecked();
  await metinKaydet(page, 'bilgiler-esit-dagit');
  await satirGoruntusu(page, 'bilgiler-esit-dagit', 'Cinsiyet', [
    { secici: `${satirSecici('Cinsiyet')} label`, numara: 1, yer: 'sol' },
  ]);

  // --- Adım 3 · Gruplar -------------------------------------------------------------------------
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-3$/);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Gruplar');
  await expect(page.getByTestId('devam')).toBeEnabled({ timeout: 30_000 });
  await metinKaydet(page, 'gruplar');
  await goruntu(
    page,
    'gruplar-ekrani',
    page.getByTestId('ekran'),
    [
      { secici: 'role=textbox[name="Birinci grubun adı"]', numara: 1, yer: 'sol' },
      { secici: 'role=spinbutton[name="Birinci grubun kişi sayısı"]', numara: 2, yer: 'sol' },
      { secici: 'role=button[name="Eşit böl"]', numara: 3, yer: 'sol' },
      { secici: 'summary:has-text("Gelişmiş")', numara: 4, yer: 'sol' },
      { secici: tid('devam'), numara: 5, yer: 'sol' },
    ],
    ekranKirp(page),
  );

  await page.locator('summary', { hasText: 'Gelişmiş' }).click();
  const hassasiyet = page.getByRole('group', { name: 'Denge hassasiyeti' });
  await hassasiyet.getByRole('button', { name: '0,01', exact: true }).click();
  await expect(hassasiyet.getByRole('button', { name: '0,01', exact: true })).toHaveAttribute('aria-pressed', 'true');
  const tohum = page.getByRole('textbox', { name: 'Başlangıç sayısı' });
  await tohum.fill(TOHUM);
  await expect(tohum).toHaveValue(TOHUM);
  await metinKaydet(page, 'gruplar-gelismis');
  const gelismis = page.locator('details', { has: page.locator('summary', { hasText: 'Gelişmiş' }) });
  await expect(page.getByTestId('hassasiyet-basligi')).toBeVisible();
  await goruntu(
    page,
    'gruplar-gelismis',
    gelismis,
    [
      { secici: tid('hassasiyet-basligi'), numara: 1, yer: 'sol' },
      { secici: 'role=group[name="Bilgisi eksik kişiler"]', numara: 2, yer: 'sol' },
      { secici: 'role=textbox[name="Başlangıç sayısı"]', numara: 3, yer: 'sol' },
    ],
    { ogeler: [gelismis], pay: DAR_PAY, sagBosluguKirp: true },
  );

  // --- Adım 4–5 · Oluşturuluyor ve Sonuç --------------------------------------------------------
  // Oluşturuluyor ekranı kısa sürdüğü için belirlenimci yakalanamaz; görüntülenmez.
  await page.getByTestId('devam').click();
  await expect(page).toHaveURL(/#adim-5$/, { timeout: 120_000 });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(HUKUMLER);
  await expect(page.getByTestId('durum-listesi')).toBeVisible();
  await metinKaydet(page, 'sonuc');
  const ayarlaraDon = page.getByRole('button', { name: 'Ayarlara dön' });
  const yeniDosya = page.getByRole('button', { name: 'Yeni dosyayla başla' });
  await goruntu(
    page,
    'sonuc-karti',
    page.getByTestId('ekran'),
    [
      { secici: 'h1', numara: 1, yer: 'sol' },
      { secici: tid('grup-sayilari'), numara: 2, yer: 'sol' },
      { secici: 'role=button[name="Excel\'i indir"]', numara: 3, yer: 'sol' },
      { secici: 'role=button[name="Bu ayarları sonraki çalışma için kaydet"]', numara: 4, yer: 'sol' },
      { secici: `${tid('durum-satiri')} >> nth=0`, numara: 5, yer: 'sol' },
      { secici: 'summary:has-text("Ayrıntılı denge raporu")', numara: 6, yer: 'sol' },
    ],
    // Üstte ve altta az sayfa zemini: şekil, yazısı 6 puntonun altına inmeden 6.2'nin girişiyle aynı sayfaya
    // sığar (sığmazsa sonraki sayfaya kayar ve ④–⑥ açıklamaları şeklin önüne geçer).
    { ogeler: [page.getByRole('heading', { level: 1 }), ayarlaraDon, yeniDosya], pay: { x: PAY, y: 8 }, sayfa: true },
  );

  await page.locator('summary', { hasText: 'Ayrıntılı denge raporu' }).click();
  const grafik = page.getByTestId('love-grafigi');
  await expect(grafik).toBeVisible();
  const grafikKabi = grafik.locator('..');
  await goruntu(
    page,
    'sonuc-grafik',
    grafikKabi,
    [
      { secici: tid('grafik-basligi'), numara: 1, yer: 'sol' },
      // Etiket tam genişlikte bir kutu (metin ortada); işaret gölgeli şeridin kendisine konur.
      { secici: tid('love-serit'), numara: 2, yer: 'sol' },
      { secici: `${tid('love-satiri')} >> nth=0`, numara: 3, yer: 'sol' },
      { secici: `${tid('love-sutun-basligi')}:has-text("Fark")`, numara: 4, yer: 'sag' },
      { secici: tid('love-yon-sol'), numara: 5, yer: 'sol' },
    ],
    { ogeler: [grafikKabi], pay: DAR_PAY },
  );

  const apa = page.locator('#apa-tablosu');
  await expect(page.getByTestId('apa-tablo')).toBeVisible();
  // Tablo dipnotuyla (Not.) birlikte; tam ölçekte bütçeyi aşarsa yalnız bu görsel 1,5 ölçekle alınır.
  await expect(page.getByTestId('apa-kaydirma')).toContainText('Not.');
  await goruntu(
    page,
    'sonuc-apa',
    apa,
    [
      { secici: '#apa-tablosu [role="group"]', numara: 1, yer: 'sol' },
      { secici: '#apa-tablosu button:has-text("Tabloyu kopyala")', numara: 2, yer: 'sag' },
      { secici: tid('apa-tablo'), numara: 3, yer: 'sol' },
    ],
    { ogeler: [apa], pay: DAR_PAY },
    1.5,
  );

  const teknik = page.getByTestId('teknik-ozet');
  await expect(teknik).toBeVisible();
  await expect(teknik).toContainText(TOHUM);
  await goruntu(
    page,
    'sonuc-teknik-ozet',
    teknik,
    [{ secici: `${tid('teknik-ozet')} .font-mono`, numara: 1, yer: 'sag' }],
    { ogeler: [page.locator('h2', { hasText: 'Teknik özet' }), teknik], pay: DAR_PAY },
  );

  const indirme = page.waitForEvent('download', { timeout: 30_000 });
  await page.getByRole('button', { name: "Excel'i indir" }).click();
  const d = await indirme;
  const sonucYolu = info.outputPath(d.suggestedFilename());
  await d.saveAs(sonucYolu);
  await expect(page.getByText('İndirildi.')).toBeVisible();
  await metinKaydet(page, 'sonuc-indirildi');

  // --- Şablon: önceki sonuç dosyası + örnek dosya -----------------------------------------------
  {
    const s = await yeniSayfa(context);
    await ac(s.p, html.url);
    await dosyaYukle(s.p, ORNEK_YOLU, sonucYolu);
    await metinKaydet(s.p, 'sablon-dosya');
    await bilgilereGec(s.p);
    await expect(s.p.getByTestId('sablon-bandi')).toBeVisible();
    await metinKaydet(s.p, 'sablon-bilgiler');
    await s.kapat();
  }

  // --- Şablon + tür varyantı: yeni bilgi (Ön test) "Yeni" rozeti ve "Onayla" ile -------------------
  {
    const s = await varyantBilgiler(context, html.url, turVaryanti(), sonucYolu);
    const bant = s.p.getByTestId('sablon-bandi');
    await expect(bant).toBeVisible();
    const onayla = satir(s.p, TUR_BASLIGI).getByRole('button', { name: `Onayla: ${TUR_BASLIGI}` });
    await expect(onayla).toBeVisible();
    await expect(satir(s.p, TUR_BASLIGI).getByTestId('rozet')).toHaveText('Yeni');
    await metinKaydet(s.p, 'sablon-onayla');
    await goruntu(
      s.p,
      'sablon-bandi',
      bant,
      [
        { secici: tid('sablon-bandi'), numara: 1, yer: 'sol' },
        { secici: `${satirSecici(TUR_BASLIGI)} ${tid('rozet')}`, numara: 2, yer: 'sag' },
        { secici: `role=button[name="Onayla: ${TUR_BASLIGI}"]`, numara: 3, yer: 'sol' },
      ],
      {
        ogeler: [s.p.getByRole('heading', { level: 1 }), bant, s.p.getByTestId('bilgi-listesi').locator('..')],
        pay: PAY,
      },
    );
    await s.kapat();
  }

  // --- Şablon + kimlik varyantı: kimlik sorusu --------------------------------------------------
  {
    const s = await varyantBilgiler(context, html.url, kimlikVaryanti(), sonucYolu);
    const soru = s.p.getByTestId('kimlik-sorusu');
    await expect(soru).toBeVisible();
    await metinKaydet(s.p, 'varyant-kimlik');
    await goruntu(
      s.p,
      'varyant-kimlik',
      soru,
      [
        { secici: tid('kimlik-sorusu'), numara: 1, yer: 'sol' },
        { secici: `${tid('kimlik-sorusu')} button:has-text("Öğrenci No")`, numara: 2, yer: 'sag' },
      ],
      // Bant sayfa zemininde, soru kartta: sayfa bileşimi (ekran görüntüleri gibi), karta kıstırılmaz.
      { ogeler: [s.p.getByTestId('sablon-bandi'), soru], pay: DAR_PAY, sayfa: true },
    );
    await s.kapat();
  }

  // --- Tür varyantı: Ön test (0–8 puan), "türü değiştir"in öncesi ve sonrası ----------------------
  // Bir miktar, ama yalnız 9 farklı değer var: v0.3.0 bunu "9 seçenek" (kategori) önerir (çekirdek:
  // farklı değer > min(10, n/2) ise Sayı). "Önce" 9 seçenek, "türü değiştir"den sonra Sayı.
  {
    const s = await varyantBilgiler(context, html.url, turVaryanti());
    const onTest = satir(s.p, TUR_BASLIGI);
    const degistir = `${satirSecici(TUR_BASLIGI)} button:has-text("türü değiştir")`;
    await expect(onTest).toContainText(TUR_SECENEK);
    await metinKaydet(s.p, 'varyant-tur-once');
    await satirGoruntusu(s.p, 'varyant-tur-once', TUR_BASLIGI, [{ secici: degistir, numara: 1, yer: 'sag' }]);
    await onTest.getByRole('button', { name: `${TUR_BASLIGI} türünü değiştir` }).click();
    await expect(onTest).toContainText('Sayı');
    await expect(onTest).not.toContainText(TUR_SECENEK);
    await metinKaydet(s.p, 'varyant-tur-sonra');
    await satirGoruntusu(s.p, 'varyant-tur-sonra', TUR_BASLIGI, [{ secici: degistir, numara: 1, yer: 'sag' }]);
    await s.kapat();
  }

  // --- Ondalık ayırıcı sorusu -------------------------------------------------------------------
  {
    const s = await varyantBilgiler(context, html.url, ondalikVaryanti());
    await expect(s.p.getByTestId('ayirici-sorusu')).toBeVisible();
    await metinKaydet(s.p, 'varyant-ondalik');
    await satirGoruntusu(s.p, 'varyant-ondalik', 'Gelir', [
      { secici: tid('ayirici-sorusu'), numara: 1, yer: 'sol' },
    ]);
    await s.kapat();
  }

  // --- "Diğer" önerisi --------------------------------------------------------------------------
  {
    const s = await varyantBilgiler(context, html.url, digerVaryanti());
    await expect(s.p.getByTestId('diger-onerisi')).toBeVisible();
    await metinKaydet(s.p, 'varyant-diger');
    await satirGoruntusu(s.p, 'varyant-diger', 'İl', [
      { secici: tid('diger-onerisi'), numara: 1, yer: 'sol' },
      { secici: `${tid('diger-onerisi')} button`, numara: 2, yer: 'sag' },
    ]);
    await s.kapat();
  }

  // --- Herkeste aynı değer ----------------------------------------------------------------------
  {
    const s = await varyantBilgiler(context, html.url, sabitVaryanti());
    await expect(s.p.getByTestId('sabit-aciklama')).toBeVisible();
    await metinKaydet(s.p, 'varyant-sabit');
    await satirGoruntusu(s.p, 'varyant-sabit', 'Şube', [
      { secici: tid('sabit-aciklama'), numara: 1, yer: 'ust' },
      { secici: `${satirSecici('Şube')} [role="switch"]`, numara: 2, yer: 'ust' },
      { secici: `${satirSecici('Şube')} ${tid('sutun-uyarisi')}`, numara: 3, yer: 'sol' },
    ]);
    await s.kapat();
  }

  // --- metinler.json, boyutlar ve bütçe ---------------------------------------------------------
  const metinler: Metinler = { surum: KILAVUZ_SURUMU, html_sha256: html.sha256, ekranlar };
  writeFileSync(path.join(CIKTI, 'metinler.json'), JSON.stringify(metinler, null, 2) + '\n');

  let toplam = 0;
  for (const { ad, bayt } of boyutlar) {
    toplam += bayt;
    const kb = (bayt / 1024).toFixed(1);
    console.log(`${ad}.png ${kb} KB`);
    if (bayt > GORSEL_SINIRI) console.log(`BÜTÇE AŞIMI: ${ad}.png ${kb} KB > 300 KB`);
  }
  console.log(`toplam ${boyutlar.length} görsel, ${(toplam / 1024).toFixed(1)} KB`);
  if (toplam > TOPLAM_SINIR) console.log(`BÜTÇE AŞIMI: toplam ${(toplam / 1024).toFixed(1)} KB > 5 MB`);
  expect(boyutlar.length).toBe(GORSEL_SAYISI);
  expect(kullanilmayanIzinler(KIRILMA_IZINLERI, karsilastirilan), 'karşılaştırılmayan görsele verilmiş kırılma izni').toEqual([]);
});
