// Ekrandaki sayıların dile göre yazımı (spec §3): `Intl.NumberFormat` dil koduyla; eksi işareti
// iki dilde de "−" (U+2212).
import type { Dil } from './tipler.ts';

const YEREL: Record<Dil, string> = { tr: 'tr-TR', en: 'en-US' };

/**
 * `ondalik` verilirse tam o kadar basamak; verilmezse en çok 3. `yuzde`: `x` yüzde cinsindendir
 * (12,5 → "%12,5" / "12.5%"). Sıfıra yuvarlanan sayı işaretsizdir; sonlu olmayan "—".
 */
export function sayiBicimle(dil: Dil, x: number, secenek: { ondalik?: number; yuzde?: boolean } = {}): string {
  if (!Number.isFinite(x)) return '—';
  const { ondalik, yuzde } = secenek;
  // Yuvarlama `toFixed` iledir (v0.3.1'deki gibi); `Intl`'in kendi yuvarlaması yarım değerlerde ayrışır.
  const mutlak = ondalik === undefined ? Math.abs(x) : Number(Math.abs(x).toFixed(ondalik));
  const govde = new Intl.NumberFormat(
    YEREL[dil],
    ondalik === undefined ? {} : { minimumFractionDigits: ondalik, maximumFractionDigits: ondalik },
  ).format(mutlak);
  const yazi = !yuzde ? govde : dil === 'tr' ? `%${govde}` : `${govde}%`;
  return x < 0 && /[1-9]/.test(govde) ? `−${yazi}` : yazi;
}
