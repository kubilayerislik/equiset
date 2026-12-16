// Kılavuz görselleri için örnek dosyanın bellekte türetilen beş varyantı.
// Hiçbiri diske yazılmaz; rastgelelik ve saat yok, her çağrı aynı baytları üretir.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { xlsxDosyasi, type Hucre } from '../e2e/xlsx-uret.ts';
import { ilkSayfayiOku } from './xlsx-oku.ts';

export const ORNEK_YOLU = fileURLToPath(new URL('../../testdata/equiset-ornek.xlsx', import.meta.url));

export interface VaryantDosyasi {
  name: string;
  mimeType: string;
  buffer: Buffer;
}

function ornek(): Hucre[][] {
  return ilkSayfayiOku(readFileSync(ORNEK_YOLU));
}

/** Başlık dışındaki her satır için `f(i)` ile (i: veri satırı, 0'dan) bir sütun ekler. */
function sutunEkle(satirlar: Hucre[][], baslik: string, f: (i: number) => Hucre): Hucre[][] {
  return satirlar.map((s, r) => [...s, r === 0 ? baslik : f(r - 1)]);
}

/**
 * Gelir sütunu: hep üç basamaklı tek ayırıcı ("12.125"); nokta binlik mi ondalık mı belli olmaz.
 * Ekranda ondalık ayırıcı sorusunu açar.
 */
export function ondalikVaryanti(): VaryantDosyasi {
  const t = sutunEkle(ornek(), 'Gelir', (i) => `${12 + (i % 9)}.${String((i * 125) % 1000).padStart(3, '0')}`);
  return xlsxDosyasi('equiset-ornek-ondalik.xlsx', t);
}

/**
 * Sınıf sütunu: metin değil, 1-4 arası sayılar; sayıyla kodlanmış kategori.
 * Program bu sütun için "Sayı" türünü önerir, kullanıcı türü değiştirebilir.
 */
export function turVaryanti(): VaryantDosyasi {
  const t = sutunEkle(ornek(), 'Sınıf', (i) => 1 + (i % 4));
  return xlsxDosyasi('equiset-ornek-tur.xlsx', t);
}

/**
 * İl sütunundaki iki satır tek kişilik değere çevrilir (Kars, Artvin); her biri %5'in altında.
 * Ekranda "Diğer" grubuna toplanan küçük kategoriler görünür.
 */
export function digerVaryanti(): VaryantDosyasi {
  const t = ornek().map((s) => [...s]);
  t[2]![4] = 'Kars';
  t[3]![4] = 'Artvin';
  return xlsxDosyasi('equiset-ornek-diger.xlsx', t);
}

/**
 * Şube sütunu: her satırda "Merkez"; tek değerli sütun.
 * Ekranda sabit sütun uyarısı çıkar, sütun dengelemeden dışarıda kalır.
 */
export function sabitVaryanti(): VaryantDosyasi {
  const t = sutunEkle(ornek(), 'Şube', () => 'Merkez');
  return xlsxDosyasi('equiset-ornek-sabit.xlsx', t);
}

/**
 * Başa "Öğrenci No" (1001, 1002, ...) eklenir, "Kimlik" sütunu kalır.
 * Şablonla yüklenirken kimlik sütunu çakışması sorusunu açar.
 */
export function kimlikVaryanti(): VaryantDosyasi {
  const t = ornek().map((s, r) => [r === 0 ? 'Öğrenci No' : 1001 + (r - 1), ...s]);
  return xlsxDosyasi('equiset-ornek-kimlik.xlsx', t);
}
