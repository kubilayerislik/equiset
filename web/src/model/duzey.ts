// Çekirdeğin yapı olarak gönderdiği düzeylerin ve tabaka etiketlerinin görünen adları (spec §4.3).
// Arayüz metni kendi kurar; çekirdeğin metnini ayrıştırmaz. Adlar metin kümesinin `deger`
// grubundadır (Türkçesi çekirdeğin `Metinler::deger` metinleriyle, v0.3.1'dekilerle aynı);
// metin kümesi verilmezse Türkçe.
import type { Duzey } from "../tipler/cekirdek/Duzey.ts";
import type { TabakaEtiketi } from "../tipler/cekirdek/TabakaEtiketi.ts";
import type { Metinler } from "../metin/tipler.ts";
import { tr } from "../metin/tr.ts";

/** Az kişili seçeneklerin birleşik tabakasının Türkçe adı (`TabakaEtiketi` `"kucuk"`). */
export const KUCUKLER = tr.deger.azKisili;
/** Çok sütunlu tabaka etiketinde düzeylerin ayırıcısı (çekirdek `ETIKET_AYIRICI`). */
const AYIRICI = " × ";

/** Düzeyin görünen adı: verideki değer olduğu gibi, işaretli düzey arayüzün metniyle. */
export function duzeyAdi(d: Duzey, m: Metinler = tr): string {
  return typeof d === "string" ? d : m.deger[d.ozel];
}

/** İki düzey aynı mı (yapıca). */
export function duzeyEsit(a: Duzey, b: Duzey): boolean {
  return typeof a === "string" || typeof b === "string" ? a === b : a.ozel === b.ozel;
}

/** Tabaka etiketinin görünen adı. */
export function tabakaEtiketiAdi(e: TabakaEtiketi, m: Metinler = tr): string {
  const ad = (d: Duzey) => duzeyAdi(d, m);
  if (e === "tum") return m.deger.tumKatilimcilar;
  if (e === "kucuk") return m.deger.azKisili;
  if ("kucuk_arti" in e) return m.deger.azKisiliArti(e.kucuk_arti.map(ad).join(AYIRICI));
  return e.degerler.map(ad).join(AYIRICI);
}

/** İki tabaka etiketi aynı mı (yapıca). */
export function tabakaEtiketiEsit(a: TabakaEtiketi, b: TabakaEtiketi): boolean {
  if (typeof a === "string" || typeof b === "string") return a === b;
  const da = "kucuk_arti" in a ? a.kucuk_arti : a.degerler;
  const db = "kucuk_arti" in b ? b.kucuk_arti : b.degerler;
  return ("kucuk_arti" in a) === ("kucuk_arti" in b) && da.length === db.length && da.every((d, i) => duzeyEsit(d, db[i]!));
}
