const AYRILMIS = /^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$/i;

/** Tasarım §6.4: girdi adından güvenli dosya adı gövdesi üretir. */
export function adTemizle(dosyaAdi: string): string {
  const nokta = dosyaAdi.lastIndexOf(".");
  let ad = nokta > 0 ? dosyaAdi.slice(0, nokta) : dosyaAdi;
  ad = ad.replace(/[\\/:*?"<>|\u0000-\u001f\u007f]/g, "_");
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

/** Tarih, `createdAtMs`'in yerel saat dilimindeki günüdür. */
export function sonucDosyaAdi(girdiAdi: string, createdAtMs: number): string {
  const t = new Date(createdAtMs);
  return `equiset-sonuc-${adTemizle(girdiAdi)}-${t.getFullYear()}-${iki(t.getMonth() + 1)}-${iki(t.getDate())}.xlsx`;
}

export function sablonDosyaAdi(girdiAdi: string): string {
  return `equiset-ayarlar-${adTemizle(girdiAdi)}.json`;
}
