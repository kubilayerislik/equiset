// Bütün hata ve uyarı metinleri (tasarım §8, yerleşim B). Arayüzde sabit metinle hata yazılmaz.
// Metinler sorunu ve kullanıcının yapacağı şeyi söyler; istatistik terimi içermez.
import type { HataAlanlari } from './tipler/cekirdek/HataAlanlari';
import type { HataKodu } from './tipler/cekirdek/HataKodu';
import type { MissingMethod } from './tipler/cekirdek/MissingMethod';
import type { TabakaEtiketi } from './tipler/cekirdek/TabakaEtiketi';
import type { Uyari } from './tipler/cekirdek/Uyari';
import { duzeyAdi, KUCUKLER, tabakaEtiketiAdi, tabakaEtiketiEsit } from './model/duzey.ts';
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

const HUCRE_SINIRI = "Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin.";
const DENGE_BULUNAMADI = 'Yeterince dengeli gruplar bulunamadı.';

export const HATA_METINLERI: Record<HataKodu | WebKodu, string> = {
  // Çekirdek kodları
  OKUNAMADI: 'Dosya okunamadı. Dosyanın açılabilen bir Excel dosyası olduğunu denetleyip yeniden seçin.',
  BOS_DOSYA: 'Dosya boş. İçinde veri olan bir dosya seçin.',
  YAZILAMADI: 'Sonuç dosyası oluşturulamadı. Yeniden deneyin; sorun sürerse sayfayı yenileyin.',
  SAYFA_YOK: 'Seçilen sayfa dosyada bulunamadı. Dosyayı yeniden seçip sayfayı listeden seçin.',
  BASLIK_SATIRI_GECERSIZ:
    'Başlık satırı olarak seçilen satır sayfadaki verinin dışında kalıyor. Başlıkların bulunduğu satırı seçin.',
  SUTUN_YAPILANDIRMASI_UYUMSUZ:
    'Dosyadaki sütunlar ayarlarla uyuşmuyor; dosya ayarlar yapıldıktan sonra değişmiş olabilir. Dosyayı yeniden seçip ayarları denetleyin.',
  BIRDEN_FAZLA_KIMLIK: 'Birden fazla sütun kimlik olarak seçilmiş. Yalnızca bir sütunu kimlik olarak bırakın.',
  GRUP_BUYUKLUGU_ASIMI: 'İki grubun toplamı gruplara alınabilecek kişi sayısını aşıyor. Grup büyüklüklerini azaltın.',
  GRUP_COK_KUCUK: 'Her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın.',
  AZAMI_CEKIM_ASILDI: `${DENGE_BULUNAMADI} Denge hassasiyetini “0,05” yapın ya da dengelenecek bilgi sayısını azaltın.`,
  KABUL_YOK: `${DENGE_BULUNAMADI} Denge hassasiyetini “0,05” yapıp yeniden deneyin.`,
  GECERSIZ_YAPILANDIRMA: 'Ayarlardan biri geçersiz. Başlangıç sayısını ve diğer ayarları denetleyin.',
  ONDALIK_AYIRICI_CELISKI:
    'Bir sütunda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.',
  ONDALIK_AYIRICI_BELIRSIZ:
    'Bir sütundaki sayılarda ondalık ayırıcının nokta mı virgül mü olduğu anlaşılamadı. Sütunun ayarından birini seçin.',
  DEGISKEN_SAYISI_COK_FAZLA:
    'Dengelenecek bilgi sayısı çok fazla. Bazı bilgileri kapatın ya da çok seçenekli sütunlarda az kişili seçenekleri birleştirin.',
  MATRIS_COK_BUYUK: 'Veri bu araç için çok büyük. Kişi sayısını ya da dengelenecek bilgi sayısını azaltın.',
  HUCRE_COK_UZUN: `Bir hücre ${HUCRE_SINIRI}`,
  BICIM_SURUMU_YENI:
    "Bu sonuç dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın.",
  PARAMETRELER_OKUNAMADI: 'Bu Excel dosyasında Equiset ayarları bulunamadı.',
  SABLON_SURUMU_YENI:
    "Bu ayar dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın.",
  SABLON_OKUNAMADI: 'Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı.',
  // Taslak (Görev 6; kesin metni proje sahibi verir, Görev 12). Sütun adlı biçim `ozelMetin`'de;
  // metin çekirdeğin `Metinler::hata::esik_ulasilamaz` taslağıyla aynıdır.
  ESIK_ULASILAMAZ:
    'Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgide çok az kişide bulunan bir değer (örneğin boş hücreler) iki gruba eşit bölünemiyor. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın.',
  IC_HATA: 'Beklenmeyen bir iç hata oluştu. Sayfayı yenileyip yeniden deneyin; sorun sürerse alttaki kodla bildirin.',
  GECERSIZ_DURUM: 'Gruplar oluşturulurken bir sorun çıktı. Gruplar oluşturmayı yeniden başlatın.',
  // Web kodları
  WORKER_ACILAMADI: 'Hesap motoru başlatılamadı. Sayfayı yenileyin; sorun sürerse tarayıcınızı güncelleyin.',
  WORKER_HATASI: 'Hesap motoru beklenmedik biçimde durdu. Sayfayı yenileyip yeniden deneyin.',
  BASLATMA_ZAMAN_ASIMI: 'Hesap motoru zamanında başlamadı. Sayfayı yenileyin.',
  ISTEMCI_KAPALI: 'Hesap motoru kapalı. Sayfayı yenileyin.',
  ILETI_GONDERILEMEDI: 'Dosya hesap motoruna gönderilemedi. Dosyayı yeniden seçin.',
  IS_SURUYOR: 'Gruplar zaten oluşturuluyor. Bitmesini bekleyin ya da iptal edin.',
  IPTAL_EDILDI: 'İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz.',
  /** Dosya ekranında okuma iptali (atama iptali `IPTAL_EDILDI`, tasarım §5.4). */
  OKUMA_IPTAL_EDILDI: 'İptal edildi.',
  ANALIZ_YOK: 'Dosyanın bilgileri hesap motorunda bulunamadı. Dosyayı yeniden seçin.',
  WASM_BASLATILAMADI:
    'Hesaplama modülü bu tarayıcıda başlatılamadı. Tarayıcınızı güncelleyip sayfayı yeniden açın.',
  BILINMEYEN: 'Beklenmeyen bir hata oluştu. Sayfayı yenileyip yeniden deneyin.',
};

const sayi = (n: number | string) => Number(n).toLocaleString('tr-TR');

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
function ozelMetin(kod: string, a: HataAlanlari): string | undefined {
  switch (kod) {
    case 'HUCRE_COK_UZUN': {
      if (a.satir === null) return undefined;
      return a.sutun !== null
        ? `${a.satir}. satırın ${a.sutun} sütunundaki hücre ${HUCRE_SINIRI}`
        : `${a.satir}. satırdaki bir hücre ${HUCRE_SINIRI}`;
    }
    case 'ONDALIK_AYIRICI_CELISKI':
      if (a.sutun === null) return undefined;
      // Tasarım §5.2: Devam nedeniyle ("… bu bilgiyi kapatın ya da dosyayı düzeltin.") aynı öneri.
      return `“${a.sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.`;
    case 'ONDALIK_AYIRICI_BELIRSIZ':
      if (a.sutun === null) return undefined;
      return `“${a.sutun}” sütunundaki sayıların nasıl okunacağı belirsiz; Bilgiler ekranında bu sütun için bir seçim yapın.`;
    case 'GRUP_COK_KUCUK':
      if (a.n_t === null || a.n_c === null) return undefined;
      return `Gruplar ${sayi(a.n_t)} ve ${sayi(a.n_c)} kişi olarak ayarlanmış; her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın.`;
    case 'ESIK_ULASILAMAZ':
      // Taslak (Görev 6; kesin metin Görev 12): çekirdeğin `Metinler::hata::esik_ulasilamaz`'ı.
      if (a.sutun === null) return undefined;
      return `“${a.sutun}” bilgisi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgide çok az kişide bulunan bir değer (örneğin boş hücreler) iki gruba eşit bölünemiyor. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın.`;
    case 'GRUP_BUYUKLUGU_ASIMI': {
      if (a.n_t === null || a.n_c === null || a.n === null) return undefined;
      const toplam = a.n_t + a.n_c;
      return `Gruplar ${sayi(a.n_t)} ve ${sayi(a.n_c)} kişi olarak ayarlanmış; toplam ${sayi(toplam)} kişi, gruplara alınabilecek ${sayi(a.n)} kişiyi aşıyor. Grup büyüklüklerini azaltın.`;
    }
    default:
      return undefined;
  }
}

/**
 * İstemciden ya da çekirdekten gelen yakalanmış değeri hata nesnesine çevirir: çekirdeğin
 * yapılı hatası (alanlar, iki dilde ayrıntı) olduğu gibi kalır; başka tipli hata
 * `{ kod, ayrinti }` olur; `kod` taşımayan her değer (ör. beklenmeyen bir `Error`) `BILINMEYEN` olur.
 */
export function hataNesnesi(h: unknown): WasmIstemciHatasi {
  if (h && typeof h === 'object' && 'kod' in h) {
    const { kod, ayrinti, alanlar } = h as { kod: unknown; ayrinti?: unknown; alanlar?: unknown };
    if (alanlar && typeof alanlar === 'object' && ayrinti && typeof ayrinti === 'object') {
      const { tr, en } = ayrinti as { tr?: unknown; en?: unknown };
      return {
        kod: String(kod) as HataKodu,
        alanlar: alanlar as HataAlanlari,
        ayrinti: { tr: String(tr ?? ''), en: String(en ?? '') },
      } satisfies CekirdekHatasi;
    }
    return { kod: String(kod), ayrinti: String(ayrinti ?? '') };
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
 * Yerleşim B için hata gösterimi: Türkçe cümle, gri kod ve (varsa) gri "Ayrıntı" olarak
 * gösterilecek teknik ayrıntı (ör. `SABLON_OKUNAMADI`'nın serde iletisi). Çekirdeğin hatasında
 * cümle alanlardan kurulur ve ayrıntı `dil`e göre seçilir (spec §6); web tarafının hatasında
 * tek ayrıntı vardır. Cümleler henüz yalnızca Türkçedir (İngilizceleri plan Görev 9'da).
 */
export function hataGosterimi(h: WasmIstemciHatasi, dil: keyof HataAyrintisi = 'tr'): HataGosterimi {
  const { kod } = h;
  const metinler: Record<string, string> = HATA_METINLERI;
  const cekirdek = cekirdekHatasiMi(h);
  const ozel = cekirdek ? ozelMetin(kod, h.alanlar) : undefined;
  const ayrinti = cekirdek ? h.ayrinti[dil] : h.ayrinti;
  const metin = ozel ?? metinler[kod] ?? HATA_METINLERI.BILINMEYEN;
  // Özel biçim alanları zaten cümleye çevirdiyse ayrıntı ayrıca gösterilmez.
  const teknik = ozel !== undefined || TEKNIGI_GIZLI.has(kod) || !ayrinti ? null : ayrinti;
  return { metin, kod, teknik };
}

const tirnak = (s: string) => `“${s}”`;
const kisalt = (s: string, n = 30) => {
  const k = Array.from(s);
  return k.length > n ? `${k.slice(0, n).join('')}…` : s;
};

/** En çok `sinir` öğe; kalanlar "ve N satır daha" ile özetlenir. */
function satirListesi(satirlar: number[], sinir = 10): string {
  const ilk = satirlar.slice(0, sinir).join(', ');
  const kalan = satirlar.length - sinir;
  return kalan > 0 ? `${ilk} ve ${sayi(kalan)} satır daha` : ilk;
}

/** "“a”, “b” ve “c”" */
export function veListesi(ogeler: string[]): string {
  const t = ogeler.map(tirnak);
  return t.length <= 1 ? (t[0] ?? '') : `${t.slice(0, -1).join(', ')} ve ${t[t.length - 1]}`;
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
export function tabakalamaKapaliMetni(bilgiler: string[] = []): string {
  const coklu = bilgiler.length > 1;
  const bas =
    bilgiler.length === 0
      ? 'Orantılı dağıtım yapılamadı'
      : `${veListesi(bilgiler)} ${coklu ? 'bilgilerine' : 'bilgisine'} göre orantılı dağıtım yapılamadı`;
  const bunlar = coklu ? 'Bu bilgiler' : 'Bu bilgi';
  return `${bas}: bazı seçenekler çok az kişide olduğu için gruplar ${coklu ? 'bu bilgilere' : 'bu bilgiye'} göre bölünemedi. ${bunlar} yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.`;
}

/** Bilgiler ekranında herkeste aynı değer olan sütunun anahtarının yanındaki metin. */
export const SABIT_SUTUN_ACIKLAMASI = "Herkeste aynı değer.";

/** Bilgiler ekranında hiç değeri olmayan sütunun anahtarının yanındaki metin. */
export const BOS_SUTUN_ACIKLAMASI = "Hiç değer yok; dengelemeye katılamaz.";

/**
 * Bilgiler ekranında kapalı (dengelenmeyen) sayı sütununda ondalık ayırıcı çelişkisi: Devam'ı
 * kilitlemez; ayırıcı seçilirse sütun APA tablosuna girer (tasarım §7.1).
 */
export const kapaliCeliskiMetni = (sutun: string) =>
  `“${sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor. Bu bilgi dengelenmiyor; APA tablosunda yer alması için ondalık ayırıcıyı seçin. Seçime uymayan sayılar boş sayılır.`;

/** Sonuç ekranında herkeste aynı değer olan bilginin durum etiketi (seçili kalmışsa). */
export const HERKESTE_AYNI_ETIKETI = "— Herkeste aynı";

/** Dosya ekranındaki örnek kart (v0.3.0, proje sahibi 14 Aralık 2026): yalnız dosya seçilmeden görünür. */
export const ORNEK_METINLERI = {
  baslik: 'Dosyanız şöyle görünmeli',
  devami: '…',
  kurallar: ['İlk satırda başlıklar', 'Her satırda bir kişi', 'Her sütunda bir bilgi'],
  indir: 'Örnek dosyayı indir',
  dosyaAdi: 'equiset-ornek.xlsx',
} as const;

/** Sonuç ekranındaki APA tablosu (v0.3.0 tasarım §5.5): düğme, dil seçenekleri ve kopyalama iletileri. */
export const APA_METINLERI = {
  dilGrubu: 'Tablo dili ve ondalık ayırıcı',
  trVirgul: 'Türkçe, virgül',
  trNokta: 'Türkçe, nokta',
  en: 'English',
  kopyala: 'Tabloyu kopyala',
  kopyalandi: 'Tablo kopyalandı.',
  /** Pano ve `execCommand` başarısızsa; tablo seçili kalır. */
  secildi: (kisayol: string) => `Tablo seçildi; ${kisayol} ile kopyalayın.`,
} as const;

/**
 * Denge grafiği (v0.3.0 tasarım §6): başlık cümlesi, yönerge, şerit, eksen ve yön yazıları.
 * Grafik aynalıdır (Görev 27): SMD deney − kontrol; pozitif fark solda (deney), negatif sağda (kontrol).
 * Satırın ekran okuyucu metni `metinler-v031.ts`'te (`GRAFIK_OKUNAN`).
 */
export const GRAFIK_METINLERI = {
  hepsiYakin: 'Bütün bilgilerde iki grup birbirine çok yakın.',
  disinda: (ogeler: string) => `${ogeler} dışında bütün bilgilerde iki grup birbirine çok yakın.`,
  cokFark: (k: number) => `${k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.`,
  karsilastirmaYok: 'Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok.',
  /** Üç ya da daha fazla farklı seçenek: "Eğitim (3 seçenek)". */
  secenekSayisi: (n: number) => `${n} seçenek`,
  eksik: 'eksik',
  yonerge:
    'Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark.',
  serit: 'ihmal edilebilir fark (±0,1)',
  eksenAdi: 'Standartlaştırılmış ortalama farkı',
  yon: (grup: string) => `${grup} grubunda daha fazla`,
  fark: 'Fark',
  tabloBaglantisi: 'Aynı bilgiler aşağıdaki tabloda',
  grafikAdi: 'Denge grafiği',
} as const;

/** Bilgi adsız `TABAKALAMA_KAPALI` metni. */
export const TABAKALAMA_KAPALI_METNI = tabakalamaKapaliMetni();

/**
 * Tabakalama tek tabakaya çöktüğünde (hedef "Tüm katılımcılar") birleştirme uyarısının metni.
 * `TABAKALAMA_KAPALI` ile aynı uyarı listesinde yan yana çıktığı için aynı cümle yinelenmez;
 * yalnız orantılı dağıtılamadığını ve nedenini söyler.
 */
const BIRLESTIRME_COKTU = 'Seçeneklerde gruplara bölünecek kadar kişi olmadığı için bu bilgi orantılı dağıtılamadı.';

/**
 * `TABAKA_BIRLESTIRILDI` için düz cümle ("tabaka" kelimesi geçmez); Sonuç ekranı ve uyarı
 * listesi aynı cümleyi kullanır. Metin etiketlerin yapısından kurulur (spec §4.3), çekirdeğin
 * metni ayrıştırılmaz. Hedef `kucuk`: az kişili seçenekler kendi aralarında birleşti. Hedef
 * `kucuk_arti` (X): az kişili seçenekler X'e katıldı; çekirdek X'i `ozgun`'un sonuna da yazar,
 * ama X'te az kişi olduğu söylenmez. Başka hedef (çökmede `tum`) → `null`.
 */
export function birlestirmeMetni(u: { ozgun: TabakaEtiketi[]; hedef: TabakaEtiketi }): string | null {
  let kucukler = u.ozgun;
  let ortak: string | null = null;
  const hedef = u.hedef;
  if (typeof hedef === 'object' && 'kucuk_arti' in hedef) {
    const katilinan: TabakaEtiketi = { degerler: hedef.kucuk_arti };
    ortak = tabakaEtiketiAdi(katilinan);
    let i = kucukler.length - 1;
    while (i >= 0 && !tabakaEtiketiEsit(kucukler[i]!, katilinan)) i--;
    if (i >= 0) kucukler = [...kucukler.slice(0, i), ...kucukler.slice(i + 1)];
  } else if (hedef !== 'kucuk') {
    return null;
  }
  if (kucukler.length === 0) return null;
  const tek = kucukler.length === 1;
  const neden = `${veListesi(kucukler.map(tabakaEtiketiAdi))} ${tek ? 'seçeneğinde' : 'seçeneklerinde'} az kişi olduğu için`;
  if (ortak !== null) return `${neden} ${tirnak(ortak)} ile birlikte orantılı dağıtıldı.`;
  const ad = tirnak(KUCUKLER);
  return tek
    ? `${neden} bu seçenek ${ad} adıyla ayrı olarak orantılı dağıtıldı.`
    : `${neden} bu seçenekler ${ad} adıyla birlikte orantılı dağıtıldı.`;
}

function liste(ogeler: string[], sinir = 10): string {
  const ilk = ogeler.slice(0, sinir).map(tirnak).join(', ');
  const kalan = ogeler.length - sinir;
  return kalan > 0 ? `${ilk} ve ${sayi(kalan)} tane daha` : ilk;
}

/**
 * Okuma sırasında bilinen sayı olmayan değerler (`ColumnSchema`); satır listesi yerine geçer.
 * `eksik` o anki eksik veri yöntemidir (Görev 33): "Gruplara alma"da cümleye ek gelir.
 */
export type SayiOlmayanAyrinti = { sayi: number; ornek: string; tekDeger: boolean; eksik: MissingMethod };

type UyariBicimi<K extends Uyari['kod']> = (
  u: Extract<Uyari, { kod: K }>,
  adlar?: [string, string],
  ayrinti?: SayiOlmayanAyrinti,
  baglam?: UyariBaglami,
) => string;

export const UYARI_METINLERI: { [K in Uyari['kod']]: UyariBicimi<K> } = {
  YINELENEN_KIMLIK: (u) => {
    const ornekler = u.degerler
      .slice(0, 5)
      .map((d) => `${tirnak(d.deger)} (satır ${satirListesi(d.satirlar)})`)
      .join(', ');
    const kalan = u.degerler.length > 5 ? ` ve ${sayi(u.degerler.length - 5)} değer daha` : '';
    return `${tirnak(u.sutun)} sütununda aynı kimlik birden çok kez geçiyor: ${ornekler}${kalan}. Kimlikleri düzeltip dosyayı yeniden seçin.`;
  },
  SABIT_SUTUN: (u) => `${tirnak(u.sutun)} sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz.`,
  BOS_SUTUN: (u) => `${tirnak(u.sutun)} sütununda hiç değer yok.`,
  COK_DUZEYLI: (u) =>
    `${tirnak(u.sutun)} sütununda ${sayi(u.duzey_sayisi)} farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirin ya da bu bilgiyi kapalı bırakın.`,
  NADIR_DUZEY: (u) =>
    `${tirnak(u.sutun)} sütununda çok az kişide görülen seçenekler var: ${liste(u.duzeyler.map(duzeyAdi))}. Bunları birleştirmeyi düşünün.`,
  BIRLESIK_HUCRE: (u) =>
    `Dosyada ${u.bolge_sayisi === 1 ? 'bir' : sayi(u.bolge_sayisi)} birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.`,
  HATALI_HUCRE: (u) =>
    `${tirnak(u.sutun)} sütununda Excel hata değeri içeren hücreler eksik sayıldı (satır ${satirListesi(u.satirlar)}).`,
  BOS_SATIR: (u) => `${sayi(u.sayi)} boş satır atlandı.`,
  YINELENEN_BASLIK: (u) =>
    `${tirnak(u.baslik)} başlığı birden çok sütunda geçiyor; bu sütuna ${tirnak(u.yeni_ad)} adı verildi.`,
  HATALI_BASLIK: (u) => `${u.sutun}. sütunun başlığı okunamadı; ${tirnak(u.yeni_ad)} adı verildi.`,
  // `ayrinti` (okuma sırasında bilinen sayı, örnek) varsa tasarım §5.2 cümlesi; yoksa satır listesi.
  SAYI_OLMAYAN_DEGER: (u, _adlar, ayrinti) => {
    if (!ayrinti) {
      return `${tirnak(u.sutun)} sütununda sayı olmayan değerler eksik sayıldı (satır ${satirListesi(u.satirlar)}).`;
    }
    const ne = ayrinti.tekDeger
      ? `${tirnak(kisalt(ayrinti.ornek))} yazıyor`
      : `sayı olmayan bir değer yazıyor (örneğin ${tirnak(kisalt(ayrinti.ornek))})`;
    const disarida =
      ayrinti.eksik === 'exclude_rows'
        ? ' Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak.'
        : '';
    return `${sayi(ayrinti.sayi)} kişide ${tirnak(u.sutun)} yerine ${ne}. Bu kişilerin ${tirnak(u.sutun)} bilgisi boş sayılacak.${disarida}`;
  },
  EKSIK_NEDENIYLE_DISARIDA: (u, adlar) =>
    adlar
      ? `${sayi(u.sayi)} kişinin bazı bilgileri eksik olduğu için ${tirnak(adlar[0])} ya da ${tirnak(adlar[1])} grubuna alınmadı.`
      : `${sayi(u.sayi)} kişinin bazı bilgileri eksik olduğu için gruplara alınmadı.`,
  TABAKA_BIRLESTIRILDI: (u) => birlestirmeMetni(u) ?? BIRLESTIRME_COKTU,
  TABAKALAMA_KAPALI: (_u, _adlar, _ayrinti, baglam) => tabakalamaKapaliMetni(baglam?.tabakaSutunlari),
  OLCUT_YOK: (_u, _adlar, _ayrinti, baglam) => {
    const ilk = !baglam
      ? 'Dengelenecek ek bir bilgi kalmadığı için gruplar ek bir denge araması yapılmadan oluşturuldu.'
      : baglam.tabakaSutunlari.length > 0 && baglam.tabakalamaEtkin !== false
        ? 'Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre orantılı dağıtıldı; geri kalanı rastgele belirlendi.'
        : 'Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu.';
    return `${ilk} Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.`;
  },
  RANK_DUSUK: () =>
    'Seçtiğiniz bilgilerden bazıları birbirini tekrarlıyor: biri bilinince diğeri de biliniyor. Bunlar dengelemeye bir kez katıldı; bu sonucu etkilemez. İsterseniz tekrarlayan bilgilerden birini kapatabilirsiniz.',
  SONLU_OLMAYAN_ISTATISTIK: (u) => `${tirnak(u.degisken)} için bir istatistik hesaplanamadı ve “—” gösterildi.`,
  KULLANILMAYAN_SUTUN_UYARILARI: (u) =>
    `Kullanılmayan ${sayi(u.sutun_sayisi)} sütunda ${sayi(u.uyari_sayisi)} okuma uyarısı var.`,
  KAPALI_SUTUN_ATLANDI: (u) =>
    `${tirnak(u.sutun)} sütununun ondalık ayırıcısı belirlenemediği için bu sütun APA tablosuna alınmadı. Bilgiler adımında ayırıcıyı seçerseniz tabloya girer.`,
};

/**
 * Uyarının düz Türkçe metni; `adlar` iki grubun adıdır (yalnız grup anan uyarılar kullanır),
 * `ayrinti` sayı olmayan değerlerin sayısı ve örneğidir (yalnız `SAYI_OLMAYAN_DEGER`).
 */
export function uyariMetni(
  u: Uyari,
  adlar?: [string, string],
  ayrinti?: SayiOlmayanAyrinti,
  baglam?: UyariBaglami,
): string {
  const bicim = UYARI_METINLERI[u.kod] as (
    u: Uyari,
    adlar?: [string, string],
    ayrinti?: SayiOlmayanAyrinti,
    baglam?: UyariBaglami,
  ) => string;
  return bicim(u, adlar, ayrinti, baglam);
}
