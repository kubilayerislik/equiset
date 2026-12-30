// Hata ve uyarı metinlerinin kurulumu (tasarım §8, yerleşim B). Metinlerin kendisi metin
// kümesindedir (`metin/tr.ts`, `metin/en.ts`: `hata`, `uyari`); burada yalnızca hangi metnin hangi
// alanlarla kurulacağı vardır. Metin kümesi verilmezse Türkçe.
import type { AcceptanceProb } from './tipler/cekirdek/AcceptanceProb';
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
  alanlariTamamla,
  bosAlanlar,
  cekirdekHatasiMi,
  type CekirdekHatasi,
  type HataAyrintisi,
  type ISTEMCI_HATA_KODLARI,
  type WasmIstemciHatasi,
} from './wasm-istemci-cekirdek.ts';

export { bosAlanlar };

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

/**
 * Kodun sınıfı (spec §7). Ölçüt (proje sahibi, 24 Aralık 2026): kullanıcının kendi dosyası ya da
 * seçimiyle düzeltebileceği her durum yönlendirmedir (kod gösterilmez); düzeltemeyeceği ya da hiç
 * ulaşamayacağı durumlar hatadır (kutu "Hata kodu: …" gösterir).
 */
export type HataSinifi = 'hata' | 'yonlendirme';

/**
 * Hatanın alanlarda olmayan bağlamı (arayüzün bildiği): `hassasiyet` hatayı üreten çalışmanın denge
 * hassasiyeti (`AZAMI_CEKIM_ASILDI`; Görev 12b). Verilmezse bilinmiyor sayılır.
 */
export type HataBaglami = { hassasiyet?: AcceptanceProb };

/** Bir kodun tablo satırı: sınıfı ve iletisi (arayüzün metin kümesi ve çekirdeğin alanlarıyla). */
export type HataTablosuSatiri = {
  tur: HataSinifi;
  metin: (m: Metinler, a: HataAlanlari, b?: HataBaglami) => string;
};

/** Alanı gerektirmeyen ileti: kodun genel metni. */
const genel =
  (kod: HataKodu | WebKodu) =>
  (m: Metinler): string =>
    m.hata.metinler[kod];

/**
 * Alanlardan (sayı, ad) biçimlenen ileti (spec §6); ayrıntı metni ayrıştırılmaz. Gereken alan
 * yoksa (`null` ya da eksik) genel metin kullanılır.
 */
const alanli =
  (kod: HataKodu | WebKodu, f: (m: Metinler, a: HataAlanlari) => string | undefined) =>
  (m: Metinler, a: HataAlanlari): string =>
    f(m, a) ?? m.hata.metinler[kod];

const hata = (kod: HataKodu | WebKodu): HataTablosuSatiri => ({ tur: 'hata', metin: genel(kod) });
const yonlendirme = (kod: HataKodu | WebKodu): HataTablosuSatiri => ({ tur: 'yonlendirme', metin: genel(kod) });

/**
 * Bütün kodların tablosu (spec §7'nin gözden geçirilmiş listesi; Görev 9). Yeni kod eklenince tip
 * denetimi bu tabloyu ister; `hatalar.test.ts` sınıfları spec'teki listelerle karşılaştırır.
 */
export const HATA_TABLOSU: Record<HataKodu | WebKodu, HataTablosuSatiri> = {
  // Çekirdek kodları
  OKUNAMADI: yonlendirme('OKUNAMADI'),
  BOS_DOSYA: yonlendirme('BOS_DOSYA'),
  YAZILAMADI: hata('YAZILAMADI'),
  // Spec §4.5: sonuç dosyasında (denenen dolu) görevin iki dildeki varsayılan adı; katılımcı
  // dosyasında seçilen sayfa (genel metin).
  SAYFA_YOK: {
    tur: 'hata',
    metin: alanli('SAYFA_YOK', (m, a) =>
      a.denenen?.length ? m.hata.sayfaYok(a.denenen[0]!, a.denenen[1] ?? null) : undefined,
    ),
  },
  BASLIK_SATIRI_GECERSIZ: yonlendirme('BASLIK_SATIRI_GECERSIZ'),
  SUTUN_YAPILANDIRMASI_UYUMSUZ: hata('SUTUN_YAPILANDIRMASI_UYUMSUZ'),
  BIRDEN_FAZLA_KIMLIK: hata('BIRDEN_FAZLA_KIMLIK'),
  GRUP_BUYUKLUGU_ASIMI: {
    tur: 'yonlendirme',
    metin: alanli('GRUP_BUYUKLUGU_ASIMI', (m, a) =>
      a.n_t == null || a.n_c == null || a.n == null
        ? undefined
        : m.hata.grupBuyukluguAsimi(a.n_t, a.n_c, a.n_t + a.n_c, a.n),
    ),
  },
  GRUP_COK_KUCUK: {
    tur: 'yonlendirme',
    metin: alanli('GRUP_COK_KUCUK', (m, a) =>
      a.n_t == null || a.n_c == null ? undefined : m.hata.grupCokKucuk(a.n_t, a.n_c),
    ),
  },
  // Görev 12b (proje sahibi, 27 Aralık 2026): çalışmanın hassasiyeti zaten 0,05 ise "0,05 yapın"
  // önerisiz biçim; öteki hassasiyetlerde (ya da bilinmiyorsa) genel metin.
  AZAMI_CEKIM_ASILDI: {
    tur: 'yonlendirme',
    metin: (m, _a, b) =>
      b?.hassasiyet === '0.05' ? m.hata.azamiCekim05 : m.hata.metinler.AZAMI_CEKIM_ASILDI,
  },
  KABUL_YOK: hata('KABUL_YOK'),
  GECERSIZ_YAPILANDIRMA: hata('GECERSIZ_YAPILANDIRMA'),
  ONDALIK_AYIRICI_CELISKI: {
    tur: 'yonlendirme',
    metin: alanli('ONDALIK_AYIRICI_CELISKI', (m, a) => (a.sutun == null ? undefined : m.hata.ondalikCeliski(a.sutun))),
  },
  ONDALIK_AYIRICI_BELIRSIZ: {
    tur: 'yonlendirme',
    metin: alanli('ONDALIK_AYIRICI_BELIRSIZ', (m, a) =>
      a.sutun == null ? undefined : m.hata.ondalikBelirsiz(a.sutun),
    ),
  },
  DEGISKEN_SAYISI_COK_FAZLA: yonlendirme('DEGISKEN_SAYISI_COK_FAZLA'),
  MATRIS_COK_BUYUK: yonlendirme('MATRIS_COK_BUYUK'),
  HUCRE_COK_UZUN: {
    tur: 'yonlendirme',
    metin: alanli('HUCRE_COK_UZUN', (m, a) => {
      if (a.satir == null) return undefined;
      return a.sutun != null ? m.hata.hucreSatirSutun(a.satir, a.sutun) : m.hata.hucreSatir(a.satir);
    }),
  },
  BICIM_SURUMU_YENI: hata('BICIM_SURUMU_YENI'),
  PARAMETRELER_OKUNAMADI: hata('PARAMETRELER_OKUNAMADI'),
  // Proje sahibi, 25 Aralık 2026 (spec §4.2): sayfaların adı ve birini silme önerisi.
  PARAMETRELER_BIRDEN_COK: {
    tur: 'yonlendirme',
    metin: alanli('PARAMETRELER_BIRDEN_COK', (m, a) =>
      a.sayfalar?.length ? m.hata.parametrelerBirdenCok(veListesi(a.sayfalar, m)) : undefined,
    ),
  },
  SABLON_SURUMU_YENI: yonlendirme('SABLON_SURUMU_YENI'),
  SABLON_OKUNAMADI: yonlendirme('SABLON_OKUNAMADI'),
  // K1 (proje sahibi, 27 Aralık 2026): ilk engelleyen göstergenin türüne göre R1 (eksik
  // göstergesi), R2 ("Eksik" seçeneği), R3a/R3b (başka bir seçenek; "0,05" önerisi yalnızca
  // `p05_yeter` doğruysa: çekirdek onu engelleyen bütün bilgiler için hesaplar). Sütun ya da
  // gösterge yoksa genel metin (R0). Görev 12b: engelleyen başka bilgiler (`diger_sutunlar`) de
  // varsa sonuna liste cümlesi eklenir.
  ESIK_ULASILAMAZ: {
    tur: 'yonlendirme',
    metin: alanli('ESIK_ULASILAMAZ', (m, a) => {
      const g = a.gosterge;
      if (a.sutun == null || g == null) return undefined;
      let ileti: string;
      const d = g === 'eksik' ? null : g.secenek;
      if (d === null) ileti = m.hata.esikEksik(a.sutun);
      else if (typeof d === 'object' && d.ozel === 'eksik') ileti = m.hata.esikEksikSecenek(a.sutun);
      else {
        const ad = duzeyAdi(d, m);
        ileti =
          a.p05_yeter === true ? m.hata.esikSecenekHassasiyet(a.sutun, ad) : m.hata.esikSecenek(a.sutun, ad);
      }
      const diger = a.diger_sutunlar ?? [];
      return diger.length > 0 ? `${ileti} ${m.hata.esikDiger(liste(diger, m))}` : ileti;
    }),
  },
  IC_HATA: hata('IC_HATA'),
  GECERSIZ_DURUM: hata('GECERSIZ_DURUM'),
  // Web kodları
  WORKER_ACILAMADI: hata('WORKER_ACILAMADI'),
  WORKER_HATASI: hata('WORKER_HATASI'),
  BASLATMA_ZAMAN_ASIMI: hata('BASLATMA_ZAMAN_ASIMI'),
  ISTEMCI_KAPALI: hata('ISTEMCI_KAPALI'),
  ILETI_GONDERILEMEDI: hata('ILETI_GONDERILEMEDI'),
  IS_SURUYOR: yonlendirme('IS_SURUYOR'),
  IPTAL_EDILDI: yonlendirme('IPTAL_EDILDI'),
  OKUMA_IPTAL_EDILDI: yonlendirme('OKUMA_IPTAL_EDILDI'),
  ANALIZ_YOK: hata('ANALIZ_YOK'),
  WASM_BASLATILAMADI: hata('WASM_BASLATILAMADI'),
  BILINMEYEN: hata('BILINMEYEN'),
};

const tabloSatiri = (kod: string): HataTablosuSatiri =>
  (HATA_TABLOSU as Record<string, HataTablosuSatiri | undefined>)[kod] ?? HATA_TABLOSU.BILINMEYEN;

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
        alanlar: alanlariTamamla(alanlar),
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

export type HataGosterimi = { metin: string; kod: string; sinif: HataSinifi; teknik: string | null };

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
 * Yerleşim B için hata gösterimi: `dil`deki cümle, kod, sınıf (spec §7; kod yalnızca hata
 * sınıfında gösterilir) ve (varsa) gri "Ayrıntı" olarak gösterilecek teknik ayrıntı (ör.
 * `SABLON_OKUNAMADI`'nın serde iletisi). Cümle `HATA_TABLOSU`'ndan kurulur: çekirdeğin hatasında
 * alanlardan, ayrıntı `dil`e göre seçilir (spec §6); web tarafının hatasında alan yoktur, ayrıntı
 * tektir ya da (web katmanı kendi kurduysa) `ayrintiEn` ile iki dildedir. Bilinmeyen kod
 * `BILINMEYEN`'in satırını alır, kendi kodunu korur. `baglam` alanlarda olmayan, arayüzün bildiği
 * bilgidir (çalışmanın hassasiyeti; Görev 12b).
 */
export function hataGosterimi(
  h: WasmIstemciHatasi,
  dil: keyof HataAyrintisi = 'tr',
  baglam: HataBaglami = {},
): HataGosterimi {
  const { kod } = h;
  const m = METINLER[dil];
  const satir = tabloSatiri(kod);
  const cekirdek = cekirdekHatasiMi(h);
  const metin = satir.metin(m, cekirdek ? alanlariTamamla(h.alanlar) : bosAlanlar(), baglam);
  const ayrinti = cekirdek ? h.ayrinti[dil] : dil === 'en' ? (h.ayrintiEn ?? h.ayrinti) : h.ayrinti;
  // Alanlar cümleye çevrildiyse (genel metinden ayrı bir cümle) ayrıntı ayrıca gösterilmez.
  const genelMetin = (m.hata.metinler as Record<string, string | undefined>)[kod];
  const alanlardan = genelMetin !== undefined && metin !== genelMetin;
  const teknik = (cekirdek && alanlardan) || TEKNIGI_GIZLI.has(kod) || !ayrinti ? null : ayrinti;
  return { metin, kod, sinif: satir.tur, teknik };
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
      .map((d) => m.uyari.kimlikOrnegi(d.deger, satirListesi(d.satirlar, m), d.satirlar.length))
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
  HATALI_HUCRE: (u, _a, _b, _c, m) => m.uyari.hataliHucre(u.sutun, satirListesi(u.satirlar, m), u.satirlar.length),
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
      : m.uyari.sayiOlmayanSatirlar(u.sutun, satirListesi(u.satirlar, m), u.satirlar.length),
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
  SONLU_OLMAYAN_ISTATISTIK: (u, _a, _b, _c, m) =>
    m.uyari.sonluOlmayanIstatistik(u.gosterge ? m.deger.gosterge(u.degisken) : u.degisken),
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
