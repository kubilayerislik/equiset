import type { Alfa } from "../tipler/cekirdek/Alfa.ts";
import type { Dil } from "../metin/tipler.ts";

const AYRILMIS = /^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$/i;

/**
 * Dosya adlarının dile bağlı parçaları (K11, proje sahibi 27 Aralık 2026; metin tablosu bölüm 8).
 * Adlar ASCII'dir; arayüzün dilinde kurulur.
 */
const AD_PARCALARI: Record<
  Dil,
  { sonuc: string; ayarlar: string; alfa: string; bos: string; analiz: string }
> = {
  tr: { sonuc: "equiset-sonuc", ayarlar: "equiset-ayarlar", alfa: "alfa", bos: "liste", analiz: "analiz" },
  en: { sonuc: "equiset-result", ayarlar: "equiset-settings", alfa: "alpha", bos: "list", analiz: "analysis" },
};

/** Tasarım §6.4: girdi adından güvenli dosya adı gövdesi üretir; ad boş kalırsa dilin yedek adı. */
export function adTemizle(dosyaAdi: string, dil: Dil = "tr"): string {
  const nokta = dosyaAdi.lastIndexOf(".");
  return govdeTemizle(nokta > 0 ? dosyaAdi.slice(0, nokta) : dosyaAdi, dil);
}

/**
 * `adTemizle`'nin uzantı ayıklamayan kısmı: yasak karakterler, uç boşluk ve noktalar, uzunluk;
 * ad boş kalırsa dilin yedek adı.
 */
function govdeTemizle(govde: string, dil: Dil = "tr"): string {
  let ad = govde.replace(/[\\/:*?"<>|\u0000-\u001f\u007f]/g, "_");
  ad = ad.replace(/^[\s.]+|[\s.]+$/g, "").replace(/_+/g, "_");
  if (ad.length > 100) {
    ad = ad.slice(0, 100);
    const son = ad.charCodeAt(99);
    if (son >= 0xd800 && son <= 0xdbff) ad = ad.slice(0, 99); // yarım vekil çifti
    ad = ad.replace(/[\s.]+$/, "");
  }
  if (ad === "" || /^_+$/.test(ad)) return AD_PARCALARI[dil].bos;
  return AYRILMIS.test(ad) ? `${ad}_` : ad;
}

const iki = (n: number): string => String(n).padStart(2, "0");

/**
 * Sonuç Excel dosyasının adı; adı yalnızca bu işlev üretir. Tarih, `createdAtMs`'in yerel saat
 * dilimindeki günüdür. Spec §6.1 "Dosya adı" (proje sahibi, 17 Aralık 2026): α 0,05'te ad eksizdir;
 * başka α'da `-alfa-0.01` ya da `-alfa-0.001` eklenir (ekte virgül değil nokta; İngilizcede
 * `-alpha-…`). Ek, temizlenip kısaltılan gövdeden sonra gelir, kısaltmadan etkilenmez.
 */
export function sonucDosyaAdi(girdiAdi: string, createdAtMs: number, alfa: Alfa, dil: Dil = "tr"): string {
  const p = AD_PARCALARI[dil];
  const t = new Date(createdAtMs);
  const ek = alfa === "0.05" ? "" : `-${p.alfa}-${alfa}`;
  return `${p.sonuc}-${adTemizle(girdiAdi, dil)}-${t.getFullYear()}-${iki(t.getMonth() + 1)}-${iki(t.getDate())}${ek}.xlsx`;
}

/**
 * Aracın sonuç dosyası adına yazdığı α ekleri (`sonucDosyaAdi`), iki dilde (`AD_PARCALARI`:
 * `-alfa-`, `-alpha-`); 0,05'te ek yoktur.
 */
const ARAC_ALFA_EKI = new RegExp(
  `-(${AD_PARCALARI.tr.alfa}|${AD_PARCALARI.en.alfa})-(0\\.01|0\\.001)$`,
);

/**
 * Analiz Excel dosyasının adı (v0.5.0 spec §4.1 madde 7; proje sahibi, 19 Aralık 2026):
 * - sonuç dosyasının kökü (`.xlsx` uzantısı atılmış ad) aracın yazdığı `-alfa-X` ya da (İngilizce
 *   sonuç dosyasında) `-alpha-X` ekiyle bitiyorsa ek atılır; denge α'sı atamayı etkilemez. Ek kökün
 *   sonunda değilse ada dokunulmaz;
 * - kökten sonra `-analiz-<sütun>` (İngilizcede `-analysis-<sütun>`) gelir; sütun adı `adTemizle`
 *   gibi güvenli karakterlere çevrilir, ama uzantı ayıklanmaz ("Puan 1.5" korunur; Görev 11
 *   kararı 6);
 * - analiz α'sı 0,01 ise sona `-alfa-0.01` (İngilizcede `-alpha-0.01`) eklenir.
 *
 * Dile bağlı parçalar indirme anındaki arayüz dilindedir (Görev 20d; proje sahibi, 2 Ocak 2027).
 */
export function analizDosyaAdi(sonucDosyaAdi: string, sutun: string, alfa: "0.05" | "0.01", dil: Dil): string {
  const p = AD_PARCALARI[dil];
  const kok = sonucDosyaAdi.replace(/\.xlsx$/i, "").replace(ARAC_ALFA_EKI, "");
  const ek = alfa === "0.05" ? "" : `-${p.alfa}-${alfa}`;
  return `${kok}-${p.analiz}-${govdeTemizle(sutun, dil)}${ek}.xlsx`;
}

/** Şablonun (JSON) adı α'ya bağlı değildir (spec §6.1). */
export function sablonDosyaAdi(girdiAdi: string, dil: Dil = "tr"): string {
  return `${AD_PARCALARI[dil].ayarlar}-${adTemizle(girdiAdi, dil)}.json`;
}
