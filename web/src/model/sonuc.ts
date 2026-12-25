// Sonuç ekranının modeli: bilgi başına hüküm, durum başlığı, Love grafiği satırları (tasarım §5.5, §5.5.1).
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { BalanceReport } from "../tipler/cekirdek/BalanceReport.ts";
import type { ColumnSpec } from "../tipler/cekirdek/ColumnSpec.ts";
import type { KriterOzeti } from "../tipler/cekirdek/KriterOzeti.ts";
import type { RaporSatiri } from "../tipler/cekirdek/RaporSatiri.ts";
import type { Uyari } from "../tipler/cekirdek/Uyari.ts";
import type { SheetSchema } from "../tipler/cekirdek/SheetSchema.ts";
import { birlestirmeMetni, GRAFIK_METINLERI } from "../hatalar.ts";
import { duzeyAdi } from "./duzey.ts";
import {
  EKSIK_DOKUMU,
  EKSIK_DOKUMU_CAKISMA,
  EKSIK_DOKUMU_KALAN,
  EKSIK_DOKUMU_RASTGELE,
  GRAFIK_DEGER_YOK,
  GRAFIK_OKUNAN,
  GRAFIK_OKUNAN_AYNI,
  OZET_GOSTERGE_ETIKETI,
  YUZDE_BIRDEN_AZ,
  YUZDE_DOKSAN_DOKUZDAN_FAZLA,
} from "../metinler-v031.ts";

/** |SMD| bu değerden küçük değilse "küçük fark" (çekirdekteki `SMD_ESIGI`). */
const SMD_ESIGI = 0.1;
/** Bu sayıdan fazla düzeyli değişkenler Love grafiğinde katlı başlar. */
const KATLAMA_DUZEY = 8;

const ONERI =
  "Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın.";

export type BilgiDurumu = {
  degisken: string;
  durum: "dengeli" | "kucuk_fark" | "herkeste_ayni";
  tabaka: "yok" | "etkin" | "cokmus";
  aciklama: string | null;
  birlestirme: string | null;
};

export type Hukum = { baslik: string; tur: "iyi" | "dikkat" | "notr"; alt: string | null };

/** `sira`: raporun satır dizini; değer sütunları `grafik[sira]`'dan okunur. */
export type LoveSatiri = { etiket: string; smd: number | null; isaret: boolean; sira: number };

/** Başlık cümlesi için bir bilginin farkı: |SMD| ≥ 0,1 olan seçenekler ve eksik göstergesi. */
export type FarkAyrintisi = { degisken: string; secenekler: string[]; gosterge: boolean };

export type LoveGrup = {
  degisken: string;
  tabaka: boolean;
  katli: boolean;
  /** Raporda bu bilginin düzey satırı sayısı (sayısalda 0); 2'den çoksa grafikte başlık satırı olur. */
  duzeySayisi: number;
  /** En büyük |SMD|'li satırın (işaretli) SMD'si; hiçbiri tanımlı değilse `null`. */
  maxSmd: number | null;
  /** O satırın rapor dizini (katlı satırın Fark değeri için); yoksa `null`. */
  maxSira: number | null;
  satirlar: LoveSatiri[];
};

/** Bir sütunun eksik sayısı (WASM sonucundaki `eksik_sayilari` öğesi; `bilgi` dosyadaki başlık). */
export type EksikSayisi = { bilgi: string; sayi: number };

/** Dökümde yazılan en çok sütun sayısı; kalanlar "ve N bilgi daha" olur. */
const EKSIK_DOKUM_SINIRI = 5;

const tr = (n: number) => n.toLocaleString("tr-TR");

/** Birler ve onlar basamağının okunuşuna göre iyelik eki (bir → i, iki → si, …; on → u, yirmi → si, …). */
const BIRLER_EKI = ["", "i", "si", "ü", "ü", "i", "sı", "si", "i", "u"];
const ONLAR_EKI = ["", "u", "si", "u", "ı", "si", "ı", "i", "i", "ı"];

/**
 * Yüzde sayısından (1–100) sonra gelen iyelik eki: okunuşun son sözcüğüne göre ("%35'i", "%43'ü",
 * "%40'ı", "%50'si", "%6'sı", "%100'ü").
 */
export function yuzdeEki(n: number): string {
  if (n === 100) return "ü";
  return n % 10 !== 0 ? BIRLER_EKI[n % 10] : ONLAR_EKI[n / 10];
}

/**
 * `pay / payda` yüzdesi, tam sayıya yuvarlanıp ekiyle: "%43'ü". Sıfıra yuvarlanan sıfırdan büyük
 * oran "%1'inden azı", 100'e yuvarlanan ama herkesi kapsamayan oran "%99'undan fazlası" yazılır.
 */
export function yuzdeMetni(pay: number, payda: number): string {
  const y = Math.round((pay * 100) / payda);
  if (y === 0 && pay > 0) return YUZDE_BIRDEN_AZ;
  if (y === 100 && pay < payda) return YUZDE_DOKSAN_DOKUZDAN_FAZLA;
  return `%${y}'${yuzdeEki(y)}`;
}

/**
 * Sonuç kartında "gruba alınmayan N" satırının altındaki döküm (Görev 32). Eksik bilgi yüzünden kimse
 * dışarıda değilse (ya da yöntem "gruplara alma" değilse; o zaman uyarı da sayılar da yoktur) `null`.
 * - Toplam `EKSIK_NEDENIYLE_DISARIDA` uyarısının sayısıdır; yüzdenin paydası listedeki satır sayısı.
 * - Sütunlar eksik sayısına göre azalan sırada (eşitlikte dosya sırası), en çok 5; kalanlar
 *   "ve N bilgi daha".
 * - Sütun sayılarının toplamı dışarıda kalanlardan büyükse "Bir kişi birden fazla bilgide…" eklenir.
 * - Rastgele seçimle dışarıda kalan da varsa (`disarida` > eksik yüzünden dışarıda kalan) onun cümlesi
 *   aynı satırın sonuna eklenir.
 */
export function eksikDokumu(g: {
  eksikSayilari: EksikSayisi[];
  uyarilar: Uyari[];
  /** Listedeki bütün satırlar. */
  toplam: number;
  /** Gruplara alınmayan bütün kişiler (eksik veri ve rastgele seçim). */
  disarida: number;
}): string | null {
  const uyari = g.uyarilar.find((u) => u.kod === "EKSIK_NEDENIYLE_DISARIDA");
  const kisi = uyari?.kod === "EKSIK_NEDENIYLE_DISARIDA" ? uyari.sayi : 0;
  if (kisi === 0 || g.eksikSayilari.length === 0) return null;
  // `sort` kararlıdır: eşit sayılar dosya sırasını korur.
  const sirali = [...g.eksikSayilari].sort((x, y) => y.sayi - x.sayi);
  const yazilan = sirali.slice(0, EKSIK_DOKUM_SINIRI).map((e) => `${e.bilgi} ${tr(e.sayi)}`);
  const kalan = sirali.length - EKSIK_DOKUM_SINIRI;
  const liste = kalan > 0 ? `${yazilan.join(", ")} ${EKSIK_DOKUMU_KALAN(tr(kalan))}` : yazilan.join(", ");
  const parcalar = [EKSIK_DOKUMU(tr(kisi), yuzdeMetni(kisi, g.toplam), liste)];
  const sutunToplami = g.eksikSayilari.reduce((t, e) => t + e.sayi, 0);
  if (sutunToplami > kisi) parcalar.push(EKSIK_DOKUMU_CAKISMA);
  const rastgele = g.disarida - kisi;
  if (rastgele > 0) parcalar.push(EKSIK_DOKUMU_RASTGELE(tr(rastgele)));
  return parcalar.join(" ");
}

/**
 * Sonuç ekranında gösterilecek uyarılar. Tabakalama tek tabakaya çöktüyse (`TABAKALAMA_KAPALI`)
 * yalnız o uyarı kalır, `TABAKA_BIRLESTIRILDI` ekrandan gizlenir; çekirdek ve Excel değişmez.
 */
export function ekranUyarilari(uyarilar: Uyari[]): Uyari[] {
  if (!uyarilar.some((u) => u.kod === "TABAKALAMA_KAPALI")) return uyarilar;
  return uyarilar.filter((u) => u.kod !== "TABAKA_BIRLESTIRILDI");
}

/**
 * Herkeste aynı değer olan sütunların başlıkları. Karar şemadan gelir (durumda taşınır):
 * `distinct === 1 && missing === 0`. Tek değer + boş hücre sabit sayılmaz (boşluk örüntüsü eksik
 * göstergesiyle dengelenebilir). Bilgiler ekranı ve Sonuç aynı kuralı kullanır.
 */
export function sabitSutunlar(sema: SheetSchema | null | undefined): Set<string> {
  const ad = new Set<string>();
  if (!sema) return ad;
  for (const c of sema.columns) if (c.distinct === 1 && c.missing === 0) ad.add(c.header);
  return ad;
}

/**
 * Sonuç ekranında "herkeste aynı" olan bilgiler, ATANAN kişilere (deney + kontrol) göre ve
 * yalnız koşunun raporundan karar verilir (dosyanın tamamına göre değil: "Eksik verisi olan
 * atanmaz" ile boş satırlar dışarıda kalınca tek değerli sütun atananlarda sabit olabilir).
 * Kategorik/tabaka: düzey satırlarının hiçbir grupta sayısı 0'dan büyük olan düzey tam bir tane;
 * eksik düzeyi de bir düzeydir, yani tek değer + atananlarda boş → sabit değil.
 * Sayısal: iki grupta da SS = 0 ve ortalamalar eşit; "Eksik: <ad>" göstergesinde sıfırdan
 * farklı sayı varsa (eksik gösterge değişir) sabit değil. SS/ortalama tanımsızsa sabit sayılmaz.
 * Bilgiler ekranındaki kilit (`sabitSutunlar`, şema) ayrı ve eksik yöntemini bilmeyen bir kuraldır.
 */
export function sabitAtananlar(rapor: BalanceReport, config: AllocationConfig): Set<string> {
  const ad = new Set<string>();
  for (const c of dengelenenler(config)) {
    const { kendi, gosterge } = satirlari(rapor, c.header);
    if (kendi.length === 0) continue;
    const sayi = (o: RaporSatiri["deney"]) => ("Oran" in o ? o.Oran.sayi : 0);
    if (gosterge.some((g) => sayi(g.deney) + sayi(g.kontrol) > 0)) continue;
    const sayisal = kendi.filter((s) => s.tur === "Sayisal");
    if (sayisal.length > 0) {
      const t = sayisal[0].deney;
      const k = sayisal[0].kontrol;
      if (
        "Sayisal" in t &&
        "Sayisal" in k &&
        t.Sayisal.ss === 0 &&
        k.Sayisal.ss === 0 &&
        t.Sayisal.ortalama !== null &&
        t.Sayisal.ortalama === k.Sayisal.ortalama
      )
        ad.add(c.header);
      continue;
    }
    const duzeyler = kendi.filter((s) => s.tur === "Duzey");
    const gorulen = duzeyler.filter((s) => sayi(s.deney) + sayi(s.kontrol) > 0).length;
    if (duzeyler.length > 0 && gorulen === 1) ad.add(c.header);
  }
  return ad;
}

function isaretli(smd: number | null): boolean {
  return smd !== null && Math.abs(smd) >= SMD_ESIGI;
}

/** Dengelenen bilgiler (sayısal, kategorik, tabaka), yapılandırma sırasıyla. */
function dengelenenler(config: AllocationConfig): ColumnSpec[] {
  return config.columns.filter((c) => c.dengelensin);
}

/**
 * Bir bilginin rapor satırları: kendi satırları ve eksik göstergesi. Gösterge satırının
 * `degisken`'i de bilginin adıdır; türünden tanınır (spec §4.3).
 */
function satirlari(rapor: BalanceReport, ad: string): { kendi: RaporSatiri[]; gosterge: RaporSatiri[] } {
  return {
    kendi: rapor.satirlar.filter((s) => s.tur !== "Gosterge" && s.degisken === ad),
    gosterge: rapor.satirlar.filter((s) => s.tur === "Gosterge" && s.degisken === ad),
  };
}

/** Düzey satırının seçenek adı; düzey yoksa boş. */
const secenekAdi = (s: RaporSatiri): string => (s.duzey === null ? "" : duzeyAdi(s.duzey));

/** En büyük |SMD|'li satır (eşitlikte ilk); tanımlı SMD yoksa `null`. */
function enBuyuk(satirlar: RaporSatiri[]): RaporSatiri | null {
  let en: RaporSatiri | null = null;
  for (const s of satirlar) {
    if (s.smd === null || !Number.isFinite(s.smd)) continue;
    if (en === null || Math.abs(s.smd) > Math.abs(en.smd as number)) en = s;
  }
  return en;
}

/** Tabakasızlar önce, sonra tabakalar; her birinin içinde en büyük |SMD| azalan (eşitlikte ilk sıra). */
function sirala<T>(ogeler: T[], tabaka: (x: T) => boolean, smd: (x: T) => number | null): T[] {
  const anahtar = (x: T) => {
    const s = smd(x);
    return s === null ? -1 : Math.abs(s);
  };
  return ogeler
    .map((x, i) => ({ x, i }))
    .sort(
      (a, b) =>
        Number(tabaka(a.x)) - Number(tabaka(b.x)) || anahtar(b.x) - anahtar(a.x) || a.i - b.i,
    )
    .map((o) => o.x);
}

function oranOf(s: RaporSatiri, taraf: "deney" | "kontrol"): number | null {
  const o = s[taraf];
  return "Oran" in o ? o.Oran.oran : null;
}

function yuzde(x: number | null): string {
  return x === null ? "—" : "%" + Math.round(x * 100);
}

/** `bilgi`: satırın ait olduğu bilginin adı. */
function aciklama(s: RaporSatiri, adlar: [string, string], bilgi: string): string {
  const deneyFazla = (s.smd as number) > 0;
  const grup = deneyFazla ? adlar[0] : adlar[1];
  const [a, b] = deneyFazla
    ? [oranOf(s, "deney"), oranOf(s, "kontrol")]
    : [oranOf(s, "kontrol"), oranOf(s, "deney")];
  let ilk: string;
  if (s.tur === "Sayisal") ilk = `${grup} grubunda biraz daha yüksek.`;
  else if (s.tur === "Duzey")
    ilk = `“${secenekAdi(s)}” seçeneği ${grup} grubunda biraz daha fazla (${yuzde(a)} / ${yuzde(b)}).`;
  else ilk = `“${bilgi}” bilgisi boş olan kişiler ${grup} grubunda biraz daha fazla (${yuzde(a)} / ${yuzde(b)}).`;
  return `${ilk} ${ONERI}`;
}

export function bilgiDurumlari(
  rapor: BalanceReport,
  config: AllocationConfig,
  uyarilar: Uyari[],
  adlar: [string, string],
  sabit: ReadonlySet<string> = new Set(),
): BilgiDurumu[] {
  const cokmus = uyarilar.some((u) => u.kod === "TABAKALAMA_KAPALI");
  const birlesme = uyarilar
    .flatMap((u) => (u.kod === "TABAKA_BIRLESTIRILDI" ? [birlestirmeMetni(u) ?? ""] : []))
    .filter((m) => m !== "")
    .join(" ");
  const ogeler = dengelenenler(config).map((c) => {
    const { kendi, gosterge } = satirlari(rapor, c.header);
    const en = enBuyuk([...kendi, ...gosterge]);
    const ayni = sabit.has(c.header);
    const tabakaMi = c.esit_dagit && !ayni;
    const fark = !ayni && !tabakaMi && en !== null && isaretli(en.smd);
    const d: BilgiDurumu = {
      degisken: c.header,
      durum: ayni ? "herkeste_ayni" : fark ? "kucuk_fark" : "dengeli",
      tabaka: tabakaMi ? (cokmus ? "cokmus" : "etkin") : "yok",
      aciklama: fark && en !== null ? aciklama(en, adlar, c.header) : null,
      birlestirme: tabakaMi && !cokmus && birlesme !== "" ? birlesme : null,
    };
    return { d, smd: ayni ? null : (en?.smd ?? null) };
  });
  return sirala(
    ogeler,
    (o) => o.d.tabaka !== "yok",
    (o) => o.smd,
  ).map((o) => o.d);
}

export function hukum(durumlar: BilgiDurumu[], uyarilar: Uyari[], kriter: KriterOzeti): Hukum {
  if (uyarilar.some((u) => u.kod === "OLCUT_YOK") || kriter.r === 0) {
    const tabakaEtkin = durumlar.some((d) => d.tabaka === "etkin");
    return {
      baslik: "● Gruplar oluşturuldu",
      tur: "notr",
      alt: tabakaEtkin
        ? "Seçilen bilgiler orantılı dağıtıldı; ek denge araması yapılmadı."
        : "Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı.",
    };
  }
  const k = durumlar.filter((d) => d.durum === "kucuk_fark").length;
  if (k === 0) return { baslik: "● Gruplar dengeli", tur: "iyi", alt: null };
  if (k === 1) return { baslik: "▲ Bir bilgide küçük fark var", tur: "dikkat", alt: null };
  return { baslik: `▲ ${k} bilgide küçük fark var`, tur: "dikkat", alt: null };
}

/**
 * Başlık cümlesi için farklı bilgilerin ayrıntısı, `durumlar` sırasıyla (yalnız "küçük fark"
 * olanlar; liste `hukum`'un saydığı bilgilerdir). İki düzeyli bilgide grafikteki gibi yalnız ilk
 * düzey yazılır (iki düzeyin |SMD|'si eşittir). Sayısal bilginin kendi satırı farklıysa ad tek
 * başına yazılır; yalnız eksik göstergesi farklıysa "(eksik)".
 */
export function farkAyrintilari(rapor: BalanceReport, durumlar: BilgiDurumu[]): FarkAyrintisi[] {
  return durumlar
    .filter((d) => d.durum === "kucuk_fark")
    .map((d) => {
      const { kendi, gosterge } = satirlari(rapor, d.degisken);
      const duzeyler = kendi.filter((s) => s.tur === "Duzey");
      const gorulen = duzeyler.length === 2 ? duzeyler.slice(0, 1) : duzeyler;
      const sayisalFark = kendi.some((s) => s.tur === "Sayisal" && isaretli(s.smd));
      return {
        degisken: d.degisken,
        secenekler: gorulen.filter((s) => isaretli(s.smd)).map(secenekAdi),
        gosterge: !sayisalFark && gosterge.some((s) => isaretli(s.smd)),
      };
    });
}

function ogeMetni(a: FarkAyrintisi): string {
  const M = GRAFIK_METINLERI;
  const parcalar: string[] = [];
  if (a.secenekler.length >= 3) parcalar.push(M.secenekSayisi(a.secenekler.length));
  else parcalar.push(...a.secenekler);
  if (a.gosterge) parcalar.push(M.eksik);
  return parcalar.length === 0 ? a.degisken : `${a.degisken} (${parcalar.join(", ")})`;
}

/**
 * Denge grafiğinin başlık cümlesi (v0.3.0 tasarım §6.1). Bilgi sayısı Sonuç kartının hükmüyle
 * aynı listeden (`bilgiDurumlari`) sayılır. Karşılaştırma yokluğuna (ölçüt yok ya da r = 0)
 * yalnız kartın hükmü karar verir: `hukumTuru` "notr" ⇔ karşılaştırma yok.
 */
export function grafikBasligi(
  durumlar: BilgiDurumu[],
  ayrinti: FarkAyrintisi[],
  hukumTuru: Hukum["tur"],
): string {
  const M = GRAFIK_METINLERI;
  if (hukumTuru === "notr") return M.karsilastirmaYok;
  const farkli = durumlar.filter((d) => d.durum === "kucuk_fark");
  if (farkli.length === 0) return M.hepsiYakin;
  if (farkli.length >= 3) return M.cokFark(farkli.length);
  const ogeler = farkli.map((d) =>
    ogeMetni(ayrinti.find((a) => a.degisken === d.degisken) ?? { degisken: d.degisken, secenekler: [], gosterge: false }),
  );
  return M.disinda(ogeler.join(" ve "));
}

function loveSatiri(etiket: string, s: RaporSatiri, sira: number): LoveSatiri {
  return { etiket, smd: s.smd, isaret: isaretli(s.smd), sira };
}

export function loveSatirlari(
  rapor: BalanceReport,
  config: AllocationConfig,
  sabit: ReadonlySet<string> = new Set(),
): LoveGrup[] {
  const sira = (s: RaporSatiri) => rapor.satirlar.indexOf(s);
  const gruplar = dengelenenler(config)
    .filter((c) => !sabit.has(c.header))
    .map((c): LoveGrup => {
      const ad = c.header;
      const { kendi, gosterge } = satirlari(rapor, ad);
      const duzeyler = kendi.filter((s) => s.tur === "Duzey");
      const satirlar: LoveSatiri[] = [];
      if (duzeyler.length === 2) {
        // Çekirdek iki düzeyin ikisini de yazar; |SMD|'leri eşittir, ilki gösterilir.
        satirlar.push(loveSatiri(`${ad} · ${secenekAdi(duzeyler[0])}`, duzeyler[0], sira(duzeyler[0])));
      } else {
        for (const s of kendi) satirlar.push(loveSatiri(s.tur === "Duzey" ? secenekAdi(s) : ad, s, sira(s)));
      }
      for (const s of gosterge) satirlar.push(loveSatiri(`${ad} · eksik`, s, sira(s)));
      const tum = [...kendi, ...gosterge];
      const en = enBuyuk(tum);
      return {
        degisken: ad,
        tabaka: c.esit_dagit,
        katli: duzeyler.length > KATLAMA_DUZEY && !tum.some((s) => isaretli(s.smd)),
        duzeySayisi: duzeyler.length,
        maxSmd: en?.smd ?? null,
        maxSira: en === null ? null : sira(en),
        satirlar,
      };
    });
  return sirala(
    gruplar,
    (g) => g.tabaka,
    (g) => g.maxSmd,
  );
}

/** Denge grafiğinin özetinde en çok bu kadar satır yazılır (Görev 25). */
const OZET_EN_COK = 10;

/** Özetin bir satırı: grafikteki küçük farklı (▲) bir satır; değerler `grafik[sira]`'dan okunur. */
export type OzetSatiri = { etiket: string; deneyFazla: boolean; sira: number };

/**
 * `satirlar`: orantılı dağıtılmayan bilgilerin ilk 10 küçük farklı satırı; `kalan`: bunlardan
 * yazılmayanların sayısı; `yakin`: grafiğin öteki satırları (SMD'si tanımlı ve |SMD| < 0,1;
 * orantılı dağıtılanlarınki dahil); `orantiliFark`: orantılı dağıtılan bir bilgide ▲ var (Görev 24c:
 * bu satırlar özete girmez, yerlerine tek gri satır yazılır).
 */
export type GrafikOzeti = { satirlar: OzetSatiri[]; kalan: number; yakin: number; orantiliFark: boolean };

/** Özet satırının adı: "İl · İstanbul", "Yaş" ya da eksik göstergesinde "“Yaş” bilgisi boş olanlar". */
function ozetEtiketi(degisken: string, s: RaporSatiri | undefined): string {
  if (s?.tur === "Gosterge") return OZET_GOSTERGE_ETIKETI(degisken);
  if (s?.tur === "Duzey") return `${degisken} · ${secenekAdi(s)}`;
  return degisken;
}

/**
 * Denge grafiğinin özeti (Görev 25, seçenek C): grafikteki küçük farklı satırlar, grafikle aynı
 * sırada (`loveSatirlari`). Orantılı dağıtılan bilgilerin ▲ satırları özete girmez (Görev 24c);
 * ayrıntılı grafikte kendi başlıkları altında kalır. Başlık cümlesi de onları saymaz.
 */
export function grafikOzeti(gruplar: LoveGrup[], rapor: BalanceReport): GrafikOzeti {
  const farkli: OzetSatiri[] = [];
  let yakin = 0;
  let orantiliFark = false;
  for (const g of gruplar)
    for (const s of g.satirlar) {
      if (s.isaret && g.tabaka) orantiliFark = true;
      else if (s.isaret)
        farkli.push({ etiket: ozetEtiketi(g.degisken, rapor.satirlar[s.sira]), deneyFazla: (s.smd as number) > 0, sira: s.sira });
      else if (s.smd !== null && Number.isFinite(s.smd)) yakin++;
    }
  return {
    satirlar: farkli.slice(0, OZET_EN_COK),
    kalan: Math.max(0, farkli.length - OZET_EN_COK),
    yakin,
    orantiliFark,
  };
}

/** Türkçe sayı: ondalık virgül, binlik nokta, eksi "−"; `null` ya da sonlu değilse "—". */
export function sayiBicim(x: number | null, basamak: number): string {
  if (x === null || !Number.isFinite(x)) return "—";
  const metin = Math.abs(x).toFixed(basamak);
  const [tam, ondalik] = metin.split(".");
  const gruplu = tam.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const govde = ondalik === undefined ? gruplu : `${gruplu},${ondalik}`;
  const sifir = /^[0.,]*$/.test(govde);
  return x < 0 && !sifir ? "−" + govde : govde;
}

/** Love grafiği ekseninin yarı genişliği (tasarım §5.5.1): en az 0,2; daha büyük |SMD| varsa 0,05'in katına yuvarlanarak genişler. */
export function eksenSiniri(gruplar: LoveGrup[]): number {
  let en = 0;
  for (const g of gruplar)
    for (const s of g.satirlar) if (s.smd !== null && Number.isFinite(s.smd)) en = Math.max(en, Math.abs(s.smd));
  return en <= 0.2 ? 0.2 : Math.ceil(en / 0.05 - 1e-9) * 0.05;
}

/**
 * Eksen etiketi metni, işaretsiz (grafik aynalı, Görev 27: iki yanda da sıfırdan uzaklık): |v|;
 * 0,1'in katıysa 1, değilse 2 ondalık (ör. "0,45"); 0 için "0".
 */
export function eksenEtiketMetni(v: number): string {
  if (v === 0) return "0";
  const m = Math.abs(v);
  const onda = Math.abs(m * 10 - Math.round(m * 10)) < 1e-9 ? 1 : 2;
  return sayiBicim(m, onda);
}

/**
 * Grafiğin yanındaki Fark sütunu için çekirdeğin SMD metninin mutlak değeri (Görev 27): baştaki
 * "−" (U+2212) ya da "-" kalkar; sayı yeniden yuvarlanmaz. APA ve ayrıntılı tablo işaretli kalır.
 */
export function farkMutlak(metin: string): string {
  return metin.replace(/^[−-]/, "");
}

/**
 * Grafik satırının ekran okuyucu metni (Görev 27): işaretsiz Fark, yön sözle ve değerler. Yön çekirdeğin
 * SMD metninin (deney − kontrol) işaretinden: eksi → kontrol, artı → deney, sıfır → "iki grupta aynı".
 * Fark tanımsızsa ("—") "fark hesaplanamadı", yön yok. `adlar` [deney, kontrol] etiketleri; `degerler`
 * [deney, kontrol] çekirdek metinleri ("—" → "değer yok"), katlı başlık satırında `null`.
 */
export function grafikOkunan(
  ad: string,
  fark: string,
  adlar: [string, string],
  kucukFark: boolean,
  degerler: [string, string] | null,
): string {
  const mutlak = farkMutlak(fark);
  const tanimli = /\d/.test(mutlak);
  const yon = !tanimli
    ? null
    : /^[0.,]+$/.test(mutlak)
      ? GRAFIK_OKUNAN_AYNI
      : GRAFIK_METINLERI.yon(mutlak === fark ? adlar[0] : adlar[1]);
  const oku = (d: string) => (d === "—" ? GRAFIK_DEGER_YOK : d);
  return GRAFIK_OKUNAN(
    ad,
    tanimli ? mutlak : null,
    yon,
    kucukFark,
    degerler === null ? null : [adlar[0], oku(degerler[0]), adlar[1], oku(degerler[1])],
  );
}

/**
 * Love ekseni etiket değerleri: -sinir…sinir arasında adımın katları, 0 dahil.
 * Adım sinire göre 0,1 / 0,2 / 0,5; komşu etiket aralığı enAzAralikPx'ten küçükse bir üst kademe (en çok 5).
 */
export function eksenEtiketleri(sinir: number, genislikPx: number, enAzAralikPx = 40): number[] {
  const kademe = [0.1, 0.2, 0.5, 1, 2, 5];
  let i = sinir <= 0.3 ? 0 : sinir <= 1 ? 1 : 2;
  while (i < kademe.length - 1 && (genislikPx * kademe[i]) / (2 * sinir) < enAzAralikPx) i++;
  const adim = kademe[i];
  const yuvarla = (v: number) => Math.round(v * 1e10) / 1e10;
  const kBuyuk = Math.floor(sinir / adim + 1e-9);
  const sonuc: number[] = [];
  for (let k = -kBuyuk; k <= kBuyuk; k++) sonuc.push(k === 0 ? 0 : yuvarla(k * adim));
  if (sonuc.length < 3) {
    // Tek "0" etiketi bırakma: uçlar yeterince ayrıksa −sinir, 0, sinir.
    const uc = yuvarla(Math.round(sinir * 100) / 100);
    return genislikPx / 2 >= enAzAralikPx ? [-uc, 0, uc] : [0];
  }
  return sonuc;
}
