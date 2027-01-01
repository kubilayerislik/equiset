// Bilgiler ekranı testlerinin bellekte üretilen sentetik girdileri.
import { xlsxDosyasi, type Hucre } from '../xlsx-uret.ts';

const kimlik = (i: number) => `K${String(i + 1).padStart(3, '0')}`;
const CINSIYET = ['Kadın', 'Erkek'];

/** `Maaş`: "12.500" gibi belirsiz yazımlar; `Puan`: hem "3,5" hem "1.5" (çelişki). */
export function belirsizDosya() {
  const satirlar: Hucre[][] = [['Kimlik', 'Maaş', 'Puan', 'Cinsiyet']];
  for (let i = 0; i < 20; i++) {
    const maas = `${12 + i}.${String((500 + i * 37) % 1000).padStart(3, '0')}`;
    const puan = i % 2 === 0 ? `${i},5` : `${i}.5`;
    satirlar.push([kimlik(i), maas, puan, CINSIYET[i % 2]!]);
  }
  return xlsxDosyasi('belirsiz-ayirici.xlsx', satirlar);
}

/**
 * v0.1.0 fikstürünün (kimlik `Kimlik`) şablonuyla kullanılan dosya: ilk sütun `Öğrenci No`
 * kimlik önerilir. `kimlikKalsin` ise `Kimlik` sütunu da vardır (çakışma sorusu), değilse
 * yalnız yeniden adlandırılmış kimlik vardır.
 */
export function kimlikDosyasi(kimlikKalsin: boolean) {
  const baslik: Hucre[] = kimlikKalsin
    ? ['Öğrenci No', 'Kimlik', 'Yaş', 'Cinsiyet']
    : ['Öğrenci No', 'Yaş', 'Cinsiyet'];
  const satirlar: Hucre[][] = [baslik];
  for (let i = 0; i < 25; i++) {
    const yas = 18 + ((i * 7) % 40);
    satirlar.push(
      kimlikKalsin ? [1001 + i, kimlik(i), yas, CINSIYET[i % 2]!] : [1001 + i, yas, CINSIYET[i % 2]!],
    );
  }
  return xlsxDosyasi(kimlikKalsin ? 'kimlik-iki.xlsx' : 'kimlik-yeni-ad.xlsx', satirlar);
}

/**
 * Kimlik benzeri sütunlar (spec §13; sahte numaralar): `TC` (11 basamak) ve `Telefon` (10 basamak)
 * kapalı başlar ve tabloya alınmaz; `Gelir` (6 basamak) sıradan sayıdır.
 */
export function kimlikBenzeriDosyasi() {
  const satirlar: Hucre[][] = [['Kimlik', 'Yaş', 'TC', 'Telefon', 'Gelir']];
  for (let i = 0; i < 24; i++)
    satirlar.push([kimlik(i), 18 + ((i * 7) % 40), 10_000_000_000 + i * 7_919, 5_320_000_000 + i * 53, 100_000 + i * 1_013]);
  return xlsxDosyasi('kimlik-benzeri.xlsx', satirlar);
}

/**
 * 15 kişilik liste (spec §13 ek karar; açıkça sahte değerler): `Ad soyad`, `E-posta` ve `Telefon`
 * ("+90 …") her değeri farklı seçenektir, kapalı başlar ve tabloya alınmaz. `Cinsiyet` (3 seçenek) ve
 * `Ön test` (0–8) etkilenmez. `satirSayisi` 25 olursa aynı sütunlar kullanılamaz olur.
 */
export function kimlikBenzeriSecenekDosyasi(satirSayisi = 15) {
  const satirlar: Hucre[][] = [['Kimlik', 'Ad soyad', 'E-posta', 'Telefon', 'Cinsiyet', 'Ön test']];
  for (let i = 0; i < satirSayisi; i++)
    satirlar.push([
      kimlik(i),
      `Sahte Kişi${i} Deneme${i}`,
      `sahte${i}@ornek.invalid`,
      `+90 555 000 ${String(Math.floor(i / 10)).padStart(2, '0')} ${String((i % 10) + 10)}`,
      ['Kadın', 'Erkek', 'Diğer'][i % 3]!,
      i % 9,
    ]);
  return xlsxDosyasi('kimlik-benzeri-secenek.xlsx', satirlar);
}

/** `Gelir`: sayılar, ama 3 satırda "bilinmiyor"; kimlik ve cinsiyet sütunları da var. */
export function bilinmiyorDosyasi() {
  const satirlar: Hucre[][] = [['Kimlik', 'Gelir', 'Cinsiyet']];
  for (let i = 0; i < 20; i++) {
    const gelir: Hucre = i === 2 || i === 7 || i === 11 ? 'bilinmiyor' : 1000 + i * 137;
    satirlar.push([kimlik(i), gelir, CINSIYET[i % 2]!]);
  }
  return xlsxDosyasi('bilinmiyor.xlsx', satirlar);
}

/**
 * `Not`: hiç değer yok (şema `BOS_SUTUN`); `Gönüllü`: tek dolu seçenek ve boş hücreler (herkeste
 * aynı sayılmaz, açılabilir).
 */
export function bosSutunluDosya() {
  const satirlar: Hucre[][] = [['Kimlik', 'Yaş', 'Not', 'Gönüllü']];
  for (let i = 0; i < 24; i++) satirlar.push([kimlik(i), 18 + ((i * 7) % 40), null, i % 3 === 0 ? null : 'Evet']);
  return xlsxDosyasi('bos-sutunlu.xlsx', satirlar);
}

/** `Şube`: herkeste aynı değer (şema `SABIT_SUTUN`); v0.1.0 şablonu bu sütunu açık tutar. */
export function sabitSutunluDosya() {
  const satirlar: Hucre[][] = [['Kimlik', 'Yaş', 'Şube']];
  for (let i = 0; i < 24; i++) satirlar.push([kimlik(i), 18 + ((i * 7) % 40), 'A']);
  return xlsxDosyasi('sabit-sutunlu.xlsx', satirlar);
}

/**
 * Görev 31a: `Burs` tek değer (“Evet”) ve boş hücreler; `Kulüp` iki değer ve boş hücreler; `Şube`
 * herkeste aynı, boşsuz.
 */
export function tekDegerBosDosyasi() {
  const satirlar: Hucre[][] = [['Kimlik', 'Yaş', 'Burs', 'Kulüp', 'Şube']];
  for (let i = 0; i < 24; i++) {
    const kulup: Hucre = i % 4 === 0 ? null : i % 2 === 0 ? 'Satranç' : 'Müzik';
    satirlar.push([kimlik(i), 18 + ((i * 7) % 40), i % 3 === 0 ? null : 'Evet', kulup, 'A']);
  }
  return xlsxDosyasi('tek-deger-bos.xlsx', satirlar);
}
