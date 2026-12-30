// Arayüz metinlerinin tipi (spec §2.2, karar 1). Her dil bu tipte bir nesnedir (`tr.ts`, `en.ts`);
// bir anahtar eksikse ya da fazlaysa `tsc` durur. İçinde sayı ya da ad geçen metinler kalıp
// işlevidir: her dil kendi kalıbını kendi yazar (parça birleştirmesi yok). Sayı alan işlevler
// sayıyı tekil–çoğul için alır ve kendi dilinde biçimler; yalnızca yazılan sayılar (tekil–çoğul
// gerekmeyen) biçimlenmiş metin olarak gelir. Sayı biçimi `sayi.ts`'tedir (`sayiBicimle`).
//
// Görev 7a kabuğu, küçük arayüz parçalarını ve Dosya, Gruplar, Oluşturuluyor ekranlarını; Görev
// 7b öteki ekranları, hata ve uyarı metinlerini ve modüllerdeki metinleri buraya taşıdı.
// İşaretlenen metinler arayüz parçasıyla sınırlıdır: `Parca[]` düz metin ve kalın (<b>) bölümler.
import type { AcceptanceProb } from '../tipler/cekirdek/AcceptanceProb.ts';
import type { Alfa } from '../tipler/cekirdek/Alfa.ts';
import type { HataKodu } from '../tipler/cekirdek/HataKodu.ts';
import type { MissingMethod } from '../tipler/cekirdek/MissingMethod.ts';
import type { TestTuru } from '../tipler/cekirdek/TestTuru.ts';
import type { WebKodu } from '../hatalar.ts';
import type { DILLER } from './dil.ts';

/** Metnin bir parçası: düz metin ya da kalın yazılan bölüm. */
export type Parca = string | { kalin: string };

/** Lisanslar penceresindeki üretilen bildirim metninin çerçevesi (`web/lisanslar/bildirim.ts`). */
export type LisansCercevesi = {
  /** Gömülü bileşenin etiketi: bileşen, içinde bulunduğu paket, sürümü ve lisansı. */
  gomuluEtiket: (kimlik: string, paket: string, surum: string, lisans: string) => string;
  telifMetinde: string;
  telifYok: string;
  /** Bölüm başlığı: sıra, lisans ve bileşen sayısı. */
  bolum: (sira: number, lisans: string, bilesen: number) => string;
  lisansMetni: string;
  /** Baştaki paragraf: sürüm ve bileşen sayısı. */
  giris: (surum: string, bilesen: number) => string;
  /**
   * Equiset'in kendi verdiği bileşen adları: Rust standart kitaplığı ve onun bir bölümü (yolu
   * belgede yazılmamışsa `yolsuzBolum`). Türkçe adlar bileşenin kimliğidir (elle kayıtlar ve
   * sıralama onlarla eşleşir); metne pencerenin dilindeki ad yazılır.
   */
  rustStd: string;
  rustStdBolum: (yol: string) => string;
  yolsuzBolum: string;
};

/**
 * Arayüzün dili: dil tablosundaki kodlar (`dil.ts`, `DILLER`); çekirdeğin `Dil` tipiyle aynı
 * değerler (`tipler/cekirdek/Dil.ts`).
 */
export type Dil = (typeof DILLER)[number]['kod'];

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
    /** Tam sayının bu dildeki yazımı (metin kümesi dışındaki kalıplar için). */
    sayi: (n: number) => string;
  };
  kabuk: {
    /** Adım göstergesinin noktalarındaki adlar (sırayla 1–5). */
    adimAdlari: readonly [string, string, string, string, string];
    adim: (n: number, toplam: number) => string;
    /**
     * Çark düğmesinin erişilebilir adı ve `title`'ı. "Ayarlar" değil: o sözcük çalışma ayarları için de geçer
     * (proje sahibi, 30 Aralık 2026).
     */
    temaVeDil: string;
    /** Ayarlar panelindeki tema satırının etiketi ve seçeneklerin adları. */
    tema: string;
    acik: string;
    koyu: string;
    /** Ayarlar panelindeki dil satırının etiketi (açılır listenin adı). */
    dil: string;
  };
  hataKutusu: {
    /** Teknik ayrıntının katlı bölümü. */
    ayrinti: string;
    /** Hata sınıfındaki kodun satırı (spec §7); yönlendirmede kod gösterilmez. */
    hataKodu: (kod: string) => string;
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
  /** Çekirdeğin işaretli düzeylerinin ve tabaka etiketlerinin görünen adları (spec §4.3). */
  deger: {
    diger: string;
    eksik: string;
    dogru: string;
    yanlis: string;
    /** Az kişili seçeneklerin birleşik tabakası. */
    azKisili: string;
    /** Az kişili seçeneklerin katıldığı tabaka; `etiket` katılınan tabakanın adı. */
    azKisiliArti: (etiket: string) => string;
    tumKatilimcilar: string;
    /** Atanmayanların Grup hücresi (grup adı olarak yasak). */
    atanmadi: string;
    /** Eksik göstergesi satırının adı; çekirdeğin `deger.gosterge`'si. */
    gosterge: (baslik: string) => string;
  };
  /**
   * Varsayılan grup adları (spec §12/4; çekirdekte `Metinler::grup`, `VARSAYILAN_ETIKETLER_TR`/`_EN`).
   * Bir dilin çiftine birebir eşit adlar varsayılan sayılır ve arayüzün diline uyar
   * (`varsayilanCiftMi`). İngilizce çift kesin (K6, proje sahibi 27 Aralık 2026).
   */
  grup: {
    varsayilanDeney: string;
    varsayilanKontrol: string;
  };
  /** Hata iletileri (tasarım §8). */
  hata: {
    /** Kod başına genel ileti. */
    metinler: Record<HataKodu | WebKodu, string>;
    /** Alanlardan kurulan iletiler (spec §6). */
    hucreSatirSutun: (satir: number, sutun: string) => string;
    hucreSatir: (satir: number) => string;
    ondalikCeliski: (sutun: string) => string;
    ondalikBelirsiz: (sutun: string) => string;
    grupCokKucuk: (nT: number, nC: number) => string;
    /**
     * `ESIK_ULASILAMAZ` (K1, proje sahibi 27 Aralık 2026): R0 `metinler.ESIK_ULASILAMAZ`; R1 eksik
     * göstergesi; R2 "Eksik" seçeneği; R3a başka bir seçenek ve 0,05'teki eşik yeter (`p05_yeter`);
     * R3b öteki durumlar. Çekirdeğin `Metinler::hata` satırlarıyla aynı (`tests/esik.rs`).
     */
    esikEksik: (sutun: string) => string;
    esikEksikSecenek: (sutun: string) => string;
    esikSecenekHassasiyet: (sutun: string, secenek: string) => string;
    /**
     * Görev 12b (proje sahibi, 27 Aralık 2026): engelleyen başka bilgiler de varsa R1–R3'ün sonuna
     * eklenen cümle; `liste` kurulmuş liste (`hatalar.ts`, uzunsa `uyari.listeKalan` ile kısalır).
     */
    esikDiger: (liste: string) => string;
    /** Görev 12b: `AZAMI_CEKIM_ASILDI`, çalışmanın hassasiyeti zaten 0,05 iken. */
    azamiCekim05: string;
    esikSecenek: (sutun: string, secenek: string) => string;
    grupBuyukluguAsimi: (nT: number, nC: number, toplam: number, n: number) => string;
    /**
     * `SAYFA_YOK` sonuç dosyasında (spec §4.5): görevin Türkçe ve İngilizce varsayılan adı (iki
     * dilde aynıysa `en` null); kalıp arayüzün dilindeki adı önce yazar.
     */
    sayfaYok: (trAd: string, enAd: string | null) => string;
    /**
     * `PARAMETRELER_BIRDEN_COK` (spec §4.2; K3): sayfaların adları (`HataAlanlari.sayfalar`),
     * `veListesi` ile kurulmuş.
     */
    parametrelerBirdenCok: (liste: string) => string;
  };
  /**
   * Web katmanının kendi hatalarının teknik ayrıntısı ("Ayrıntı" bölmesi). Çekirdeğin hatasında
   * ayrıntı çekirdekten iki dilde gelir.
   */
  teknik: {
    isIptal: string;
    atamaSuruyor: string;
    zamanAsimi: (ms: number) => string;
    /** Kapanmış istemci: kapanma nedeninin kodu ve ayrıntısı. */
    kullanilamaz: (kod: string, ayrinti: string) => string;
    sonucCozulemedi: (neden: string) => string;
    workerHatasi: string;
    yanitCozulemedi: string;
    analizYok: string;
  };
  /**
   * Uyarı metinleri (`hatalar.ts` `uyariMetni`). Listeler `hatalar.ts`'te bu kümenin parçalarıyla
   * kurulur (`ve`, `tirnak`, `satirKalan`, `listeKalan`); kalıplar kurulmuş listeyi metin olarak alır.
   */
  uyari: {
    /** Listenin son iki öğesi arasındaki bağlaç (boşluklarıyla). */
    ve: string;
    tirnak: (s: string) => string;
    /** İlk satırlar ve kalan satır sayısı. */
    satirKalan: (ilk: string, kalan: number) => string;
    /** İlk öğeler ve kalan öğe sayısı. */
    listeKalan: (ilk: string, kalan: number) => string;
    /**
     * Satır listeli kalıplar: `satirlar` kurulmuş liste, `satirSayisi` listedeki bütün satırların
     * sayısı (İngilizcede "row"/"rows"; proje sahibi, 27 Aralık 2026).
     */
    kimlikOrnegi: (deger: string, satirlar: string, satirSayisi: number) => string;
    /** `kalan`: yazılmayan değer sayısı (0 ise yazılmaz). */
    yinelenenKimlik: (sutun: string, ornekler: string, kalan: number) => string;
    sabitSutun: (sutun: string) => string;
    bosSutun: (sutun: string) => string;
    cokDuzeyli: (sutun: string, duzeySayisi: number) => string;
    nadirDuzey: (sutun: string, liste: string) => string;
    birlesikHucre: (bolgeSayisi: number) => string;
    hataliHucre: (sutun: string, satirlar: string, satirSayisi: number) => string;
    bosSatir: (n: number) => string;
    yinelenenBaslik: (baslik: string, yeniAd: string) => string;
    /** `sutun`: 1 tabanlı sütun sırası. */
    hataliBaslik: (sutun: number, yeniAd: string) => string;
    sayiOlmayanSatirlar: (sutun: string, satirlar: string, satirSayisi: number) => string;
    /** Okuma sırasında bilinen sayı ve örnek; `disarida`: "Gruplara alma" seçili. */
    sayiOlmayan: (sutun: string, sayi: number, ornek: string, tekDeger: boolean, disarida: boolean) => string;
    /** Grup adları yoksa `null`. */
    eksikNedeniyleDisarida: (sayi: number, deney: string | null, kontrol: string | null) => string;
    /** Az kişili seçenekler: liste, tek mi ve (varsa) katıldıkları tabakanın adı. */
    birlestirme: (liste: string, tek: boolean, ortak: string | null) => string;
    birlestirmeCoktu: string;
    /** Orantılı dağıtılamayan bilgilerin listesi ve sayısı (0: adsız). */
    tabakalamaKapali: (liste: string, sayi: number) => string;
    /** `durum`: orantılı dağıtım işledi, yalnız rastgele; başka her değer: bağlam yok. */
    olcutYok: (durum: 'baglamsiz' | 'orantili' | 'rastgele') => string;
    rankDusuk: string;
    sonluOlmayanIstatistik: (degisken: string) => string;
    kullanilmayanSutunUyarilari: (sutunSayisi: number, uyariSayisi: number) => string;
    kapaliSutunAtlandi: (sutun: string) => string;
  };
  /** Dosya ekranındaki örnek kart. */
  ornek: {
    baslik: string;
    devami: string;
    kurallar: readonly [string, string, string];
    indir: string;
  };
  /** Sonuç ekranındaki APA tablosu: dil seçenekleri ve kopyalama. */
  apaTablosu: {
    /** Sonuç'taki APA tablosu bölümünün başlığı (Görev 15). */
    baslik: string;
    dilGrubu: string;
    trVirgul: string;
    trNokta: string;
    en: string;
    kopyala: string;
    kopyalandi: string;
    /** Pano ve `execCommand` başarısızsa; tablo seçili kalır. */
    secildi: (kisayol: string) => string;
  };
  /** Denge grafiği ve özeti. */
  grafik: {
    hepsiYakin: string;
    /** `ogeler`: `uyari.ve` ile birleştirilmiş adlar. */
    disinda: (ogeler: string) => string;
    cokFark: (k: number) => string;
    karsilastirmaYok: string;
    secenekSayisi: (n: number) => string;
    eksik: string;
    yonerge: string;
    serit: string;
    eksenAdi: string;
    yon: (grup: string) => string;
    fark: string;
    tabloBaglantisi: string;
    grafikAdi: string;
    orantiliBilgiler: string;
    ozetDegerleri: (deneyAdi: string, deney: string, kontrolAdi: string, kontrol: string) => string;
    ozetGostergeEtiketi: (bilgi: string) => string;
    ozetYakin: (n: number) => string;
    ozetKalan: (n: number) => string;
    ozetOrantili: string;
    ayrintiliGrafik: string;
    /** ▲ ile başlar. */
    isaretAciklamasi: string;
    /**
     * Satırın ekran okuyucu metni (`model/sonuc.ts` `grafikOkunan`). `fark` tanımsızsa `null`;
     * `degerler` `okunanDegerler`'in metni ya da (katlı başlık satırında) `null`.
     */
    okunan: (ad: string, fark: string | null, yon: string | null, kucukFark: boolean, degerler: string | null) => string;
    okunanDegerler: (deneyAdi: string, deney: string, kontrolAdi: string, kontrol: string) => string;
    okunanAyni: string;
    degerYok: string;
  };
  /** Bilgiler ekranı. */
  bilgiler: {
    baslik: string;
    altSatir: string;
    turYardimi: string;
    anahtarDurumu: (acik: boolean) => string;
    esitDagitEtiketi: string;
    esitDagitYardimi: string;
    tumuDurumu: (acik: number, toplam: number) => string;
    tumunuAcKapa: string;
    kullanilamazTuru: string;
    secenekSayisi: (n: number) => string;
    sayi: string;
    turuDegistir: string;
    turuDegistirEtiketi: (baslik: string) => string;
    onayla: string;
    onaylaEtiketi: (baslik: string) => string;
    dengelensinEtiketi: (baslik: string) => string;
    kimlikBenzeriNedeni: string;
    tekDegerBos: (sutun: string, deger: string) => string;
    apaGosterEtiketi: string;
    cokSecenekBilgisi: (sutun: string, n: number) => string;
    sabitSutunAciklamasi: string;
    bosSutunAciklamasi: string;
    kapaliCeliski: (sutun: string) => string;
    rozetYeni: string;
    rozetGozden: string;
    /** Belirsiz ondalık ayırıcı sorusu: örneğin iki okunuşu ve Türkçe ekleri (`model/sayi-okunusu.ts`). */
    ondalikSorusu: (
      sutun: string,
      ornek: string,
      binlik: string,
      binlikEk: string,
      ondalik: string,
      ondalikEk: string,
    ) => string;
    /** Okunuş kurulamazsa genel soru (örnekli ya da örneksiz). */
    ondalikGenel: (sutun: string, ornek: string | undefined) => string;
    nokta: string;
    virgul: string;
    ayiriciGrubu: (baslik: string) => string;
    /** "Diğer" önerisi: seçenek sayısı, adları (virgülle) ve (birleştirilecekse) hedefin adı. */
    digerOnerisi: (sayi: number, duzeyler: string, hedef: string | null) => string;
    ayriTut: string;
    birlestir: string;
    sablonUygulandi: string;
    sablonYeni: (yeni: number) => Parca[];
    sablonGozden: (gozden: number) => Parca[];
    sablonYeniVeGozden: (yeni: number, gozden: number) => Parca[];
    /** `liste`: `uyari.veListesi` ile kurulmuş adlar. */
    sablonDosyadaYok: (liste: string) => string;
    /** `sayi`: listedeki seçenek sayısı (İngilizcede tekil–çoğul). */
    sablonDuzeyYok: (sutun: string, liste: string, sayi: number) => string;
    /** Şablonla dosya farklı kimlik önerdiğinde soru; `ek`ler Türkçe soru ekidir. */
    kimlikSorusu: (sablondaki: string, sablondakiEk: string, yeni: string, yeniEk: string) => string;
    kimlikEtiketi: string;
    kimlikDegistirEtiketi: string;
    degistir: string;
    kimlikYok: string;
    kimlikSecEtiketi: string;
    sec: string;
    kimlikSecimi: string;
    kimlikYokSecenegi: string;
  };
  /** Devam düğmesini engelleyen nedenler ve Gruplar alanlarının doğrulama metinleri. */
  denetim: {
    onceDosya: string;
    eslestiriliyor: string;
    belirsizSecim: (baslik: string) => string;
    celiskiOkunamiyor: (baslik: string) => string;
    gozdenOnayla: (n: number) => string;
    yeniOnayla: (n: number) => string;
    kimlikSecin: string;
    enAzBir: string;
    adBos: string;
    adYasak: (ad: string) => string;
    adlarAyni: string;
    adUzun: (sinir: number) => string;
    sayiAz: string;
    /** `kalan` biçimlenmemiş sayı (v0.3.1). */
    sayiToplam: (kalan: number) => string;
    tohumGecersiz: string;
  };
  /** Sonuç ekranı. */
  sonuc: {
    pNotu: string;
    testAdlari: Record<TestTuru, string>;
    kucukFark: string;
    dengeli: string;
    herkesteAyni: string;
    orantiliDagitildi: string;
    orantiliDagitilamadi: string;
    tabloBilgi: string;
    tabloSecenek: string;
    /** Ayrıntılı tablonun "Test" sütun başlığı (iki dilde aynı sözcük; Görev 15 izlemesi). */
    tabloTest: string;
    tabloEksik: string;
    grupSayilari: (deneyAdi: string, nT: number, kontrolAdi: string, nC: number) => string;
    disarida: (n: number) => string;
    excelIndir: string;
    indirildi: string;
    sablonKaydet: string;
    ayrintiliRapor: string;
    tablo: string;
    teknikOzet: string;
    /** Teknik özetin "p" öncesi ve "pₐ" sonrası (aradaki alt simge biçimlemedir). */
    teknikOzetBas: (m: string, a: string, r: number) => string;
    teknikOzetSon: (pA: string, cekim: number) => string;
    uyarilar: string;
    ayarlaraDon: string;
    yeniDosya: string;
    oneri: string;
    farkSayisal: (grup: string) => string;
    farkDuzey: (secenek: string, grup: string, a: string, b: string) => string;
    farkGosterge: (bilgi: string, grup: string, a: string, b: string) => string;
    olusturuldu: string;
    orantiliEkAramaYok: string;
    rastgele: string;
    gruplarDengeli: string;
    birFark: string;
    cokFark: (k: number) => string;
    eksikDokumu: (kisi: number, yuzde: string, liste: string) => string;
    eksikDokumuKalan: (n: number) => string;
    eksikDokumuCakisma: string;
    eksikDokumuRastgele: (n: number) => string;
    /** Tam sayı yüzde (1–100), dilin yazımıyla (Türkçede ekiyle: "%43'ü"). */
    yuzde: (y: number) => string;
    yuzdeBirdenAz: string;
    yuzdeDoksanDokuzdanFazla: string;
    alfaEtiketi: string;
    /** α'nın ekrandaki yazımı ("0,01"). */
    alfa: (alfa: Alfa) => string;
    alfaIndirmeNotu: (alfa: Alfa) => string;
    tekrarUyarisi: string;
    yeniDosyaSorusu: string;
    yeniDosyaSorusuAlfa: (alfa: Alfa) => string;
  };
  lisansCercevesi: LisansCercevesi;
};
