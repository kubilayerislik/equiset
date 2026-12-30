// Kılavuz görselleri için örnek dosyanın bellekte türetilen yedi varyantı.
// Hiçbiri diske yazılmaz; rastgelelik ve saat yok, her çağrı aynı baytları üretir.
// İki dil (Görev 16): Türkçe kılavuz Türkçe örnek dosyadan (equiset-ornek.xlsx), İngilizce kılavuz İngilizce örnek
// dosyadan (equiset-sample.xlsx; metin tablosu `dis:ornek.icerik`) türer. Eklenen sütunların adları ve değerleri
// dile göre `VARYANT_ADLARI`ndadır; satırlar, sayılar ve sütun sırası iki dilde aynıdır.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import type { KilavuzDili } from './dil.ts';
import { xlsxDosyasi, type Hucre } from '../e2e/xlsx-uret.ts';
import { ilkSayfayiOku } from './xlsx-oku.ts';

export const ORNEK_YOLLARI: Record<KilavuzDili, string> = {
  tr: fileURLToPath(new URL('../../testdata/equiset-ornek.xlsx', import.meta.url)),
  en: fileURLToPath(new URL('../../testdata/equiset-sample.xlsx', import.meta.url)),
};
export const ORNEK_YOLU = ORNEK_YOLLARI.tr;

/** Örnek dosyanın sütunları ve varyantların eklediği sütunların adları ve değerleri. */
export type VaryantAdlari = {
  /** Varyant dosyalarının adındaki önek ("equiset-ornek" → "equiset-ornek-tur.xlsx"). */
  onek: string;
  /** Örnek dosyanın adı (Dosya ekranındaki kartta görünür). */
  ornekDosyasi: string;
  kimlik: string;
  yas: string;
  cinsiyet: string;
  ogrenim: string;
  il: string;
  onTest: string;
  gelir: string;
  sube: string;
  subeDegeri: string;
  ogrenciNo: string;
  telefon: string;
  burs: string;
  bursDegeri: string;
  okul: string;
  /** "Diğer" önerisini açan iki tek kişilik il. */
  nadirIller: [string, string];
};

export const VARYANT_ADLARI: Record<KilavuzDili, VaryantAdlari> = {
  tr: {
    onek: 'equiset-ornek',
    ornekDosyasi: 'equiset-ornek.xlsx',
    kimlik: 'Kimlik',
    yas: 'Yaş',
    cinsiyet: 'Cinsiyet',
    ogrenim: 'Öğrenim',
    il: 'İl',
    onTest: 'Ön test',
    gelir: 'Gelir',
    sube: 'Şube',
    subeDegeri: 'Merkez',
    ogrenciNo: 'Öğrenci No',
    telefon: 'Telefon',
    burs: 'Burs',
    bursDegeri: 'Evet',
    okul: 'Okul',
    nadirIller: ['Kars', 'Artvin'],
  },
  en: {
    onek: 'equiset-sample',
    ornekDosyasi: 'equiset-sample.xlsx',
    kimlik: 'ID',
    yas: 'Age',
    cinsiyet: 'Gender',
    ogrenim: 'Education',
    il: 'City',
    onTest: 'Pretest',
    gelir: 'Income',
    sube: 'Branch',
    subeDegeri: 'Main',
    ogrenciNo: 'Student No',
    telefon: 'Phone',
    burs: 'Scholarship',
    bursDegeri: 'Yes',
    okul: 'School',
    nadirIller: ['Kars', 'Artvin'],
  },
};

export interface VaryantDosyasi {
  name: string;
  mimeType: string;
  buffer: Buffer;
}

function ornek(dil: KilavuzDili): Hucre[][] {
  return ilkSayfayiOku(readFileSync(ORNEK_YOLLARI[dil]));
}

/** Başlık dışındaki her satır için `f(i)` ile (i: veri satırı, 0'dan) bir sütun ekler. */
function sutunEkle(satirlar: Hucre[][], baslik: string, f: (i: number) => Hucre): Hucre[][] {
  return satirlar.map((s, r) => [...s, r === 0 ? baslik : f(r - 1)]);
}

const dosyaAdi = (dil: KilavuzDili, ek: string): string => `${VARYANT_ADLARI[dil].onek}-${ek}.xlsx`;

/**
 * Gelir sütunu: hep üç basamaklı tek ayırıcı ("12.125"); nokta binlik mi ondalık mı belli olmaz.
 * Ekranda ondalık ayırıcı sorusunu açar.
 */
export function ondalikVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const t = sutunEkle(
    ornek(dil),
    VARYANT_ADLARI[dil].gelir,
    (i) => `${12 + (i % 9)}.${String((i * 125) % 1000).padStart(3, '0')}`,
  );
  return xlsxDosyasi(dosyaAdi(dil, 'ondalik'), t);
}

/**
 * Ön test sütunu: kısa bir testin 0-8 arası puanları (satır i için i % 9), metin değil sayı; bir
 * miktar. Yalnız 9 farklı değer olduğu için (çekirdek: farklı değer > min(10, n/2) değilse ve
 * ≤ 20 ise kategori) program bunu "9 seçenek" olarak okur; kullanıcı "türü değiştir" ile "Sayı" yapar.
 */
export function turVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const t = sutunEkle(ornek(dil), VARYANT_ADLARI[dil].onTest, (i) => i % 9);
  return xlsxDosyasi(dosyaAdi(dil, 'tur'), t);
}

/**
 * turVaryanti'nin aynısı, ama Ön test Kimlik'ten hemen sonra (ikinci sütun). Şablon sütunları adla eşleştirir;
 * sıra yalnız Bilgiler listesindeki yerini değiştirir: sablon-bandi görseli bandı ve listenin ilk satırını alır
 * (v0.3.1'de satırlar yardım metinleriyle uzadığı için bütün liste 4. bölümün sonunda bir sayfaya yakın yer tutuyordu).
 */
export function turBastaVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const t = ornek(dil).map((s, r) => [s[0] ?? null, r === 0 ? VARYANT_ADLARI[dil].onTest : (r - 1) % 9, ...s.slice(1)]);
  return xlsxDosyasi(dosyaAdi(dil, 'tur-basta'), t);
}

/**
 * İl sütunundaki iki satır tek kişilik değere çevrilir (Kars, Artvin); her biri %5'in altında.
 * Ekranda "Diğer" grubuna toplanan küçük kategoriler görünür.
 */
export function digerVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const t = ornek(dil).map((s) => [...s]);
  const [a, b] = VARYANT_ADLARI[dil].nadirIller;
  t[2]![4] = a;
  t[3]![4] = b;
  return xlsxDosyasi(dosyaAdi(dil, 'diger'), t);
}

/**
 * Şube sütunu: her satırda "Merkez"; tek değerli sütun.
 * Ekranda sabit sütun uyarısı çıkar, sütun dengelemeden dışarıda kalır.
 */
export function sabitVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const a = VARYANT_ADLARI[dil];
  const t = sutunEkle(ornek(dil), a.sube, () => a.subeDegeri);
  return xlsxDosyasi(dosyaAdi(dil, 'sabit'), t);
}

/**
 * v0.3.1'in iki satır iletisi için (Görev 18/20 ve 31a; yalnız metinler.json, görsel yok):
 * - Telefon: her satırda farklı, 10 basamaklı tam sayı (5320000000 + 7·i); kimlik benzeri, kapalı başlar ve
 *   satırda nedeni yazar;
 * - Burs: çift satırlarda "Evet", tek satırlarda boş; tek değer + boş hücre iletisi;
 * - Okul: 23 farklı yazı değeri ("Okul 1" … "Okul 23"), yinelenen; çok seçenekli sütun uyarısı (COK_DUZEYLI,
 *   SSS maddesi).
 */
export function ekVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const a = VARYANT_ADLARI[dil];
  const t = sutunEkle(
    sutunEkle(
      sutunEkle(ornek(dil), a.telefon, (i) => 5320000000 + 7 * i),
      a.burs,
      (i) => (i % 2 === 0 ? a.bursDegeri : null),
    ),
    a.okul,
    (i) => `${a.okul} ${(i % 23) + 1}`,
  );
  return xlsxDosyasi(dosyaAdi(dil, 'ek'), t);
}

/**
 * Başa "Öğrenci No" (1001, 1002, ...) eklenir, "Kimlik" sütunu kalır.
 * Şablonla yüklenirken kimlik sütunu çakışması sorusunu açar.
 */
export function kimlikVaryanti(dil: KilavuzDili = 'tr'): VaryantDosyasi {
  const t = ornek(dil).map((s, r) => [r === 0 ? VARYANT_ADLARI[dil].ogrenciNo : 1001 + (r - 1), ...s]);
  return xlsxDosyasi(dosyaAdi(dil, 'kimlik'), t);
}
