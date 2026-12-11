// Sonuç ekranının modeli: bilgi başına hüküm, durum başlığı, Love grafiği satırları (tasarım §5.5, §5.5.1).
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { BalanceReport } from "../tipler/cekirdek/BalanceReport.ts";
import type { ColumnSpec } from "../tipler/cekirdek/ColumnSpec.ts";
import type { KriterOzeti } from "../tipler/cekirdek/KriterOzeti.ts";
import type { RaporSatiri } from "../tipler/cekirdek/RaporSatiri.ts";
import type { Uyari } from "../tipler/cekirdek/Uyari.ts";

/** |SMD| bu değerden küçük değilse "küçük fark" (çekirdekteki `SMD_ESIGI`). */
const SMD_ESIGI = 0.1;
/** Bu sayıdan fazla düzeyli değişkenler Love grafiğinde katlı başlar. */
const KATLAMA_DUZEY = 8;

const ONERI =
  "Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara birebir eşit dağıt” seçeneğini kullanın.";

export type BilgiDurumu = {
  degisken: string;
  durum: "dengeli" | "kucuk_fark";
  tabaka: "yok" | "etkin" | "cokmus";
  aciklama: string | null;
  birlestirme: string | null;
};

export type Hukum = { baslik: string; tur: "iyi" | "dikkat" | "notr"; alt: string | null };

export type LoveSatiri = { etiket: string; smd: number | null; isaret: boolean };

export type LoveGrup = {
  degisken: string;
  tabaka: boolean;
  katli: boolean;
  /** Raporda bu bilginin düzey satırı sayısı (sayısalda 0); 2'den çoksa grafikte başlık satırı olur. */
  duzeySayisi: number;
  /** En büyük |SMD|'li satırın (işaretli) SMD'si; hiçbiri tanımlı değilse `null`. */
  maxSmd: number | null;
  satirlar: LoveSatiri[];
};

function isaretli(smd: number | null): boolean {
  return smd !== null && Math.abs(smd) >= SMD_ESIGI;
}

/** Dengelenen bilgiler (sayısal, kategorik, tabaka), yapılandırma sırasıyla. */
function dengelenenler(config: AllocationConfig): ColumnSpec[] {
  return config.columns.filter(
    (c) => c.role === "numeric" || c.role === "categorical" || c.role === "stratum",
  );
}

/** Bir bilginin rapor satırları: kendi satırları ve eksik göstergesi ("Eksik: <ad>"). */
function satirlari(rapor: BalanceReport, ad: string): { kendi: RaporSatiri[]; gosterge: RaporSatiri[] } {
  return {
    kendi: rapor.satirlar.filter((s) => s.tur !== "Gosterge" && s.degisken === ad),
    gosterge: rapor.satirlar.filter((s) => s.tur === "Gosterge" && s.degisken === "Eksik: " + ad),
  };
}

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

function aciklama(s: RaporSatiri, adlar: [string, string]): string {
  const deneyFazla = (s.smd as number) > 0;
  const grup = deneyFazla ? adlar[0] : adlar[1];
  const [a, b] = deneyFazla
    ? [oranOf(s, "deney"), oranOf(s, "kontrol")]
    : [oranOf(s, "kontrol"), oranOf(s, "deney")];
  let ilk: string;
  if (s.tur === "Sayisal") ilk = `${grup} grubunda biraz daha yüksek.`;
  else if (s.tur === "Duzey")
    ilk = `“${s.duzey ?? ""}” seçeneği ${grup} grubunda biraz daha fazla (${yuzde(a)} / ${yuzde(b)}).`;
  else ilk = `Bu bilgisi boş olan kişiler ${grup} grubunda biraz daha fazla (${yuzde(a)} / ${yuzde(b)}).`;
  return `${ilk} ${ONERI}`;
}

const tirnak = (s: string) => `“${s}”`;

/** "“A”, “B” ve “C”" */
function liste(ogeler: string[]): string {
  const t = ogeler.map(tirnak);
  if (t.length <= 1) return t.join("");
  return t.slice(0, -1).join(", ") + " ve " + t[t.length - 1];
}

/** Çekirdeğin birleşik tabaka etiketleri (crates/core/src/strata.rs `ETIKET_KUCUK`). */
const KUCUKLER = "Küçük tabakalar";
const KUCUKLER_ARTI = KUCUKLER + " + ";

/**
 * `TABAKA_BIRLESTIRILDI` uyarısının Sonuç ekranındaki düz cümlesi ("tabaka" kelimesi geçmez).
 * Hedef "Küçük tabakalar": az kişili seçenekler kendi aralarında birleşti. Hedef
 * "Küçük tabakalar + X": az kişili seçenekler X'e katıldı; çekirdek X'i `ozgun`'un sonuna da
 * yazar, ama X'te az kişi olduğu söylenmez. Başka hedef (çökmede "Tüm katılımcılar") → `null`.
 */
export function birlestirmeMetni(u: { ozgun: string[]; hedef: string }): string | null {
  let kucukler = u.ozgun;
  let ortak: string | null = null;
  if (u.hedef.startsWith(KUCUKLER_ARTI)) {
    ortak = u.hedef.slice(KUCUKLER_ARTI.length);
    const i = kucukler.lastIndexOf(ortak);
    if (i >= 0) kucukler = [...kucukler.slice(0, i), ...kucukler.slice(i + 1)];
  } else if (u.hedef !== KUCUKLER) {
    return null;
  }
  if (kucukler.length === 0) return null;
  const tek = kucukler.length === 1;
  const neden = `${liste(kucukler)} ${tek ? "seçeneğinde" : "seçeneklerinde"} az kişi olduğu için`;
  if (ortak !== null) return `${neden} ${tirnak(ortak)} ile birlikte eşit dağıtıldı.`;
  return tek
    ? `${neden} bu seçenek ayrı olarak eşit dağıtıldı.`
    : `${neden} bu seçenekler birlikte eşit dağıtıldı.`;
}

export function bilgiDurumlari(
  rapor: BalanceReport,
  config: AllocationConfig,
  uyarilar: Uyari[],
  adlar: [string, string],
): BilgiDurumu[] {
  const cokmus = uyarilar.some((u) => u.kod === "TABAKALAMA_KAPALI");
  const birlesme = uyarilar
    .flatMap((u) => (u.kod === "TABAKA_BIRLESTIRILDI" ? [birlestirmeMetni(u) ?? ""] : []))
    .filter((m) => m !== "")
    .join(" ");
  const ogeler = dengelenenler(config).map((c) => {
    const { kendi, gosterge } = satirlari(rapor, c.header);
    const en = enBuyuk([...kendi, ...gosterge]);
    const tabakaMi = c.role === "stratum";
    const fark = !tabakaMi && en !== null && isaretli(en.smd);
    const d: BilgiDurumu = {
      degisken: c.header,
      durum: fark ? "kucuk_fark" : "dengeli",
      tabaka: tabakaMi ? (cokmus ? "cokmus" : "etkin") : "yok",
      aciklama: fark && en !== null ? aciklama(en, adlar) : null,
      birlestirme: tabakaMi && !cokmus && birlesme !== "" ? birlesme : null,
    };
    return { d, smd: en?.smd ?? null };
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
        ? "Seçilen bilgiler birebir eşit dağıtıldı; ek denge araması yapılmadı."
        : "Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı.",
    };
  }
  const k = durumlar.filter((d) => d.durum === "kucuk_fark").length;
  if (k === 0) return { baslik: "● Gruplar dengeli", tur: "iyi", alt: null };
  if (k === 1) return { baslik: "▲ Bir bilgide küçük fark var", tur: "dikkat", alt: null };
  return { baslik: `▲ ${k} bilgide küçük fark var`, tur: "dikkat", alt: null };
}

function loveSatiri(etiket: string, s: RaporSatiri): LoveSatiri {
  return { etiket, smd: s.smd, isaret: isaretli(s.smd) };
}

export function loveSatirlari(rapor: BalanceReport, config: AllocationConfig): LoveGrup[] {
  const gruplar = dengelenenler(config).map((c): LoveGrup => {
    const ad = c.header;
    const { kendi, gosterge } = satirlari(rapor, ad);
    const duzeyler = kendi.filter((s) => s.tur === "Duzey");
    const satirlar: LoveSatiri[] = [];
    if (duzeyler.length === 2) {
      // Çekirdek iki düzeyin ikisini de yazar; |SMD|'leri eşittir, ilki gösterilir.
      satirlar.push(loveSatiri(`${ad} · ${duzeyler[0].duzey ?? ""}`, duzeyler[0]));
    } else {
      for (const s of kendi) satirlar.push(loveSatiri(s.tur === "Duzey" ? (s.duzey ?? "") : ad, s));
    }
    for (const s of gosterge) satirlar.push(loveSatiri(`${ad} · eksik`, s));
    const tum = [...kendi, ...gosterge];
    return {
      degisken: ad,
      tabaka: c.role === "stratum",
      katli: duzeyler.length > KATLAMA_DUZEY && !tum.some((s) => isaretli(s.smd)),
      duzeySayisi: duzeyler.length,
      maxSmd: enBuyuk(tum)?.smd ?? null,
      satirlar,
    };
  });
  return sirala(
    gruplar,
    (g) => g.tabaka,
    (g) => g.maxSmd,
  );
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
