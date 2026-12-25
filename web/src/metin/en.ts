// İngilizce arayüz metinleri. Taslak / draft: buradaki bütün metinler taslaktır; kesin metinleri
// proje sahibi verir (plan Görev 12). Tekil–çoğul her kalıp işlevinin içinde çözülür.
import type { Metinler } from './tipler.ts';

// Sayı biçimi Görev 8'de dile bağlanır (`sayiBicimle`); o zamana kadar tam sayılar İngilizce
// basamak ayırıcısıyla yazılır.
const sayi = (n: number) => n.toLocaleString('en-US');
const kisi = (n: number) => `${sayi(n)} ${n === 1 ? 'person' : 'people'}`;

export const en: Metinler = {
  ortak: {
    iptal: 'Cancel',
    vazgec: 'Cancel',
    geri: 'Back',
    devam: 'Continue',
    saniye: (n) => `${n} s`,
  },
  kabuk: {
    adimAdlari: ['File', 'Variables', 'Groups', 'Creating', 'Result'],
    adim: (n, toplam) => `Step ${n} of ${toplam}`,
    dil: 'Language',
    gorunum: 'Appearance',
    acikTema: 'Light theme',
    koyuTema: 'Dark theme',
  },
  hataKutusu: {
    ayrinti: 'Details',
  },
  lisanslar: {
    baglanti: 'Licenses',
    baslik: 'Third-party licenses',
    aciklama:
      'Copyright notices and license texts of the third-party software included in Equiset. License texts are in their original language.',
    bolge: 'License texts',
    kapat: 'Close',
  },
  yeniDosyaOnayi: {
    gec: 'Switch to a new file',
  },
  dosya: {
    baslik: 'Choose your participant list',
    altBaslik: 'Excel file (xlsx, xls, xlsb, ods).',
    okunuyor: 'Reading the file…',
    okunuyorEtiketi: 'Reading the file',
    ozet: (k, bilgi) => `${kisi(k)} · ${sayi(bilgi)} ${bilgi === 1 ? 'variable' : 'variables'}`,
    sayfa: (ad) => `Sheet: ${ad}`,
    sayfaDegistir: 'Change sheet',
    degistir: 'change',
    sayfaSecimi: 'Sheet',
    baslikSatiri: (n) => `Header row: ${n}`,
    baslikSatiriDegistir: 'Change header row',
    baslikSatiriGirdisi: 'Header row',
    baskaDosya: 'Another file',
    birak: 'Drop the file here',
    birakAlt: 'or click to choose',
    yerelKalir: 'The file does not leave your computer.',
    sablonKullanilacak: (ad) => `✓ The settings of a previous run will be used (${ad}).`,
    sablonKullan: 'Use the settings of a previous run',
  },
  gruplar: {
    baslik: 'Groups',
    kisiHesaplaniyor: 'Counting people…',
    kisiHesaplanamadi: 'The number of people could not be counted.',
    kisiSayisi: (kalan, eksik) =>
      eksik === null
        ? `${kisi(kalan)} can be assigned to groups.`
        : `${kisi(kalan)} can be assigned to groups. (${kisi(eksik)} with missing information will not be assigned.)`,
    kalanKisi: (n) => `${kisi(n)} will not be assigned to any group (chosen at random).`,
    herkesAlinacak: 'Everyone will be assigned to a group.',
    hazirlaniyor: 'Preparing…',
    grupAdiEtiketi: (sira) => `Name of the ${sira === 0 ? 'first' : 'second'} group`,
    grupSayisiEtiketi: (sira) => `Number of people in the ${sira === 0 ? 'first' : 'second'} group`,
    esitBol: 'Split equally',
    gelismis: 'Advanced',
    hassasiyetBasligi: 'Balance strictness (pₐ)',
    hassasiyetEtiketi: 'Balance strictness',
    hassasiyetler: {
      '0.05': { ad: '0.05', aciklama: 'Looks for an assignment as balanced as the most balanced 5% of random assignments.' },
      '0.01': { ad: '0.01', aciklama: 'Looks for an assignment as balanced as the most balanced 1% of random assignments.' },
      '0.001': {
        ad: '0.001',
        aciklama: 'Looks for an assignment as balanced as the most balanced 0.1% of random assignments.',
      },
    },
    eksikBasligi: 'People with missing information',
    eksikYontemleri: {
      mean_indicator: {
        ad: 'Include',
        aciklama:
          'Missing numbers are filled in with the mean; missing options are kept separately as “Missing”. Everyone can be assigned to groups.',
      },
      exclude_rows: {
        ad: 'Exclude',
        aciklama: 'People with missing information are not assigned to groups; they are marked “Not assigned” in Excel.',
      },
    },
    tohumBasligi: 'Seed',
    kopyala: 'Copy',
    yeniSayi: 'New seed',
    kopyalandi: 'Copied.',
    tohumAciklamasi:
      'The same file, the same settings and the same seed always give the same groups. The seed is written to the Excel file.',
    sablonKaydet: 'Save settings as a template',
    olustur: 'Create groups',
  },
  olusturuluyor: {
    hazirlaniyor: 'Preparing the file…',
    olusturuluyor: 'Creating balanced groups…',
    ayrintilar: 'Details',
    denemeler: (n, enIyi) => `${sayi(n)} ${n === 1 ? 'attempt' : 'attempts'} made · best value ${enIyi}`,
  },
};
