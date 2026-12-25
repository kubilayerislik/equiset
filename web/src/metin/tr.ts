// Türkçe arayüz metinleri. v0.3.1'deki metinlerle harfiyen aynıdır (Türkçe e2e testleri değişmeden
// geçer); yalnızca ekranlardan buraya taşındı.
import type { Metinler } from './tipler.ts';

const sayi = (n: number) => n.toLocaleString('tr-TR');

export const tr: Metinler = {
  ortak: {
    iptal: 'İptal',
    vazgec: 'Vazgeç',
    geri: 'Geri',
    devam: 'Devam',
    saniye: (n) => `${n} sn`,
  },
  kabuk: {
    adimAdlari: ['Dosya', 'Bilgiler', 'Gruplar', 'Oluşturuluyor', 'Sonuç'],
    adim: (n, toplam) => `Adım ${n} / ${toplam}`,
    dil: 'Dil',
    gorunum: 'Görünüm',
    acikTema: 'Açık tema',
    koyuTema: 'Koyu tema',
  },
  hataKutusu: {
    ayrinti: 'Ayrıntı',
  },
  lisanslar: {
    baglanti: 'Lisanslar',
    baslik: 'Üçüncü taraf lisansları',
    aciklama:
      'Equiset’in içinde yer alan üçüncü taraf yazılımların telif bildirimleri ve lisans metinleri. Lisans metinleri özgün dilindedir.',
    bolge: 'Lisans metinleri',
    kapat: 'Kapat',
  },
  yeniDosyaOnayi: {
    gec: 'Yeni dosyaya geç',
  },
  dosya: {
    baslik: 'Katılımcı listenizi seçin',
    altBaslik: 'Excel dosyası (xlsx, xls, xlsb, ods).',
    okunuyor: 'Dosya okunuyor…',
    okunuyorEtiketi: 'Dosya okunuyor',
    ozet: (kisi, bilgi) => `${sayi(kisi)} kişi · ${sayi(bilgi)} bilgi`,
    sayfa: (ad) => `Sayfa: ${ad}`,
    sayfaDegistir: 'Sayfa değiştir',
    degistir: 'değiştir',
    sayfaSecimi: 'Sayfa',
    baslikSatiri: (n) => `Başlık satırı: ${n}`,
    baslikSatiriDegistir: 'Başlık satırı değiştir',
    baslikSatiriGirdisi: 'Başlık satırı',
    baskaDosya: 'Başka dosya',
    birak: 'Dosyayı buraya bırakın',
    birakAlt: 'ya da tıklayıp seçin',
    yerelKalir: 'Dosya bilgisayarınızdan çıkmaz.',
    sablonKullanilacak: (ad) => `✓ Önceki çalışmanın ayarları kullanılacak (${ad}).`,
    sablonKullan: 'Önceki bir çalışmanın ayarlarını kullan',
  },
  gruplar: {
    baslik: 'Gruplar',
    kisiHesaplaniyor: 'Kişi sayısı hesaplanıyor…',
    kisiHesaplanamadi: 'Kişi sayısı hesaplanamadı.',
    kisiSayisi: (kalan, eksik) =>
      eksik === null
        ? `${sayi(kalan)} kişi gruplara ayrılabilir.`
        : `${sayi(kalan)} kişi gruplara ayrılabilir. (Bilgisi eksik ${sayi(eksik)} kişi gruplara alınmayacak.)`,
    kalanKisi: (n) => `${sayi(n)} kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir).`,
    herkesAlinacak: 'Herkes bir gruba alınacak.',
    hazirlaniyor: 'Hazırlanıyor…',
    grupAdiEtiketi: (sira) => `${sira === 0 ? 'Birinci' : 'İkinci'} grubun adı`,
    grupSayisiEtiketi: (sira) => `${sira === 0 ? 'Birinci' : 'İkinci'} grubun kişi sayısı`,
    esitBol: 'Eşit böl',
    gelismis: 'Gelişmiş',
    hassasiyetBasligi: 'Denge hassasiyeti (pₐ)',
    hassasiyetEtiketi: 'Denge hassasiyeti',
    // Proje sahibi, 14 Aralık 2026: seçenek adı yalnızca sayısal değer (ondalık virgüllü);
    // açıklama seçilen değere göre.
    hassasiyetler: {
      '0.05': { ad: '0,05', aciklama: "Rastgele atamaların en dengeli %5'i kadar dengeli bir atama aranır." },
      '0.01': { ad: '0,01', aciklama: "Rastgele atamaların en dengeli %1'i kadar dengeli bir atama aranır." },
      '0.001': { ad: '0,001', aciklama: "Rastgele atamaların en dengeli %0,1'i kadar dengeli bir atama aranır." },
    },
    eksikBasligi: 'Bilgisi eksik kişiler',
    eksikYontemleri: {
      mean_indicator: {
        ad: 'Gruplara al',
        aciklama:
          'Eksik sayılar ortalamayla tamamlanır; eksik seçenekler “Eksik” olarak ayrı tutulur. Herkes gruplara alınabilir.',
      },
      exclude_rows: {
        ad: 'Gruplara alma',
        aciklama: "Bilgisi eksik kişiler gruplara alınmaz; Excel'de “Atanmadı” olarak işaretlenir.",
      },
    },
    tohumBasligi: 'Başlangıç sayısı',
    kopyala: 'Kopyala',
    yeniSayi: 'Yeni sayı',
    kopyalandi: 'Kopyalandı.',
    tohumAciklamasi:
      'Aynı dosya, aynı ayarlar ve aynı sayı her zaman aynı grupları verir. Bu sayı Excel dosyasına yazılır.',
    sablonKaydet: 'Ayarları şablon olarak kaydet',
    olustur: 'Grupları oluştur',
  },
  olusturuluyor: {
    hazirlaniyor: 'Dosya hazırlanıyor…',
    olusturuluyor: 'Dengeli gruplar oluşturuluyor…',
    ayrintilar: 'Ayrıntılar',
    denemeler: (n, enIyi) => `${sayi(n)} deneme yapıldı · en iyi değer ${enIyi}`,
  },
};
