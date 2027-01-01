// Uygulama durumu ve saf indirgeyici. Rastgelelik ve zaman eylem yüküyle gelir (`yeniTohum`,
// `sifirla`, `baslangicDurumu` tohumu çağırandan alır); `indirge` aynı girdiye aynı sonucu verir.
import type { AcceptanceProb } from "../tipler/cekirdek/AcceptanceProb.ts";
import type { Alfa } from "../tipler/cekirdek/Alfa.ts";
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { ApaTablosu } from "../tipler/cekirdek/ApaTablosu.ts";
import type { BalanceReport } from "../tipler/cekirdek/BalanceReport.ts";
import type { GrafikDegeri } from "../tipler/cekirdek/GrafikDegeri.ts";
import type { ColumnSchema } from "../tipler/cekirdek/ColumnSchema.ts";
import type { EslesenSutun } from "../tipler/cekirdek/EslesenSutun.ts";
import type { KalanKisi } from "../tipler/cekirdek/KalanKisi.ts";
import type { KriterOzeti } from "../tipler/cekirdek/KriterOzeti.ts";
import type { MissingMethod } from "../tipler/cekirdek/MissingMethod.ts";
import type { OndalikAyirici } from "../tipler/cekirdek/OndalikAyirici.ts";
import type { SablonEslesmesi } from "../tipler/cekirdek/SablonEslesmesi.ts";
import type { SheetSchema } from "../tipler/cekirdek/SheetSchema.ts";
import type { Tur } from "../tipler/cekirdek/Tur.ts";
import type { Uyari } from "../tipler/cekirdek/Uyari.ts";
import type { WasmIstemciHatasi } from "../wasm-istemci-cekirdek.ts";
import { duzeyAdi } from "./duzey.ts";
import { en } from "../metin/en.ts";
import type { Dil, Metinler } from "../metin/tipler.ts";
import { tr } from "../metin/tr.ts";
import { tohumDenetle } from "./tohum.ts";
import { COK_SECENEK_ESIGI, sabitSutunlar, type EksikSayisi } from "./sonuc.ts";
import { birlestirmeler, kalanIstegi, sablondanUygula, sutunTuru } from "./yapilandirma.ts";

export type Adim = 1 | 2 | 3 | 4 | 5;

/** Tekrar uyarısı; Gruplar ("Yeni sayı") ve Sonuç (ikinci atama) aynı metni gösterir. */
export const TEKRAR_UYARISI = tr.sonuc.tekrarUyarisi;

/** İndirilmemiş sonuç varken yeni dosyaya geçme sorusu (tasarım §5.5). */
export const YENI_DOSYA_SORUSU = tr.sonuc.yeniDosyaSorusu;

/** Bilgiler ekranında seçilebilen tür ("türü değiştir"). */
export type SecilenTur = Exclude<Tur, "kullanilamaz">;

/**
 * Bir sütunun ayarı (sayfanın her sütunu için bir kayıt, sayfa sırasıyla). Yapılandırmaya
 * eşlemesi `yapilandirma.ts`'tedir: `acik` → `dengelensin` (kimlik hariç), `tabaka` →
 * `esit_dagit` (açık seçenekte), tür → `sutunTuru`.
 */
export type BilgiAyari = {
  index: number;
  baslik: string;
  acik: boolean;
  /** Bilginin türü; kapatılınca korunur. Önerisi kullanılamaz olan sütunda `secenek` başlar. */
  tur: SecilenTur;
  /** Dosyanın önerdiği tür (şemadan); `kullanilamaz` ise sütun kapalıyken kullanılamaz yazılır. */
  onerilenTur: Tur;
  tabaka: boolean;
  ayirici: OndalikAyirici;
  digerBirlestir: boolean;
  /**
   * "Diğer" birleştirmesi kullanıcının seçimi mi: kullanıcı "Diğer" denetimine dokunduysa ya da
   * birleştirme şablondan geldiyse. Kapalı sütunda yalnızca bu durumda birleştirme yazılır.
   */
  digerKullanici: boolean;
  durum: "normal" | "yeni" | "gozden_gecir";
  onaylandi: boolean;
  /**
   * "APA tablosunda göster" kutusu (spec §13). Yalnızca kapalı, kimlik olmayan ve kullanılabilir
   * sütunda etkilidir (`apaKutusuVar`); açılıp kapanınca korunur. Kimlik benzeri sütunda kapalı
   * başlar; şablon ve sonuç dosyasından kaydedilen seçimle gelir.
   */
  apaGoster: boolean;
};

export type DosyaBilgisi = {
  ad: string;
  baytlar: ArrayBuffer;
  sayfa: string;
  baslikSatiri: number;
  sema: SheetSchema;
  girdiOzeti: string;
};

/** `metin`: şablonun JSON metni (yeni dosyada yeniden eşleştirmek için); `eslesme` dosya okunduysa. */
export type SablonBilgisi = { ad: string; metin: string; eslesme: SablonEslesmesi | null };

export type KimlikSorusu = {
  sablondaki: string;
  yeni: string;
  sablondakiIndex: number;
  yeniIndex: number;
};

export type Calisma =
  | { tur: "yok" }
  | { tur: "kurulum" }
  | { tur: "cekim"; cekim: number; enIyiM: number | null }
  | { tur: "bitti" }
  /** Kullanıcı iptal etti; Gruplar'da bildirim gösterilir. */
  | { tur: "iptal" }
  /**
   * Hata nesnesi (çekirdeğin yapılı hatası ya da web hatası) olduğu gibi taşınır; `hassasiyet`
   * hatayı üreten atamanın denge hassasiyetidir (`AZAMI_CEKIM_ASILDI`'nın biçimi; Görev 12b/12c).
   */
  | ({ tur: "hata"; hassasiyet: AcceptanceProb } & WasmIstemciHatasi);

/** Çekirdeğin ürettiği üç APA tablosu biçimi. */
export type ApaUcBicim = { tr_virgul: ApaTablosu; tr_nokta: ApaTablosu; en: ApaTablosu };

/**
 * Bir α'nın sonucu: APA tablosu modeli üç biçimde ve o α ile yazılmış sonuç dosyası, iki dilde
 * (aynı atama; varsayılan grup adları dile uyar). Gösterilen ve indirilen, o anki arayüz dilinin
 * tablosu ve dosyasıdır (spec §4.1, §12/4).
 */
export type AlfaSonucu = { apa: Record<Dil, ApaUcBicim>; xlsx: Record<Dil, Uint8Array> };

const VARSAYILAN_ALFA: Alfa = "0.05";

export type SonucBilgisi = {
  rapor: BalanceReport;
  uyarilar: Uyari[];
  kriter: KriterOzeti;
  /** Her α'nın APA tabloları ve dosyası; ekran, kopyalama ve indirme `alfa`'nınkini kullanır. */
  sonuclar: Record<Alfa, AlfaSonucu>;
  /**
   * Denge grafiğinin ve ayrıntılı tablonun değerleri (rapor satırlarıyla aynı sıra), iki dilin
   * biçiminde; Sonuç o anki dilinkini gösterir (Görev 15a).
   */
  grafik: Record<Dil, GrafikDegeri[]>;
  /**
   * Eksik bilgi yüzünden gruplara alınmayanların sütun başına sayısı (Görev 32; çekirdekten, WASM
   * sonucunun `eksik_sayilari` alanı). Yalnızca "gruplara alma" yönteminde dolar.
   */
  eksikSayilari: EksikSayisi[];
  /** Bu sonucu üreten yapılandırma (dosya adı tarihi, grup adları, hüküm). α'sı seçimi izlemez. */
  yapilandirma: AllocationConfig;
  /** Sonuç ekranında seçili α; atamayı etkilemez (v0.3.1 §6.1). */
  alfa: Alfa;
  /** Excel dosyası indirilen α'lar. */
  indirilenler: Alfa[];
};

export type Durum = {
  okunuyor: boolean;
  dosya: DosyaBilgisi | null;
  sablon: SablonBilgisi | null;
  /** Kimlik sütununun dizini; yoksa kişiler satır numarasıyla tanınır. */
  kimlik: number | null;
  /** Şablon ile dosya farklı kimlik önerdiyse yanıtlanana kadar açık. */
  kimlikSorusu: KimlikSorusu | null;
  bilgiler: BilgiAyari[];
  /** `elle`: kişi sayıları kullanıcıca değiştirildi; değilse yeni N'de ⌊N/2⌋ yeniden kurulur. */
  gruplar: { adlar: [string, string]; n_t: number; n_c: number; elle: boolean };
  gelismis: { p_a: AcceptanceProb; eksik: MissingMethod; tohum: string };
  kalan: KalanKisi | null;
  calisma: Calisma;
  /**
   * Son kullanılan α (v0.3.1 §4.2): şablondan gelir, Sonuç'taki seçimle değişir. Yeni atama onunla
   * başlar; Gruplar şablona onu yazar. Eldeki sonucun α'sı `sonuc.alfa`'dır (sonuçtan sonra
   * yüklenen şablon yalnızca bunu değiştirir).
   */
  sonAlfa: Alfa;
  sonuc: SonucBilgisi | null;
  /** Bu oturumda atanan girdi özetleri (yalnız bellekte). */
  oturumOzetleri: ReadonlySet<string>;
  tekrarUyarisi: boolean;
  /**
   * Arayüzün dili (`useDil`'den `dilDegisti` ile izlenir): yapılandırmanın `dil`i (sonuç dosyasının
   * dili, spec §4.1) ve varsayılan grup adlarının dili (§12/4).
   */
  dil: Dil;
};

type Grup = 0 | 1;

export type Eylem =
  | { tur: "dosyaOkunuyor" }
  | { tur: "dosyaOkunamadi" }
  | { tur: "dosyaOkundu"; dosya: DosyaBilgisi; eslesme?: SablonEslesmesi }
  | { tur: "sablonYuklendi"; ad: string; metin: string; eslesme: SablonEslesmesi | null }
  | { tur: "sablonKaldir" }
  | { tur: "bilgiAc"; index: number }
  | { tur: "bilgiKapa"; index: number }
  | { tur: "tumunuAcKapa" }
  | { tur: "turDegistir"; index: number; yeniTur: SecilenTur }
  | { tur: "tabakaDegistir"; index: number; tabaka: boolean }
  | { tur: "ayiriciSec"; index: number; ayirici: OndalikAyirici }
  | { tur: "digerDegistir"; index: number; birlestir: boolean }
  /** Kapalı satırdaki "APA tablosunda göster" kutusu (§13). */
  | { tur: "apaGosterDegistir"; index: number; goster: boolean }
  | { tur: "yeniOnayla"; index: number }
  | { tur: "kimlikSec"; index: number | null }
  | { tur: "grupAdi"; grup: Grup; ad: string }
  | { tur: "grupSayisi"; grup: Grup; sayi: number }
  | { tur: "esitBol" }
  | { tur: "hassasiyet"; p_a: AcceptanceProb }
  | { tur: "eksikYontemi"; eksik: MissingMethod }
  | { tur: "tohumYaz"; tohum: string }
  | { tur: "yeniTohum"; tohum: string }
  | { tur: "kalanGeldi"; kalan: KalanKisi }
  | { tur: "calismaBasladi" }
  | { tur: "calismaKurulumBitti" }
  | { tur: "calismaIlerleme"; cekim: number; enIyiM: number | null }
  | {
      tur: "calismaBitti";
      rapor: BalanceReport;
      uyarilar: Uyari[];
      kriter: KriterOzeti;
      sonuclar: Record<Alfa, AlfaSonucu>;
      grafik: Record<Dil, GrafikDegeri[]>;
      eksikSayilari: EksikSayisi[];
      yapilandirma: AllocationConfig;
    }
  | { tur: "calismaIptal" }
  /** `hassasiyet`: atamanın başlatıldığı yapılandırmanın `p_a`'sı (ekrandaki o anki değer değil). */
  | ({ tur: "calismaHata"; hassasiyet: AcceptanceProb } & WasmIstemciHatasi)
  /** Sonuç ekranında α seçimi; gruplar yeniden oluşturulmaz. */
  | { tur: "alfaSec"; alfa: Alfa }
  /** Seçili α'nın dosyası indirildi. */
  | { tur: "indirildi" }
  | { tur: "sifirla"; tohum: string }
  /** Arayüzün dili değişti; varsayılan grup adları yeni dile uyar (spec §12/4). */
  | { tur: "dilDegisti"; dil: Dil };

const DIL_METINLERI: Record<Dil, Metinler> = { tr, en };

/** Dilin varsayılan grup adları (çekirdekte `VARSAYILAN_ETIKETLER_TR` / `_EN`). */
export function varsayilanAdlar(dil: Dil): [string, string] {
  const g = DIL_METINLERI[dil].grup;
  return [g.varsayilanDeney, g.varsayilanKontrol];
}

/**
 * Adlar bir dilin varsayılan çiftine birebir (sırasıyla, boşluk ve büyük-küçük harf dahil) eşitse o
 * dil; değilse `null` (spec §12/4). Varsayılan çift arayüzün diline uyar, öteki adlar olduğu gibi
 * kalır.
 */
export function varsayilanCiftMi(ad: [string, string]): Dil | null {
  for (const dil of ["tr", "en"] as const) {
    const v = varsayilanAdlar(dil);
    if (ad[0] === v[0] && ad[1] === v[1]) return dil;
  }
  return null;
}

/** Varsayılan çift `dil`in çiftine döner; başka adlar olduğu gibi kalır. */
export function dileUyar(ad: [string, string], dil: Dil): [string, string] {
  const cift = varsayilanCiftMi(ad);
  return cift === null || cift === dil ? ad : varsayilanAdlar(dil);
}
const VARSAYILAN_P_A: AcceptanceProb = "0.01";
const VARSAYILAN_EKSIK: MissingMethod = "mean_indicator";

/** Atama sürüyor mu (kurulum ya da çekim); iptal edilen iş Worker'da durana kadar da sürer. */
export function calismaSuruyor(d: Durum): boolean {
  return d.calisma.tur === "kurulum" || d.calisma.tur === "cekim";
}

/** Seçili α'nın dosyası indirildi mi. */
export function seciliIndirildi(s: SonucBilgisi): boolean {
  return s.indirilenler.includes(s.alfa);
}

/**
 * İndirilmemiş bir sonuç var mı (seçili α'ya göre): sayfadan ayrılırken tarayıcı uyarısı, yeni
 * dosyaya geçerken uygulama içi onay (tasarım §5.5; v0.3.1 §6.1).
 */
export function indirilmemisSonucVar(d: Durum): boolean {
  return d.sonuc !== null && !seciliIndirildi(d.sonuc);
}

/**
 * Yeni dosyaya geçme onayının sorusu. Başka bir α'nın dosyası indirilmişse "Excel'i indirmediniz"
 * yanlış olur; soru indirilmeyen (seçili) α'yı söyler.
 */
export function yeniDosyaSorusu(d: Durum, m: Metinler = tr): string {
  const s = d.sonuc;
  return s && s.indirilenler.length > 0 ? m.sonuc.yeniDosyaSorusuAlfa(s.alfa) : m.sonuc.yeniDosyaSorusu;
}

/**
 * `tohum`: çağıranın `yeniTohum()` ile ürettiği ilk başlangıç sayısı; `dil`: arayüzün dili
 * (varsayılan grup adları ve yapılandırmanın `dil`i).
 */
export function baslangicDurumu(tohum: string, dil: Dil = "tr"): Durum {
  return {
    okunuyor: false,
    dosya: null,
    sablon: null,
    kimlik: null,
    kimlikSorusu: null,
    bilgiler: [],
    gruplar: { adlar: varsayilanAdlar(dil), n_t: 0, n_c: 0, elle: false },
    gelismis: { p_a: VARSAYILAN_P_A, eksik: VARSAYILAN_EKSIK, tohum },
    kalan: null,
    calisma: { tur: "yok" },
    sonAlfa: VARSAYILAN_ALFA,
    sonuc: null,
    oturumOzetleri: new Set(),
    tekrarUyarisi: false,
    dil,
  };
}

/** Açılınca kullanılacak tür: önerisi kullanılamaz olan sütun seçenek olarak açılır (§7.1). */
function secilenTur(t: Tur): SecilenTur {
  return t === "kullanilamaz" ? "secenek" : t;
}

function semadanBilgi(c: ColumnSchema): BilgiAyari {
  return {
    index: c.index,
    baslik: c.header,
    // Tek dolu değer + boş hücreli sütun (önerisi seçenek) kapalı başlar; kapalıyken de APA
    // tablosuna girer. Kimlik benzeri sütun (§13) kapalı başlar ve tabloya alınmaz.
    acik: c.tur !== "kullanilamaz" && !c.kimlik_adayi && !c.kimlik_benzeri && c.distinct > 1,
    tur: secilenTur(c.tur),
    onerilenTur: c.tur,
    tabaka: false,
    ayirici: "otomatik",
    // Dosyanın önerisi açılışta seçili; kullanıcının seçimi sayılmaz.
    digerBirlestir: c.rare_merge !== null,
    digerKullanici: false,
    durum: "normal",
    onaylandi: true,
    apaGoster: !c.kimlik_benzeri,
  };
}

/** Şemadan bilgiler ve kimlik (şablonsuz varsayılanlar). */
function semadanKur(d: Durum, sema: SheetSchema): Durum {
  const kimlik = sema.kimlik_onerisi;
  return { ...d, bilgiler: sema.columns.map(semadanBilgi), kimlik, kimlikSorusu: null };
}

/**
 * Eşleşen sütunun ayarı. Eşleşme doğrulama kurallarına uyar (çekirdek); yine de kimlik sütunu
 * açılmaz. Şablondan gelen birleştirme kayıtlı bir seçimdir (kapalı sütunda da korunur).
 */
function eslesmedenBilgi(c: ColumnSchema, s: EslesenSutun, kimlik: number | null): BilgiAyari {
  const durum = s.durum === "eslesen" ? "normal" : s.durum;
  const birlesik = s.birlestirmeler.length > 0;
  return {
    index: c.index,
    baslik: c.header,
    acik: s.dengelensin && s.tur !== "kullanilamaz" && s.index !== kimlik,
    tur: secilenTur(s.tur),
    onerilenTur: c.tur,
    tabaka: s.esit_dagit,
    ayirici: s.ondalik_ayirici,
    digerBirlestir: birlesik,
    digerKullanici: birlesik,
    durum,
    onaylandi: durum === "normal",
    // Kaydedilen seçim (eski dosyalarda true); şablonda olmayan sütunda çekirdeğin önerisi.
    // Açık sütunda ve kimlikte kayıt anlamsızdır (true yazılır): kapatılırsa kutu dosyanın
    // önerisiyle gelir (kimlik benzeri sütunda kapalı).
    apaGoster: s.dengelensin || s.index === kimlik ? !c.kimlik_benzeri : s.apa_goster,
  };
}

/** Şablon eşleşmesinden bilgiler, kimlik, kimlik sorusu ve Gruplar ön değerleri. */
function eslesmedenKur(d: Durum, sema: SheetSchema, e: SablonEslesmesi): Durum {
  const bilgiler = sema.columns.map((c): BilgiAyari => {
    const s = e.sutunlar.find((x) => x.index === c.index);
    return s ? eslesmedenBilgi(c, s, e.kimlik_sutunu) : semadanBilgi(c);
  });
  let kimlik = e.kimlik_sutunu;
  let kimlikSorusu: KimlikSorusu | null = null;
  const k = e.kimlik_cakismasi;
  if (k?.geri_cekildi) {
    // Şablonun kimliği dosyada eşleşti, yeni sütun da kimlik önerildi: kullanıcı seçer.
    const si = sema.columns.find((c) => c.header.trim() === k.sablondaki.trim())?.index;
    const yi = sema.columns.find((c) => c.header === k.yeni)?.index;
    if (si !== undefined && yi !== undefined) {
      kimlikSorusu = { sablondaki: k.sablondaki, yeni: k.yeni, sablondakiIndex: si, yeniIndex: yi };
      kimlik = null;
    }
  }
  return sablondanUygula(e, { ...d, bilgiler, kimlik, kimlikSorusu });
}

/** Dosya, şablon eşleşmesi ya da şablonsuz şema değiştiğinde bilgi ayarlarını yeniden kurar. */
function bilgileriKur(d: Durum): Durum {
  if (!d.dosya) return { ...d, bilgiler: [], kimlik: null, kimlikSorusu: null };
  const e = d.sablon?.eslesme;
  return e ? eslesmedenKur(d, d.dosya.sema, e) : semadanKur(d, d.dosya.sema);
}

function yarimN(d: Durum): number {
  const n = d.kalan?.kalan ?? d.dosya?.sema.n_rows ?? 0;
  return Math.floor(n / 2);
}

function esitBol(d: Durum): Durum {
  const y = yarimN(d);
  return { ...d, gruplar: { ...d.gruplar, n_t: y, n_c: y, elle: false } };
}

function bilgiGuncelle(d: Durum, index: number, f: (b: BilgiAyari) => BilgiAyari): Durum {
  return { ...d, bilgiler: d.bilgiler.map((b) => (b.index === index ? f(b) : b)) };
}

const ac = (b: BilgiAyari): BilgiAyari => ({ ...b, acik: true });
const kapa = (b: BilgiAyari): BilgiAyari => ({ ...b, acik: false });

/** Kimlik sütunu bilgi olarak açılamaz (iki rol taşımasın); kilitli sütun da açılamaz. */
function bilgiAcilabilir(d: Durum, index: number): boolean {
  return index !== d.kimlik && kilitNedeni(d, index) === null;
}

/**
 * Sütun Bilgiler'de kilitli mi, neden: hiç değeri olmayan sütun (`bos`) ya da herkeste aynı
 * değer olan, boş hücresi de olmayan sütun (`sabit`). Kilitli sütun açılamaz ve kapalıyken
 * kullanılamaz yazılır (önerisi kullanılamaz). Tek dolu seçenek + boş hücreler kilitli değildir
 * (önerisi seçenek; kapalı başlar, kapalıyken APA tablosuna girer).
 */
export function kilitNedeni(d: Durum, index: number): "bos" | "sabit" | null {
  const sema = d.dosya?.sema;
  const c = sema?.columns.find((x) => x.index === index);
  if (!sema || !c) return null;
  if (c.missing >= sema.n_rows) return "bos";
  return sabitSutunlar(sema).has(c.header) ? "sabit" : null;
}

/**
 * Satırda "APA tablosunda göster" kutusu var mı (§13): yalnızca kapalı, kimlik olmayan, kilitli
 * olmayan ve önerisi kullanılabilir (sayı ya da seçenek) sütunda. Açık bilgiler her zaman,
 * kullanılamaz ve kimlik sütunu hiçbir zaman tabloda.
 */
export function apaKutusuVar(d: Durum, b: BilgiAyari): boolean {
  return !b.acik && b.index !== d.kimlik && b.onerilenTur !== "kullanilamaz" && kilitNedeni(d, b.index) === null;
}

/** Kimlik benzeri sütun kapalı ve tabloya alınmıyorken satırdaki neden (§13); yoksa `null`. */
export function kimlikBenzeriNedeni(d: Durum, b: BilgiAyari, m: Metinler = tr): string | null {
  if (!apaKutusuVar(d, b) || b.apaGoster) return null;
  const c = d.dosya?.sema.columns.find((x) => x.index === b.index);
  return c?.kimlik_benzeri ? m.bilgiler.kimlikBenzeriNedeni : null;
}

/**
 * Tek değerli ve boş hücreli sütunun satırının altındaki ileti (Görev 31a); yoksa `null`. Koşul
 * şemadan gelir: `distinct === 1 && missing > 0` (Görev 17'nin "herkeste aynı sayılmaz" durumu;
 * `sabitSutunlar`ın tümleyeni). Değer, çekirdeğin `levels` listesindeki tek düzeydir.
 */
export function tekDegerBosIletisi(d: Durum, b: BilgiAyari, m: Metinler = tr): string | null {
  const c = d.dosya?.sema.columns.find((x) => x.index === b.index);
  if (!c || c.distinct !== 1 || c.missing === 0) return null;
  const deger = c.levels[0]?.[0];
  return deger === undefined ? null : m.bilgiler.tekDegerBos(c.header, duzeyAdi(deger, m));
}

/** Açık sütunun birleştirmelerden sonra kalan seçenek sayısı (her birleştirme tek seçenek olur). */
function kalanSecenek(d: Durum, b: BilgiAyari, distinct: number): number {
  return birlestirmeler(d, b).reduce((n, m) => n - (m.from.length - 1), distinct);
}

/**
 * Açık, kilitli olmayan seçenek sütununun altındaki çok seçenek bilgisi (§7.1); yoksa `null`.
 * Önerisi kullanılamaz olan sütunda (tarih ya da 20'den fazla farklı değer) ve B2(a) gereği
 * nasıl seçenek olmuş olursa olsun 20'den fazla farklı değerli her sütunda çıkar (proje
 * sahibinin kararları 2 ve 3, 26 Aralık; sayım şemadaki `distinct`, boş hücreler hariç).
 */
export function cokSecenekBilgisi(d: Durum, b: BilgiAyari, m: Metinler = tr): string | null {
  if (!b.acik || b.index === d.kimlik || b.tur !== "secenek") return null;
  if (kilitNedeni(d, b.index) !== null) return null;
  const c = d.dosya?.sema.columns.find((x) => x.index === b.index);
  if (!c) return null;
  const esik = b.onerilenTur === "kullanilamaz" ? 1 : COK_SECENEK_ESIGI;
  if (c.distinct <= esik) return null;
  return m.bilgiler.cokSecenekBilgisi(b.baslik, kalanSecenek(d, b, c.distinct));
}

/**
 * B2(a)'nın kapalı hâl uyarısı: kapalı ama türü seçenek olan (öneriden değil, "türü değiştir"den
 * ya da şablondan; önerisi kullanılamaz olan kapalı sütun yapılandırmaya kullanılamaz gider) ve
 * 20'den fazla farklı değerli sütunda, dosya açılırken çok seçenekli sütunlara verilen uyarı
 * (`COK_DUZEYLI`); açık sütunda bunun yerine `cokSecenekBilgisi` çıkar. Yoksa `null`.
 */
export function turDegisikligiUyarisi(d: Durum, b: BilgiAyari): Uyari | null {
  if (b.acik || b.index === d.kimlik || sutunTuru(b) !== "secenek") return null;
  const c = d.dosya?.sema.columns.find((x) => x.index === b.index);
  if (!c || c.distinct <= COK_SECENEK_ESIGI) return null;
  return { kod: "COK_DUZEYLI", sutun: b.baslik, duzey_sayisi: c.distinct };
}

/**
 * Satırın şema uyarıları (`cekirdek`: çekirdeğin bu sütun için yazdıkları) ile B2(a)'nın kapalı
 * hâl uyarısı; çok seçenek bilgisi görünürken `COK_DUZEYLI` gösterilmez ve aynı uyarı iki kez
 * yer almaz.
 */
export function bilgiUyarilari(d: Durum, b: BilgiAyari, cekirdek: Uyari[], m: Metinler = tr): Uyari[] {
  const ek = turDegisikligiUyarisi(d, b);
  const tum = ek && !cekirdek.some((u) => u.kod === "COK_DUZEYLI") ? [...cekirdek, ek] : cekirdek;
  return cokSecenekBilgisi(d, b, m) === null ? tum : tum.filter((u) => u.kod !== "COK_DUZEYLI");
}

/** Sonuç'ta ve indirilen dosyada grup adları: varsayılan çift arayüzün diline uyar (§12/4). */
export function sonucGrupAdlari(s: SonucBilgisi, dil: Dil): [string, string] {
  return dileUyar([s.yapilandirma.group_labels[0], s.yapilandirma.group_labels[1]], dil);
}

function cekirdekIndirge(d: Durum, e: Eylem): Durum {
  switch (e.tur) {
    case "dosyaOkunuyor":
      return { ...d, okunuyor: true };
    case "dosyaOkunamadi":
      return { ...d, okunuyor: false };
    case "dosyaOkundu": {
      const sablon = d.sablon ? { ...d.sablon, eslesme: e.eslesme ?? null } : null;
      const yeni: Durum = {
        ...d,
        okunuyor: false,
        dosya: e.dosya,
        sablon,
        kalan: null,
        calisma: { tur: "yok" },
        // Aynı dosyanın sayfası ya da başlık satırı değişince korunur; yeni dosyada Dosya ekranı
        // önce sıfırlar (`sifirla`).
        sonAlfa: e.eslesme?.alfa ?? d.sonAlfa,
        sonuc: null,
        tekrarUyarisi: false,
      };
      return esitBol(bilgileriKur(yeni));
    }
    case "sablonYuklendi":
      return bilgileriKur({
        ...d,
        sablon: { ad: e.ad, metin: e.metin, eslesme: e.eslesme },
        // Eşleşme henüz yoksa α da bilinmez; eşleşmeyle (ya da dosyayla) gelir.
        sonAlfa: e.eslesme?.alfa ?? d.sonAlfa,
      });
    case "sablonKaldir":
      return bilgileriKur({
        ...d,
        sablon: null,
        sonAlfa: VARSAYILAN_ALFA,
        gruplar: { ...d.gruplar, adlar: varsayilanAdlar(d.dil) },
        gelismis: { ...d.gelismis, p_a: VARSAYILAN_P_A, eksik: VARSAYILAN_EKSIK },
      });
    case "bilgiAc":
      return bilgiAcilabilir(d, e.index) ? bilgiGuncelle(d, e.index, ac) : d;
    case "bilgiKapa":
      return bilgiGuncelle(d, e.index, kapa);
    case "tumunuAcKapa": {
      const adaylar = d.bilgiler.filter((b) => bilgiAcilabilir(d, b.index));
      const hepsiAcik = adaylar.every((b) => b.acik);
      return {
        ...d,
        bilgiler: d.bilgiler.map((b) =>
          bilgiAcilabilir(d, b.index) ? (hepsiAcik ? kapa(b) : ac(b)) : b,
        ),
      };
    }
    case "turDegistir":
      return bilgiGuncelle(d, e.index, (b) => ({ ...b, tur: e.yeniTur }));
    case "tabakaDegistir":
      return bilgiGuncelle(d, e.index, (b) => ({ ...b, tabaka: e.tabaka }));
    case "ayiriciSec":
      return bilgiGuncelle(d, e.index, (b) => ({ ...b, ayirici: e.ayirici }));
    case "digerDegistir":
      return bilgiGuncelle(d, e.index, (b) => ({ ...b, digerBirlestir: e.birlestir, digerKullanici: true }));
    case "apaGosterDegistir":
      return bilgiGuncelle(d, e.index, (b) => ({ ...b, apaGoster: e.goster }));
    case "yeniOnayla":
      return bilgiGuncelle(d, e.index, (b) => ({ ...b, onaylandi: true }));
    case "kimlikSec": {
      // Seçilen sütun kimlik olur ve bilgi olarak kapanır; önceki kimlik ve (soru açıksa)
      // sorudaki diğer sütun kapalı kalır. Soruyu yanıtlamak iki sütunu da onaylar.
      const soru = d.kimlikSorusu;
      const ilgili = new Set<number>();
      if (e.index !== null) ilgili.add(e.index);
      if (d.kimlik !== null) ilgili.add(d.kimlik);
      if (soru) {
        ilgili.add(soru.sablondakiIndex);
        ilgili.add(soru.yeniIndex);
      }
      return {
        ...d,
        kimlik: e.index,
        kimlikSorusu: null,
        bilgiler: d.bilgiler.map((b) =>
          ilgili.has(b.index) ? { ...kapa(b), onaylandi: b.onaylandi || soru !== null } : b,
        ),
      };
    }
    case "grupAdi": {
      const adlar: [string, string] = [...d.gruplar.adlar];
      adlar[e.grup] = e.ad;
      return { ...d, gruplar: { ...d.gruplar, adlar } };
    }
    case "grupSayisi":
      return {
        ...d,
        gruplar: { ...d.gruplar, [e.grup === 0 ? "n_t" : "n_c"]: e.sayi, elle: true },
      };
    case "esitBol":
      return esitBol(d);
    case "hassasiyet":
      return { ...d, gelismis: { ...d.gelismis, p_a: e.p_a } };
    case "eksikYontemi":
      return { ...d, gelismis: { ...d.gelismis, eksik: e.eksik } };
    case "tohumYaz":
      return { ...d, gelismis: { ...d.gelismis, tohum: e.tohum } };
    case "yeniTohum": {
      const atandi = d.dosya !== null && d.oturumOzetleri.has(d.dosya.girdiOzeti);
      return {
        ...d,
        gelismis: { ...d.gelismis, tohum: e.tohum },
        tekrarUyarisi: d.tekrarUyarisi || atandi,
      };
    }
    case "kalanGeldi": {
      const yeni = { ...d, kalan: e.kalan };
      return d.gruplar.elle ? yeni : esitBol(yeni);
    }
    case "calismaBasladi":
      return { ...d, calisma: { tur: "kurulum" } };
    case "calismaKurulumBitti":
      return { ...d, calisma: { tur: "cekim", cekim: 0, enIyiM: null } };
    case "calismaIlerleme":
      return { ...d, calisma: { tur: "cekim", cekim: e.cekim, enIyiM: e.enIyiM } };
    case "calismaBitti": {
      const ozet = d.dosya?.girdiOzeti;
      const oturumOzetleri = new Set(d.oturumOzetleri);
      if (ozet !== undefined) oturumOzetleri.add(ozet);
      return {
        ...d,
        calisma: { tur: "bitti" },
        sonuc: {
          rapor: e.rapor,
          uyarilar: e.uyarilar,
          kriter: e.kriter,
          sonuclar: e.sonuclar,
          grafik: e.grafik,
          eksikSayilari: e.eksikSayilari,
          yapilandirma: e.yapilandirma,
          alfa: d.sonAlfa,
          indirilenler: [],
        },
        oturumOzetleri,
        tekrarUyarisi: ozet !== undefined && d.oturumOzetleri.has(ozet),
      };
    }
    case "calismaIptal":
      return { ...d, calisma: { tur: "iptal" } };
    case "calismaHata": {
      const { tur: _tur, ...hata } = e;
      return { ...d, calisma: { tur: "hata", ...hata } };
    }
    case "alfaSec":
      return d.sonuc ? { ...d, sonAlfa: e.alfa, sonuc: { ...d.sonuc, alfa: e.alfa } } : d;
    case "indirildi": {
      const s = d.sonuc;
      if (!s || seciliIndirildi(s)) return d;
      return { ...d, sonuc: { ...s, indirilenler: [...s.indirilenler, s.alfa] } };
    }
    case "sifirla":
      // "Yeni dosyayla başla": oturumun atama özetleri ve arayüzün dili korunur.
      return { ...baslangicDurumu(e.tohum, d.dil), oturumOzetleri: d.oturumOzetleri };
    case "dilDegisti": {
      if (e.dil === d.dil) return d;
      // Sonuç ekranındaki sonuç değişmez: iki dilin dosyası ve APA tabloları atamayla birlikte
      // üretildi; Sonuç'taki varsayılan grup adları `sonucGrupAdlari` ile dile uyar (karar 4).
      return { ...d, dil: e.dil, gruplar: { ...d.gruplar, adlar: dileUyar(d.gruplar.adlar, e.dil) } };
    }
  }
}

function sayimAnahtari(d: Durum): string | null {
  return d.dosya ? JSON.stringify(kalanIstegi(d)) : null;
}

/** Saf indirgeyici. Canlı sayım isteğini değiştiren her eylem eski `kalan`'ı siler. */
export function indirge(d: Durum, e: Eylem): Durum {
  const yeni = cekirdekIndirge(d, e);
  if (yeni === d || yeni.kalan === null || e.tur === "kalanGeldi") return yeni;
  return sayimAnahtari(yeni) === sayimAnahtari(d) ? yeni : { ...yeni, kalan: null };
}

export function tekrarUyarisiMetni(d: Durum, m: Metinler = tr): string | null {
  return d.tekrarUyarisi ? m.sonuc.tekrarUyarisi : null;
}

function belirsizMi(c: ColumnSchema | undefined): boolean {
  return typeof c?.ondalik === "object" && "Belirsiz" in c.ondalik;
}

function celiskiliMi(c: ColumnSchema | undefined): boolean {
  return typeof c?.ondalik === "object" && "Celiski" in c.ondalik;
}

/** Açık ve sayısal okunan bilgi (ondalık ayırıcı yalnız sayısal sütunda hata verir). */
function sayisalAcik(d: Durum, b: BilgiAyari): boolean {
  return b.acik && b.index !== d.kimlik && b.tur === "sayi";
}

/**
 * Ondalık denetimi (ayırıcı sorusu ya da çelişki) gösterilecek sütun: yapılandırmada türü sayı
 * olan, kimlik olmayan sütun. Açıksa Devam'ı kilitler; kapalıysa kilitlemez (cevaplanmazsa
 * sütun APA tablosuna girmez, §7.1). "APA tablosunda göster" kapalı sütun okunmaz; denetim yok.
 */
export function ondalikDenetimi(d: Durum, b: BilgiAyari): boolean {
  return b.index !== d.kimlik && sutunTuru(b) === "sayi" && (b.acik || b.apaGoster);
}

function bilgilerNedeni(d: Durum, m: Metinler): string | null {
  const t = m.denetim;
  const sema = d.dosya?.sema;
  const sutun = (i: number) => sema?.columns.find((c) => c.index === i);
  for (const b of d.bilgiler)
    if (sayisalAcik(d, b) && b.ayirici === "otomatik" && belirsizMi(sutun(b.index))) return t.belirsizSecim(b.baslik);
  for (const b of d.bilgiler)
    if (sayisalAcik(d, b) && celiskiliMi(sutun(b.index))) return t.celiskiOkunamiyor(b.baslik);
  const soru = d.kimlikSorusu;
  const soruda = (i: number) => soru !== null && (i === soru.sablondakiIndex || i === soru.yeniIndex);
  const onaysizlar = d.bilgiler.filter((b) => !b.onaylandi && !soruda(b.index));
  if (onaysizlar.length > 0) {
    // Gözden geçirilecek (yeni olmayan) sütun varsa sayım "yeni" demez; şablon bandının sözü.
    const gozden = onaysizlar.some((b) => b.durum === "gozden_gecir");
    return gozden ? t.gozdenOnayla(onaysizlar.length) : t.yeniOnayla(onaysizlar.length);
  }
  if (soru) return t.kimlikSecin;
  const aciklar = d.bilgiler.filter((b) => b.acik && b.index !== d.kimlik);
  if (aciklar.length === 0) return t.enAzBir;
  return null;
}

/**
 * Grup adı olarak kullanılamayan sözcükler: atanmayanların Grup hücresi, iki dilde de (çekirdek
 * `YASAK_GRUP_ADLARI`; spec §4.3). Türkçe arayüzde İngilizcesi de reddedilir.
 */
export const YASAK_GRUP_ADLARI = [tr.deger.atanmadi, en.deger.atanmadi] as const;
const GRUP_ADI_SINIRI = 255;

/** Gruplar ekranında alanların altında gösterilen doğrulama metinleri (yoksa `null`). */
/**
 * Gruplar ekranında alanların altında gösterilen doğrulama metinleri (yoksa `null`) ve
 * metnin ilgilendirdiği alanlar (`[birinci, ikinci]`; yalnız hatalı alan işaretlenir).
 */
export type GrupHatalari = {
  ad: string | null;
  sayi: string | null;
  tohum: string | null;
  hataliAd: [boolean, boolean];
  hataliSayi: [boolean, boolean];
};

type AlanHatasi = { metin: string; alanlar: [boolean, boolean] } | null;

/** Kuralı ilk çiğneyen alan(lar)ın hatası; iki alan aynı kuralı çiğniyorsa ikisi de işaretlenir. */
function ilkHata(kurallar: [metin: string, hatali: (i: 0 | 1) => boolean][]): AlanHatasi {
  for (const [metin, hatali] of kurallar) {
    const alanlar: [boolean, boolean] = [hatali(0), hatali(1)];
    if (alanlar[0] || alanlar[1]) return { metin, alanlar };
  }
  return null;
}

function adHatasi(d: Durum, m: Metinler): AlanHatasi {
  const t = m.denetim;
  const adlar = d.gruplar.adlar;
  const ayni = adlar[0].trim() === adlar[1].trim();
  const yasak = (i: 0 | 1) => YASAK_GRUP_ADLARI.find((y) => adlar[i].trim() === y);
  // İletide yazılan, alanda yazılmış yasak sözcüktür ("Atanmadı" ya da "Not assigned").
  const yasakAd = yasak(0) ?? yasak(1) ?? YASAK_GRUP_ADLARI[0];
  return ilkHata([
    [t.adBos, (i) => adlar[i].trim() === ""],
    [t.adYasak(yasakAd), (i) => yasak(i) !== undefined],
    [t.adlarAyni, () => ayni],
    [t.adUzun(GRUP_ADI_SINIRI), (i) => adlar[i].length > GRUP_ADI_SINIRI],
  ]);
}

function sayiHatasi(d: Durum, m: Metinler): AlanHatasi {
  const sayilar = [d.gruplar.n_t, d.gruplar.n_c];
  const kalan = d.kalan?.kalan;
  return ilkHata([
    [m.denetim.sayiAz, (i) => !Number.isInteger(sayilar[i]) || sayilar[i] < 2],
    [m.denetim.sayiToplam(kalan ?? 0), () => kalan !== undefined && sayilar[0] + sayilar[1] > kalan],
  ]);
}

export function grupHatalari(d: Durum, m: Metinler = tr): GrupHatalari {
  const ad = adHatasi(d, m);
  const sayi = sayiHatasi(d, m);
  return {
    ad: ad?.metin ?? null,
    sayi: sayi?.metin ?? null,
    tohum: tohumDenetle(d.gelismis.tohum) ? null : m.denetim.tohumGecersiz,
    hataliAd: ad?.alanlar ?? [false, false],
    hataliSayi: sayi?.alanlar ?? [false, false],
  };
}

function gruplarNedeni(d: Durum, m: Metinler): string | null {
  const h = grupHatalari(d, m);
  if (h.ad ?? h.sayi ?? h.tohum) return h.ad ?? h.sayi ?? h.tohum;
  if (!d.kalan) return m.gruplar.kisiHesaplaniyor;
  return null;
}

/** Şablon yüklü, dosya okunmuş ama eşleşme henüz gelmedi (eşleşme hatasında şablon kaldırılır). */
function sablonEslesiyor(d: Durum): boolean {
  return d.dosya !== null && d.sablon !== null && d.sablon.eslesme === null;
}

/** Devam düğmesini engelleyen ilk neden (tasarım §5.0–5.3 öncelik sırası); yoksa `null`. */
export function devamNedeni(d: Durum, adim: Adim, m: Metinler = tr): string | null {
  switch (adim) {
    case 1:
      if (d.okunuyor) return m.dosya.okunuyor;
      if (!d.dosya) return m.denetim.onceDosya;
      return sablonEslesiyor(d) ? m.denetim.eslestiriliyor : null;
    case 2:
      return bilgilerNedeni(d, m);
    case 3:
      // Adresle ya da tarayıcı ileriyle Gruplar'a gelinse de Bilgiler engelleri geçerli kalır.
      return bilgilerNedeni(d, m) ?? gruplarNedeni(d, m);
    default:
      return null;
  }
}

/**
 * Adresle gidilebilecek en ileri adım (Oluşturuluyor'a adresle gidilmez): dosya yoksa 1,
 * (şablon eşleştirilirken de 1), sonuç varsa 5, Bilgiler'de engel varsa 2 (şablon onayı, kimlik sorusu, ayırıcı), değilse 3.
 */
export function izinliEnIleri(d: Durum): Adim {
  if (!d.dosya || sablonEslesiyor(d)) return 1;
  if (d.sonuc) return 5;
  return bilgilerNedeni(d, tr) !== null ? 2 : 3;
}
