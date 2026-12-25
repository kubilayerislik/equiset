// Hata ve uyarı metinlerinin kurulumu (tasarım §8, yerleşim B). Metinlerin kendisi metin
// kümesindedir (`metin/tr.ts`, `metin/en.ts`: `hata`, `uyari`); burada yalnızca hangi metnin hangi
// alanlarla kurulacağı vardır. Metin kümesi verilmezse Türkçe.
import type { HataAlanlari } from './tipler/cekirdek/HataAlanlari';
import type { HataKodu } from './tipler/cekirdek/HataKodu';
import type { MissingMethod } from './tipler/cekirdek/MissingMethod';
import type { TabakaEtiketi } from './tipler/cekirdek/TabakaEtiketi';
import type { Uyari } from './tipler/cekirdek/Uyari';
import { duzeyAdi, tabakaEtiketiAdi, tabakaEtiketiEsit } from './model/duzey.ts';
import { en } from './metin/en.ts';
import type { Metinler } from './metin/tipler.ts';
import { tr } from './metin/tr.ts';
import {
  cekirdekHatasiMi,
  type CekirdekHatasi,
  type HataAyrintisi,
  type ISTEMCI_HATA_KODLARI,
  type WasmIstemciHatasi,
} from './wasm-istemci-cekirdek.ts';

/** Çekirdekte olmayan, yalnız web tarafının ürettiği kodlar. */
export type WebKodu =
  | keyof typeof ISTEMCI_HATA_KODLARI
  | 'ANALIZ_YOK'
  | 'WASM_BASLATILAMADI'
  | 'BILINMEYEN'
  | 'OKUMA_IPTAL_EDILDI';

/** Kod başına Türkçe genel ileti (`Metinler.hata.metinler`). */
export const HATA_METINLERI: Record<HataKodu | WebKodu, string> = tr.hata.metinler;

const METINLER: Record<keyof HataAyrintisi, Metinler> = { tr, en };

/** Boş hata alanları (alanı olmayan hata; arayüzün kendisinin kurduğu çekirdek hatası). */
export function bosAlanlar(): HataAlanlari {
  return {
    satir: null,
    sutun: null,
    ornekler: [],
    n_t: null,
    n_c: null,
    n: null,
    sayfa: null,
    denenen: [],
    ayrinti_anahtari: null,
    gosterge: null,
    sinir: null,
    a: null,
  };
}

/**
 * Çekirdeğin alanlarından (sayı, ad) biçimlenen iletiler (spec §6). Ayrıntı metni
 * ayrıştırılmaz; gereken alan yoksa genel metin kullanılır.
 */
function ozelMetin(kod: string, a: HataAlanlari, m: Metinler): string | undefined {
  const h = m.hata;
  switch (kod) {
    case 'HUCRE_COK_UZUN':
      if (a.satir === null) return undefined;
      return a.sutun !== null ? h.hucreSatirSutun(a.satir, a.sutun) : h.hucreSatir(a.satir);
    case 'ONDALIK_AYIRICI_CELISKI':
      return a.sutun === null ? undefined : h.ondalikCeliski(a.sutun);
    case 'ONDALIK_AYIRICI_BELIRSIZ':
      return a.sutun === null ? undefined : h.ondalikBelirsiz(a.sutun);
    case 'GRUP_COK_KUCUK':
      if (a.n_t === null || a.n_c === null) return undefined;
      return h.grupCokKucuk(a.n_t, a.n_c);
    case 'ESIK_ULASILAMAZ':
      return a.sutun === null ? undefined : h.esikUlasilamaz(a.sutun);
    case 'GRUP_BUYUKLUGU_ASIMI':
      if (a.n_t === null || a.n_c === null || a.n === null) return undefined;
      return h.grupBuyukluguAsimi(a.n_t, a.n_c, a.n_t + a.n_c, a.n);
    default:
      return undefined;
  }
}

/**
 * İstemciden ya da çekirdekten gelen yakalanmış değeri hata nesnesine çevirir: çekirdeğin
 * yapılı hatası (alanlar, iki dilde ayrıntı) olduğu gibi kalır; başka tipli hata
 * `{ kod, ayrinti }` olur (web katmanının iki dilli ayrıntısı `ayrintiEn` ile korunur); `kod`
 * taşımayan her değer (ör. beklenmeyen bir `Error`) `BILINMEYEN` olur.
 */
export function hataNesnesi(h: unknown): WasmIstemciHatasi {
  if (h && typeof h === 'object' && 'kod' in h) {
    const { kod, ayrinti, alanlar, ayrintiEn } = h as {
      kod: unknown;
      ayrinti?: unknown;
      alanlar?: unknown;
      ayrintiEn?: unknown;
    };
    if (alanlar && typeof alanlar === 'object' && ayrinti && typeof ayrinti === 'object') {
      const { tr: t, en: e } = ayrinti as { tr?: unknown; en?: unknown };
      return {
        kod: String(kod) as HataKodu,
        alanlar: alanlar as HataAlanlari,
        ayrinti: { tr: String(t ?? ''), en: String(e ?? '') },
      } satisfies CekirdekHatasi;
    }
    return {
      kod: String(kod),
      ayrinti: String(ayrinti ?? ''),
      ...(typeof ayrintiEn === 'string' ? { ayrintiEn } : {}),
    };
  }
  return { kod: 'BILINMEYEN', ayrinti: String(h) };
}

export type HataGosterimi = { metin: string; kod: string; teknik: string | null };

/**
 * Ayrıntısı ekranda gösterilmeyen kodlar: istatistik simgeleri (r/K/N, sınır ve a) ya da iç
 * sayılar taşır (`AZAMI_CEKIM_ASILDI`, `DEGISKEN_SAYISI_COK_FAZLA`, `ESIK_ULASILAMAZ`).
 */
const TEKNIGI_GIZLI: ReadonlySet<string> = new Set([
  'AZAMI_CEKIM_ASILDI',
  'DEGISKEN_SAYISI_COK_FAZLA',
  'ESIK_ULASILAMAZ',
]);

/**
 * Yerleşim B için hata gösterimi: `dil`deki cümle, gri kod ve (varsa) gri "Ayrıntı" olarak
 * gösterilecek teknik ayrıntı (ör. `SABLON_OKUNAMADI`'nın serde iletisi). Çekirdeğin hatasında
 * cümle alanlardan kurulur ve ayrıntı `dil`e göre seçilir (spec §6); web tarafının hatasında
 * ayrıntı tektir ya da (web katmanı kendi kurduysa) `ayrintiEn` ile iki dildedir.
 */
export function hataGosterimi(h: WasmIstemciHatasi, dil: keyof HataAyrintisi = 'tr'): HataGosterimi {
  const { kod } = h;
  const m = METINLER[dil];
  const metinler: Record<string, string> = m.hata.metinler;
  const cekirdek = cekirdekHatasiMi(h);
  const ozel = cekirdek ? ozelMetin(kod, h.alanlar, m) : undefined;
  const ayrinti = cekirdek ? h.ayrinti[dil] : dil === 'en' ? (h.ayrintiEn ?? h.ayrinti) : h.ayrinti;
  const metin = ozel ?? metinler[kod] ?? m.hata.metinler.BILINMEYEN;
  // Özel biçim alanları zaten cümleye çevirdiyse ayrıntı ayrıca gösterilmez.
  const teknik = ozel !== undefined || TEKNIGI_GIZLI.has(kod) || !ayrinti ? null : ayrinti;
  return { metin, kod, teknik };
}

const kisalt = (s: string, n = 30) => {
  const k = Array.from(s);
  return k.length > n ? `${k.slice(0, n).join('')}…` : s;
};

/** En çok `sinir` öğe; kalanlar "ve N satır daha" ile özetlenir. */
function satirListesi(satirlar: number[], m: Metinler, sinir = 10): string {
  const ilk = satirlar.slice(0, sinir).join(', ');
  const kalan = satirlar.length - sinir;
  return kalan > 0 ? m.uyari.satirKalan(ilk, kalan) : ilk;
}

/** "“a”, “b” ve “c”" */
export function veListesi(ogeler: string[], m: Metinler = tr): string {
  const t = ogeler.map(m.uyari.tirnak);
  return t.length <= 1 ? (t[0] ?? '') : `${t.slice(0, -1).join(', ')}${m.uyari.ve}${t[t.length - 1]}`;
}

/** Uyarı metninin çalıştığı çalıştırmanın bilgisi (çekirdek uyarısında olmayan veriler). */
export type UyariBaglami = {
  tabakaSutunlari: string[];
  /** Tabakalama gerçekten işledi mi (çökmediyse true); verilmezse çökmedi sayılır. */
  tabakalamaEtkin?: boolean;
};

/**
 * `TABAKALAMA_KAPALI` metni; `bilgiler` orantılı dağıtılamayan sütunların başlıklarıdır.
 * Boşsa ya da verilmezse bilgi adı yazılmaz. Sonuç ekranı çöken tabaka satırının altında da
 * bu cümleyi (o sütunla) gösterir.
 */
export function tabakalamaKapaliMetni(bilgiler: string[] = [], m: Metinler = tr): string {
  return m.uyari.tabakalamaKapali(veListesi(bilgiler, m), bilgiler.length);
}

/** Bilgi adsız `TABAKALAMA_KAPALI` metni (Türkçe). */
export const TABAKALAMA_KAPALI_METNI = tabakalamaKapaliMetni();

/**
 * `TABAKA_BIRLESTIRILDI` için düz cümle ("tabaka" kelimesi geçmez); Sonuç ekranı ve uyarı
 * listesi aynı cümleyi kullanır. Metin etiketlerin yapısından kurulur (spec §4.3), çekirdeğin
 * metni ayrıştırılmaz. Hedef `kucuk`: az kişili seçenekler kendi aralarında birleşti. Hedef
 * `kucuk_arti` (X): az kişili seçenekler X'e katıldı; çekirdek X'i `ozgun`'un sonuna da yazar,
 * ama X'te az kişi olduğu söylenmez. Başka hedef (çökmede `tum`) → `null`.
 */
export function birlestirmeMetni(
  u: { ozgun: TabakaEtiketi[]; hedef: TabakaEtiketi },
  m: Metinler = tr,
): string | null {
  let kucukler = u.ozgun;
  let ortak: string | null = null;
  const hedef = u.hedef;
  if (typeof hedef === 'object' && 'kucuk_arti' in hedef) {
    const katilinan: TabakaEtiketi = { degerler: hedef.kucuk_arti };
    ortak = tabakaEtiketiAdi(katilinan, m);
    let i = kucukler.length - 1;
    while (i >= 0 && !tabakaEtiketiEsit(kucukler[i]!, katilinan)) i--;
    if (i >= 0) kucukler = [...kucukler.slice(0, i), ...kucukler.slice(i + 1)];
  } else if (hedef !== 'kucuk') {
    return null;
  }
  if (kucukler.length === 0) return null;
  const liste = veListesi(
    kucukler.map((e) => tabakaEtiketiAdi(e, m)),
    m,
  );
  return m.uyari.birlestirme(liste, kucukler.length === 1, ortak);
}

function liste(ogeler: string[], m: Metinler, sinir = 10): string {
  const ilk = ogeler.slice(0, sinir).map(m.uyari.tirnak).join(', ');
  const kalan = ogeler.length - sinir;
  return kalan > 0 ? m.uyari.listeKalan(ilk, kalan) : ilk;
}

/**
 * Okuma sırasında bilinen sayı olmayan değerler (`ColumnSchema`); satır listesi yerine geçer.
 * `eksik` o anki eksik veri yöntemidir (Görev 33): "Gruplara alma"da cümleye ek gelir.
 */
export type SayiOlmayanAyrinti = { sayi: number; ornek: string; tekDeger: boolean; eksik: MissingMethod };

type UyariBicimi<K extends Uyari['kod']> = (
  u: Extract<Uyari, { kod: K }>,
  adlar: [string, string] | undefined,
  ayrinti: SayiOlmayanAyrinti | undefined,
  baglam: UyariBaglami | undefined,
  m: Metinler,
) => string;

export const UYARI_METINLERI: { [K in Uyari['kod']]: UyariBicimi<K> } = {
  YINELENEN_KIMLIK: (u, _adlar, _ayrinti, _baglam, m) => {
    const ornekler = u.degerler
      .slice(0, 5)
      .map((d) => m.uyari.kimlikOrnegi(d.deger, satirListesi(d.satirlar, m)))
      .join(', ');
    return m.uyari.yinelenenKimlik(u.sutun, ornekler, Math.max(0, u.degerler.length - 5));
  },
  SABIT_SUTUN: (u, _a, _b, _c, m) => m.uyari.sabitSutun(u.sutun),
  BOS_SUTUN: (u, _a, _b, _c, m) => m.uyari.bosSutun(u.sutun),
  COK_DUZEYLI: (u, _a, _b, _c, m) => m.uyari.cokDuzeyli(u.sutun, u.duzey_sayisi),
  NADIR_DUZEY: (u, _a, _b, _c, m) =>
    m.uyari.nadirDuzey(
      u.sutun,
      liste(
        u.duzeyler.map((d) => duzeyAdi(d, m)),
        m,
      ),
    ),
  BIRLESIK_HUCRE: (u, _a, _b, _c, m) => m.uyari.birlesikHucre(u.bolge_sayisi),
  HATALI_HUCRE: (u, _a, _b, _c, m) => m.uyari.hataliHucre(u.sutun, satirListesi(u.satirlar, m)),
  BOS_SATIR: (u, _a, _b, _c, m) => m.uyari.bosSatir(u.sayi),
  YINELENEN_BASLIK: (u, _a, _b, _c, m) => m.uyari.yinelenenBaslik(u.baslik, u.yeni_ad),
  HATALI_BASLIK: (u, _a, _b, _c, m) => m.uyari.hataliBaslik(u.sutun, u.yeni_ad),
  // `ayrinti` (okuma sırasında bilinen sayı, örnek) varsa tasarım §5.2 cümlesi; yoksa satır listesi.
  SAYI_OLMAYAN_DEGER: (u, _adlar, ayrinti, _baglam, m) =>
    ayrinti
      ? m.uyari.sayiOlmayan(
          u.sutun,
          ayrinti.sayi,
          kisalt(ayrinti.ornek),
          ayrinti.tekDeger,
          ayrinti.eksik === 'exclude_rows',
        )
      : m.uyari.sayiOlmayanSatirlar(u.sutun, satirListesi(u.satirlar, m)),
  EKSIK_NEDENIYLE_DISARIDA: (u, adlar, _ayrinti, _baglam, m) =>
    m.uyari.eksikNedeniyleDisarida(u.sayi, adlar?.[0] ?? null, adlar?.[1] ?? null),
  TABAKA_BIRLESTIRILDI: (u, _a, _b, _c, m) => birlestirmeMetni(u, m) ?? m.uyari.birlestirmeCoktu,
  TABAKALAMA_KAPALI: (_u, _adlar, _ayrinti, baglam, m) => tabakalamaKapaliMetni(baglam?.tabakaSutunlari, m),
  OLCUT_YOK: (_u, _adlar, _ayrinti, baglam, m) =>
    m.uyari.olcutYok(
      !baglam
        ? 'baglamsiz'
        : baglam.tabakaSutunlari.length > 0 && baglam.tabakalamaEtkin !== false
          ? 'orantili'
          : 'rastgele',
    ),
  RANK_DUSUK: (_u, _a, _b, _c, m) => m.uyari.rankDusuk,
  SONLU_OLMAYAN_ISTATISTIK: (u, _a, _b, _c, m) => m.uyari.sonluOlmayanIstatistik(u.degisken),
  KULLANILMAYAN_SUTUN_UYARILARI: (u, _a, _b, _c, m) =>
    m.uyari.kullanilmayanSutunUyarilari(u.sutun_sayisi, u.uyari_sayisi),
  KAPALI_SUTUN_ATLANDI: (u, _a, _b, _c, m) => m.uyari.kapaliSutunAtlandi(u.sutun),
};

/**
 * Uyarının düz metni; `adlar` iki grubun adıdır (yalnız grup anan uyarılar kullanır),
 * `ayrinti` sayı olmayan değerlerin sayısı ve örneğidir (yalnız `SAYI_OLMAYAN_DEGER`), `m`
 * arayüzün metin kümesi (verilmezse Türkçe).
 */
export function uyariMetni(
  u: Uyari,
  adlar?: [string, string],
  ayrinti?: SayiOlmayanAyrinti,
  baglam?: UyariBaglami,
  m: Metinler = tr,
): string {
  const bicim = UYARI_METINLERI[u.kod] as (
    u: Uyari,
    adlar: [string, string] | undefined,
    ayrinti: SayiOlmayanAyrinti | undefined,
    baglam: UyariBaglami | undefined,
    m: Metinler,
  ) => string;
  return bicim(u, adlar, ayrinti, baglam, m);
}
