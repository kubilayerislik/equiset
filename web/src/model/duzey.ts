// Çekirdeğin yapı olarak gönderdiği düzeylerin ve tabaka etiketlerinin görünen adları (spec §4.3).
// Arayüz metni kendi kurar; çekirdeğin Türkçe metnini ayrıştırmaz. Adlar çekirdeğin
// `Metinler::deger` Türkçe metinleriyle aynıdır (v0.3.1'deki metinler); dile göre seçim Görev 7a'da.
import type { Duzey } from "../tipler/cekirdek/Duzey.ts";
import type { TabakaEtiketi } from "../tipler/cekirdek/TabakaEtiketi.ts";

type OzelDuzey = Exclude<Duzey, string>["ozel"];

/** İşaretli düzeylerin görünen adları. */
const OZEL_ADLAR: Record<OzelDuzey, string> = {
  diger: "Diğer",
  eksik: "Eksik",
  dogru: "DOĞRU",
  yanlis: "YANLIŞ",
};

/** Az kişili seçeneklerin birleşik tabakasının adı (`TabakaEtiketi` `"kucuk"`). */
export const KUCUKLER = "Az kişili seçenekler";
/** Tek tabakanın adı (`"tum"`). */
const TUM_KATILIMCILAR = "Tüm katılımcılar";
/** Çok sütunlu tabaka etiketinde düzeylerin ayırıcısı (çekirdek `ETIKET_AYIRICI`). */
const AYIRICI = " × ";

/** Düzeyin görünen adı: verideki değer olduğu gibi, işaretli düzey arayüzün metniyle. */
export function duzeyAdi(d: Duzey): string {
  return typeof d === "string" ? d : OZEL_ADLAR[d.ozel];
}

/** İki düzey aynı mı (yapıca). */
export function duzeyEsit(a: Duzey, b: Duzey): boolean {
  return typeof a === "string" || typeof b === "string" ? a === b : a.ozel === b.ozel;
}

/** Tabaka etiketinin görünen adı. */
export function tabakaEtiketiAdi(e: TabakaEtiketi): string {
  if (e === "tum") return TUM_KATILIMCILAR;
  if (e === "kucuk") return KUCUKLER;
  if ("kucuk_arti" in e) return `${KUCUKLER} + ${e.kucuk_arti.map(duzeyAdi).join(AYIRICI)}`;
  return e.degerler.map(duzeyAdi).join(AYIRICI);
}

/** İki tabaka etiketi aynı mı (yapıca). */
export function tabakaEtiketiEsit(a: TabakaEtiketi, b: TabakaEtiketi): boolean {
  if (typeof a === "string" || typeof b === "string") return a === b;
  const da = "kucuk_arti" in a ? a.kucuk_arti : a.degerler;
  const db = "kucuk_arti" in b ? b.kucuk_arti : b.degerler;
  return ("kucuk_arti" in a) === ("kucuk_arti" in b) && da.length === db.length && da.every((d, i) => duzeyEsit(d, db[i]!));
}
