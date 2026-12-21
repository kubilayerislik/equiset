import type { Alfa } from "../tipler/cekirdek/Alfa.ts";

const AYRILMIS = /^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$/i;

/** Tasarım §6.4: girdi adından güvenli dosya adı gövdesi üretir. */
export function adTemizle(dosyaAdi: string): string {
  const nokta = dosyaAdi.lastIndexOf(".");
  return govdeTemizle(nokta > 0 ? dosyaAdi.slice(0, nokta) : dosyaAdi);
}

/** `adTemizle`'nin uzantı ayıklamayan kısmı: yasak karakterler, uç boşluk ve noktalar, uzunluk. */
function govdeTemizle(govde: string): string {
  let ad = govde.replace(/[\\/:*?"<>|\u0000-\u001f\u007f]/g, "_");
  ad = ad.replace(/^[\s.]+|[\s.]+$/g, "").replace(/_+/g, "_");
  if (ad.length > 100) {
    ad = ad.slice(0, 100);
    const son = ad.charCodeAt(99);
    if (son >= 0xd800 && son <= 0xdbff) ad = ad.slice(0, 99); // yarım vekil çifti
    ad = ad.replace(/[\s.]+$/, "");
  }
  if (ad === "" || /^_+$/.test(ad)) return "liste";
  return AYRILMIS.test(ad) ? `${ad}_` : ad;
}

const iki = (n: number): string => String(n).padStart(2, "0");

/**
 * Sonuç Excel dosyasının adı; adı yalnızca bu işlev üretir. Tarih, `createdAtMs`'in yerel saat
 * dilimindeki günüdür. Spec §6.1 "Dosya adı" (proje sahibi, 17 Aralık 2026): α 0,05'te ad eksizdir;
 * başka α'da `-alfa-0.01` ya da `-alfa-0.001` eklenir (ekte virgül değil nokta). Ek, temizlenip
 * kısaltılan gövdeden sonra gelir, kısaltmadan etkilenmez.
 */
export function sonucDosyaAdi(girdiAdi: string, createdAtMs: number, alfa: Alfa): string {
  const t = new Date(createdAtMs);
  const ek = alfa === "0.05" ? "" : `-alfa-${alfa}`;
  return `equiset-sonuc-${adTemizle(girdiAdi)}-${t.getFullYear()}-${iki(t.getMonth() + 1)}-${iki(t.getDate())}${ek}.xlsx`;
}

/** Aracın sonuç dosyası adına yazdığı α ekleri (`sonucDosyaAdi`); 0,05'te ek yoktur. */
const ARAC_ALFA_EKI = /-alfa-(0\.01|0\.001)$/;

/**
 * Analiz Excel dosyasının adı (v0.5.0 spec §4.1 madde 7; proje sahibi, 19 Aralık 2026):
 * - sonuç dosyasının kökü (`.xlsx` uzantısı atılmış ad) aracın yazdığı `-alfa-X` ekiyle bitiyorsa ek
 *   atılır; denge α'sı atamayı etkilemez. Ek kökün sonunda değilse ada dokunulmaz;
 * - kökten sonra `-analiz-<sütun>` gelir; sütun adı `adTemizle` gibi güvenli karakterlere
 *   çevrilir, ama uzantı ayıklanmaz ("Puan 1.5" korunur; Görev 11 kararı 6);
 * - analiz α'sı 0,01 ise sona `-alfa-0.01` eklenir.
 */
export function analizDosyaAdi(sonucDosyaAdi: string, sutun: string, alfa: "0.05" | "0.01"): string {
  const kok = sonucDosyaAdi.replace(/\.xlsx$/i, "").replace(ARAC_ALFA_EKI, "");
  const ek = alfa === "0.05" ? "" : `-alfa-${alfa}`;
  return `${kok}-analiz-${govdeTemizle(sutun)}${ek}.xlsx`;
}

/** Şablonun (JSON) adı α'ya bağlı değildir (spec §6.1). */
export function sablonDosyaAdi(girdiAdi: string): string {
  return `equiset-ayarlar-${adTemizle(girdiAdi)}.json`;
}
