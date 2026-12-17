// Sayfa akışı denetimi: dizilen PDF'te her içerik sayfasının altında kalan boşluk ve bu boşluğun sınıfı.
// Boşluk PDF'in çizim akışından (metin, çizgi, dolgu, görsel), sınıf belgenin yapısından okunur: ardından
// yeni bir bölüm, kısım ya da ek açılan (ya da belgenin sonundaki) sayfa "bölüm sonu", diğerleri "bölüm
// içi"dir. Kapak, künye, içindekiler ve kısım açılışları içerik sayfası sayılmaz. Dış araç gerekmez.
import { inflateSync } from 'node:zlib';

/** Bölüm içinde izin verilen en büyük boşluk (metin alanının oranı). */
export const AZAMI_BOSLUK = 1 / 3;

/** Belgenin yapısı; YAPI_IFADESI'nin Typst'ten okuduğu değer. Sayfalar PDF sayfasıdır (1'den). */
export type Yapi = {
  /** Kısım ve numaralı bölüm/ek başlıkları: bunlar her zaman yeni sayfada başlar. */
  acilislar: { tur: 'kisim' | 'bolum'; sayfa: number }[];
  /** Girişin (1. gövde sayfası) ya da giriş yoksa ilk bölümün sayfası ve basılan numarası. */
  ilk: { sayfa: number; basilan: number };
  /** Metin alanı (pt, sayfanın üstünden). */
  alan: { ust: number; alt: number };
};

/** `typstDegerlendir(giris, YAPI_IFADESI)` → Yapi. */
export const YAPI_IFADESI = `{
  import "/web/kilavuz/sablon/kilavuz.typ": sayfa-duzeni
  let ilk = query(<acilis>).first().location()
  (
    acilislar: query(<baslik>).filter(m => m.value.tur == "kisim" or (m.value.tur == "bolum" and m.value.no != none))
      .map(m => (tur: m.value.tur, sayfa: m.location().page())),
    ilk: (sayfa: ilk.page(), basilan: counter(page).at(ilk).first()),
    alan: (ust: sayfa-duzeni.kenar.top.pt(), alt: sayfa-duzeni.metin-alti.pt()),
  )
}`;

export type SayfaBoslugu = {
  /** Basılan sayfa numarası. */
  sayfa: number;
  pdfSayfasi: number;
  /** Sayfanın altındaki boşluğun metin alanına oranı. */
  oran: number;
  sinif: 'bölüm sonu' | 'bölüm içi';
};

/** `bas`tan sonraki ilk PDF akışının açılmış içeriği. */
export function pdfAkisi(pdf: Buffer, bas: number): string {
  const m = /stream\r?\n/g;
  const ham = pdf.toString('latin1');
  m.lastIndex = bas;
  m.exec(ham);
  const govde = pdf.subarray(m.lastIndex, ham.indexOf('endstream', m.lastIndex));
  try {
    return inflateSync(govde).toString('latin1');
  } catch {
    return govde.toString('latin1');
  }
}

/** Her sayfanın çizim akışı ve yüksekliği (pt). */
function sayfaAkislari(pdf: Buffer): { akis: string; yukseklik: number }[] {
  const ham = pdf.toString('latin1');
  const al = (metin: string, desen: RegExp): string => {
    const deger = desen.exec(metin)?.[1];
    if (deger === undefined) throw new Error(`PDF'te bulunamadı: ${desen}`);
    return deger;
  };
  const yer = (no: string): number => {
    const m = new RegExp(`(?:^|\\n)${no} 0 obj\\b`).exec(ham);
    if (!m) throw new Error(`PDF nesnesi yok: ${no}`);
    return m.index;
  };
  const kids = al(ham, /\/Type\s*\/Pages\b[^>]*?\/Kids\s*\[([^\]]*)\]/);
  return [...kids.matchAll(/(\d+) 0 R/g)].map(([, no]) => {
    const bas = yer(no as string);
    const sayfa = ham.slice(bas, ham.indexOf('endobj', bas));
    return {
      akis: pdfAkisi(pdf, yer(al(sayfa, /\/Contents (\d+) 0 R/))),
      yukseklik: Number(al(sayfa, /\/MediaBox\s*\[\s*\S+\s+\S+\s+\S+\s+([\d.]+)\s*\]/)),
    };
  });
}

/** Çizim akışının işleçleri ve sayısal işlenenleri; dizgiler (…) ve sözlükler <<…>> atlanır. */
function* islecler(akis: string): Generator<{ ad: string; sayilar: number[] }> {
  let sayilar: number[] = [];
  const parca = /\s+|[[\]]|<<|>>|<[0-9A-Fa-f\s]*>|\/[^\s/<>[\]()]*|[+-]?(?:\d+\.?\d*|\.\d+)|[A-Za-z'"*]+[0-9]?/y;
  for (let i = 0; i < akis.length; ) {
    if (akis[i] === '(') {
      for (let derinlik = 1; derinlik > 0; ) {
        const k = akis[++i];
        if (k === undefined) throw new Error('PDF akışında kapanmayan dizgi');
        if (k === '\\') i++;
        else if (k === '(') derinlik++;
        else if (k === ')') derinlik--;
      }
      i++;
      continue;
    }
    parca.lastIndex = i;
    const p = parca.exec(akis)?.[0];
    if (p === undefined) throw new Error(`PDF akışında tanınmayan parça: ${akis.slice(i, i + 20)}`);
    i += p.length;
    if (/^[+\-.\d]/.test(p)) sayilar.push(Number(p));
    else if (/^[A-Za-z'"]/.test(p)) {
      yield { ad: p, sayilar };
      sayilar = [];
    }
  }
}

type Matris = [number, number, number, number, number, number];
const carp = (m: Matris, n: Matris): Matris => [
  m[0] * n[0] + m[1] * n[2], m[0] * n[1] + m[1] * n[3],
  m[2] * n[0] + m[3] * n[2], m[2] * n[1] + m[3] * n[3],
  m[4] * n[0] + m[5] * n[2] + n[4], m[4] * n[1] + m[5] * n[3] + n[5],
];

/**
 * Sayfadaki en alttaki içeriğin y'si (pt, sayfanın üstünden); metinde taban çizgisi. `alan`ın dışındakiler
 * (üst bilgi, alttaki sayfa numarası) sayılmaz; içerik yoksa alanın üstü.
 */
function icerikAlti(akis: string, yukseklik: number, alan: Yapi['alan']): number {
  let enAlt = alan.ust;
  let ctm: Matris = [1, 0, 0, 1, 0, 0];
  let metin: Matris = [1, 0, 0, 1, 0, 0];
  const yigin: Matris[] = [];
  let yol: number[] = [];
  const y = (m: Matris, px: number, py: number): number => yukseklik - (m[1] * px + m[3] * py + m[5]);
  const isle = (ys: number[]): void => {
    for (const v of ys) if (v <= alan.alt + 0.5) enAlt = Math.max(enAlt, v);
  };
  for (const { ad, sayilar } of islecler(akis)) {
    const son6 = sayilar.slice(-6) as Matris;
    if (ad === 'q') yigin.push(ctm);
    else if (ad === 'Q') ctm = yigin.pop() ?? ctm;
    else if (ad === 'cm') ctm = carp(son6, ctm);
    else if (ad === 'BT') metin = [1, 0, 0, 1, 0, 0];
    else if (ad === 'Tm') metin = son6;
    else if (ad === 'Tj' || ad === 'TJ') isle([y(carp(metin, ctm), 0, 0)]);
    else if (ad === 'Do') isle([y(ctm, 0, 0), y(ctm, 1, 0), y(ctm, 0, 1), y(ctm, 1, 1)]);
    else if (ad === 'm' || ad === 'l' || ad === 'c') {
      for (let k = 0; k + 1 < sayilar.length; k += 2) yol.push(y(ctm, sayilar[k] as number, sayilar[k + 1] as number));
    } else if (ad === 're') {
      const [rx, ry, rw, rh] = sayilar.slice(-4) as [number, number, number, number];
      yol.push(y(ctm, rx, ry), y(ctm, rx + rw, ry + rh));
    } else if (/^(?:f\*?|F|S|s|B\*?|b\*?|n)$/.test(ad)) {
      // `n`: yalnız kırpma yolu, çizilmez.
      if (ad !== 'n') isle(yol);
      yol = [];
    }
  }
  return enAlt;
}

/** Her içerik sayfasının altındaki boşluk ve sınıfı, sayfa sırasıyla. */
export function sayfaBosluklari(pdf: Buffer, yapi: Yapi): SayfaBoslugu[] {
  const akislar = sayfaAkislari(pdf);
  const kisimlar = new Set(yapi.acilislar.filter((a) => a.tur === 'kisim').map((a) => a.sayfa));
  const acilislar = new Set(yapi.acilislar.map((a) => a.sayfa));
  const { ust, alt } = yapi.alan;
  return akislar.flatMap(({ akis, yukseklik }, i) => {
    const pdfSayfasi = i + 1;
    if (pdfSayfasi < yapi.ilk.sayfa || kisimlar.has(pdfSayfasi)) return [];
    const bolumSonu = pdfSayfasi === akislar.length || acilislar.has(pdfSayfasi + 1);
    return [{
      sayfa: pdfSayfasi - yapi.ilk.sayfa + yapi.ilk.basilan,
      pdfSayfasi,
      oran: (alt - icerikAlti(akis, yukseklik, yapi.alan)) / (alt - ust),
      sinif: bolumSonu ? 'bölüm sonu' as const : 'bölüm içi' as const,
    }];
  });
}

/** Üçte birden büyük boşluk yalnız bölüm sonunda olabilir; bölüm içindekiler sayfası ve büyüklüğüyle hatadır. */
export function boslukDenetle(bosluklar: SayfaBoslugu[]): void {
  const hatali = bosluklar.filter((b) => b.sinif === 'bölüm içi' && b.oran > AZAMI_BOSLUK);
  if (hatali.length > 0) {
    throw new Error(`bölüm içinde üçte birden büyük boşluk: ${
      hatali.map((b) => `s. ${b.sayfa} (PDF ${b.pdfSayfasi}): %${Math.round(b.oran * 100)}`).join(', ')}`);
  }
}
