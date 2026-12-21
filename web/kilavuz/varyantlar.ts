// Kılavuz görselleri için örnek dosyanın bellekte türetilen yedi varyantı.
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
 * Ön test sütunu: kısa bir testin 0-8 arası puanları (satır i için i % 9), metin değil sayı; bir
 * miktar. Yalnız 9 farklı değer olduğu için (çekirdek: farklı değer > min(10, n/2) değilse ve
 * ≤ 20 ise kategori) program bunu "9 seçenek" olarak okur; kullanıcı "türü değiştir" ile "Sayı" yapar.
 */
export function turVaryanti(): VaryantDosyasi {
  const t = sutunEkle(ornek(), 'Ön test', (i) => i % 9);
  return xlsxDosyasi('equiset-ornek-tur.xlsx', t);
}

/**
 * turVaryanti'nin aynısı, ama Ön test Kimlik'ten hemen sonra (ikinci sütun). Şablon sütunları adla eşleştirir;
 * sıra yalnız Bilgiler listesindeki yerini değiştirir: sablon-bandi görseli bandı ve listenin ilk satırını alır
 * (v0.3.1'de satırlar yardım metinleriyle uzadığı için bütün liste 4. bölümün sonunda bir sayfaya yakın yer tutuyordu).
 */
export function turBastaVaryanti(): VaryantDosyasi {
  const t = ornek().map((s, r) => [s[0] ?? null, r === 0 ? 'Ön test' : (r - 1) % 9, ...s.slice(1)]);
  return xlsxDosyasi('equiset-ornek-tur-basta.xlsx', t);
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
 * v0.3.1'in iki satır iletisi için (Görev 18/20 ve 31a; yalnız metinler.json, görsel yok):
 * - Telefon: her satırda farklı, 10 basamaklı tam sayı (5320000000 + 7·i); kimlik benzeri, kapalı başlar ve
 *   satırda nedeni yazar;
 * - Burs: çift satırlarda "Evet", tek satırlarda boş; tek değer + boş hücre iletisi;
 * - Okul: 23 farklı yazı değeri ("Okul 1" … "Okul 23"), yinelenen; çok seçenekli sütun uyarısı (COK_DUZEYLI,
 *   SSS maddesi).
 */
export function ekVaryanti(): VaryantDosyasi {
  const t = sutunEkle(
    sutunEkle(
      sutunEkle(ornek(), 'Telefon', (i) => 5320000000 + 7 * i),
      'Burs',
      (i) => (i % 2 === 0 ? 'Evet' : null),
    ),
    'Okul',
    (i) => `Okul ${(i % 23) + 1}`,
  );
  return xlsxDosyasi('equiset-ornek-ek.xlsx', t);
}

/**
 * Başa "Öğrenci No" (1001, 1002, ...) eklenir, "Kimlik" sütunu kalır.
 * Şablonla yüklenirken kimlik sütunu çakışması sorusunu açar.
 */
export function kimlikVaryanti(): VaryantDosyasi {
  const t = ornek().map((s, r) => [r === 0 ? 'Öğrenci No' : 1001 + (r - 1), ...s]);
  return xlsxDosyasi('equiset-ornek-kimlik.xlsx', t);
}
