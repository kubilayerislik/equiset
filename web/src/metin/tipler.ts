// Arayüz metinlerinin tipi (spec §2.2, karar 1). Her dil bu tipte bir nesnedir (`tr.ts`, `en.ts`);
// bir anahtar eksikse ya da fazlaysa `tsc` durur. İçinde sayı ya da ad geçen metinler kalıp
// işlevidir: her dil kendi kalıbını kendi yazar (parça birleştirmesi yok). Sayı alan işlevler
// sayıyı tekil–çoğul için alır ve kendi dilinde biçimler; yalnızca yazılan sayılar (tekil–çoğul
// gerekmeyen) biçimlenmiş metin olarak gelir. Sayı biçimi Görev 8'de dile bağlanır.
//
// Bu görevde (7a) kabuk, küçük arayüz parçaları ve Dosya, Gruplar, Oluşturuluyor ekranları
// buradadır; öteki ekranlar ve modüller Görev 7b'de taşınır.
import type { AcceptanceProb } from '../tipler/cekirdek/AcceptanceProb.ts';
import type { MissingMethod } from '../tipler/cekirdek/MissingMethod.ts';

/** Arayüzün dili; çekirdeğin `Dil` tipiyle aynı değerler (`tipler/cekirdek/Dil.ts`). */
export type Dil = 'tr' | 'en';

/** Seçenekli ayarın adı ve seçilince altında görünen açıklaması. */
export type SecenekMetni = { ad: string; aciklama: string };

export type Metinler = {
  /** Birden çok ekranda aynı olan metinler. */
  ortak: {
    iptal: string;
    vazgec: string;
    geri: string;
    devam: string;
    /** Geçen süre; `n` biçimlenmiş sayı. */
    saniye: (n: string) => string;
  };
  kabuk: {
    /** Adım göstergesinin noktalarındaki adlar (sırayla 1–5). */
    adimAdlari: readonly [string, string, string, string, string];
    adim: (n: number, toplam: number) => string;
    /** Dil düğmesinin erişilebilir adı. */
    dil: string;
    /** Tema düğmesinin erişilebilir adı. */
    gorunum: string;
    acikTema: string;
    koyuTema: string;
  };
  hataKutusu: {
    /** Teknik ayrıntının katlı bölümü. */
    ayrinti: string;
  };
  lisanslar: {
    baglanti: string;
    baslik: string;
    aciklama: string;
    bolge: string;
    kapat: string;
  };
  yeniDosyaOnayi: {
    /** Pencerenin erişilebilir adı ve geçme düğmesi. */
    gec: string;
  };
  dosya: {
    baslik: string;
    altBaslik: string;
    okunuyor: string;
    okunuyorEtiketi: string;
    ozet: (kisi: number, bilgi: number) => string;
    sayfa: (ad: string) => string;
    sayfaDegistir: string;
    degistir: string;
    sayfaSecimi: string;
    baslikSatiri: (n: number) => string;
    baslikSatiriDegistir: string;
    baslikSatiriGirdisi: string;
    baskaDosya: string;
    birak: string;
    birakAlt: string;
    yerelKalir: string;
    sablonKullanilacak: (ad: string) => string;
    sablonKullan: string;
  };
  gruplar: {
    baslik: string;
    kisiHesaplaniyor: string;
    kisiHesaplanamadi: string;
    /** `eksik`: yalnız "Gruplara alma" seçiliyken, bilgisi eksik olduğu için dışarıda kalanlar. */
    kisiSayisi: (kalan: number, eksik: number | null) => string;
    kalanKisi: (n: number) => string;
    herkesAlinacak: string;
    hazirlaniyor: string;
    grupAdiEtiketi: (sira: 0 | 1) => string;
    grupSayisiEtiketi: (sira: 0 | 1) => string;
    esitBol: string;
    gelismis: string;
    hassasiyetBasligi: string;
    hassasiyetEtiketi: string;
    hassasiyetler: Record<AcceptanceProb, SecenekMetni>;
    eksikBasligi: string;
    eksikYontemleri: Record<MissingMethod, SecenekMetni>;
    tohumBasligi: string;
    kopyala: string;
    yeniSayi: string;
    kopyalandi: string;
    tohumAciklamasi: string;
    sablonKaydet: string;
    olustur: string;
  };
  olusturuluyor: {
    hazirlaniyor: string;
    olusturuluyor: string;
    ayrintilar: string;
    /** `enIyi` biçimlenmiş sayı. */
    denemeler: (n: number, enIyi: string) => string;
  };
};
