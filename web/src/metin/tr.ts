// Türkçe arayüz metinleri. v0.3.1'deki metinlerle harfiyen aynıdır (Türkçe e2e testleri değişmeden
// geçer); yalnızca ekranlardan buraya taşındı.
import type { Alfa } from '../tipler/cekirdek/Alfa.ts';
import { sayiBicimle } from './sayi.ts';
import type { Metinler } from './tipler.ts';

const sayi = (n: number) => sayiBicimle('tr', n);
const tirnak = (s: string) => `“${s}”`;
/** α'nın ekrandaki yazımı: "0,01". */
const alfaMetni = (alfa: Alfa) => sayiBicimle('tr', Number(alfa));
const AZ_KISILI = 'Az kişili seçenekler';
const RUST_STD = 'Rust standart kitaplığı';
const HUCRE_SINIRI = "Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin.";
const DENGE_BULUNAMADI = 'Yeterince dengeli gruplar bulunamadı.';

export const tr: Metinler = {
  ortak: {
    iptal: 'İptal',
    vazgec: 'Vazgeç',
    geri: 'Geri',
    devam: 'Devam',
    saniye: (n) => `${n} sn`,
    sayi,
  },
  kabuk: {
    adimAdlari: ['Dosya', 'Bilgiler', 'Gruplar', 'Oluşturuluyor', 'Sonuç'],
    adim: (n, toplam) => `Adım ${n} / ${toplam}`,
    temaVeDil: 'Tema ve dil',
    tema: 'Tema',
    acik: 'Açık',
    koyu: 'Koyu',
    dil: 'Dil',
  },
  hataKutusu: {
    ayrinti: 'Ayrıntı',
    // Spec §7 (Görev 9).
    hataKodu: (kod) => `Hata kodu: ${kod}`,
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
  // Görev 7b: aşağıdakiler hatalar.ts, metinler-v031.ts, model/ ve ekranlardan taşındı (harfiyen).
  deger: {
    // Çekirdeğin `Metinler::deger` Türkçe metinleriyle aynı.
    diger: 'Diğer',
    eksik: 'Eksik',
    dogru: 'DOĞRU',
    yanlis: 'YANLIŞ',
    azKisili: AZ_KISILI,
    azKisiliArti: (etiket) => `${AZ_KISILI} + ${etiket}`,
    tumKatilimcilar: 'Tüm katılımcılar',
    atanmadi: 'Atanmadı',
    gosterge: (baslik) => `Eksik: ${baslik}`,
  },
  grup: {
    varsayilanDeney: 'Deney',
    varsayilanKontrol: 'Kontrol',
  },
  hata: {
    metinler: {
      // Çekirdek kodları
      OKUNAMADI: 'Dosya okunamadı. Dosyanın açılabilen bir Excel dosyası olduğunu denetleyip yeniden seçin.',
      BOS_DOSYA: 'Dosya boş. İçinde veri olan bir dosya seçin.',
      YAZILAMADI: 'Sonuç dosyası oluşturulamadı. Yeniden deneyin; sorun sürerse sayfayı yenileyin.',
      SAYFA_YOK: 'Seçilen sayfa dosyada bulunamadı. Dosyayı yeniden seçip sayfayı listeden seçin.',
      BASLIK_SATIRI_GECERSIZ:
        'Başlık satırı olarak seçilen satır sayfadaki verinin dışında kalıyor. Başlıkların bulunduğu satırı seçin.',
      SUTUN_YAPILANDIRMASI_UYUMSUZ:
        'Dosyadaki sütunlar ayarlarla uyuşmuyor; dosya ayarlar yapıldıktan sonra değişmiş olabilir. Dosyayı yeniden seçip ayarları denetleyin.',
      BIRDEN_FAZLA_KIMLIK: 'Birden fazla sütun kimlik olarak seçilmiş. Yalnızca bir sütunu kimlik olarak bırakın.',
      GRUP_BUYUKLUGU_ASIMI: 'İki grubun toplamı gruplara alınabilecek kişi sayısını aşıyor. Grup büyüklüklerini azaltın.',
      GRUP_COK_KUCUK: 'Her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın.',
      AZAMI_CEKIM_ASILDI: `${DENGE_BULUNAMADI} Denge hassasiyetini “0,05” yapın. Sorun sürerse az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin.`,
      KABUL_YOK: `${DENGE_BULUNAMADI} Denge hassasiyetini “0,05” yapıp yeniden deneyin.`,
      GECERSIZ_YAPILANDIRMA: 'Ayarlardan biri geçersiz. Başlangıç sayısını ve diğer ayarları denetleyin.',
      ONDALIK_AYIRICI_CELISKI:
        'Bir sütunda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.',
      ONDALIK_AYIRICI_BELIRSIZ:
        'Bir sütundaki sayılarda ondalık ayırıcının nokta mı virgül mü olduğu anlaşılamadı. Sütunun ayarından birini seçin.',
      DEGISKEN_SAYISI_COK_FAZLA:
        'Dengelenecek bilgi sayısı çok fazla. Bazı bilgileri kapatın ya da çok seçenekli sütunlarda az kişili seçenekleri birleştirin.',
      MATRIS_COK_BUYUK: 'Veri bu araç için çok büyük. Kişi sayısını ya da dengelenecek bilgi sayısını azaltın.',
      HUCRE_COK_UZUN: `Bir hücre ${HUCRE_SINIRI}`,
      BICIM_SURUMU_YENI:
        "Bu sonuç dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın.",
      PARAMETRELER_OKUNAMADI: 'Bu Excel dosyasında Equiset ayarları bulunamadı.',
      // K3 (proje sahibi, 27 Aralık 2026). Sayfa adlı biçim `parametrelerBirdenCok`.
      PARAMETRELER_BIRDEN_COK:
        'Bu dosyada Equiset ayarları birden çok sayfada var. Yalnızca birini bırakıp öbürlerini silin ve dosyayı yeniden seçin.',
      SABLON_SURUMU_YENI:
        "Bu ayar dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın.",
      SABLON_OKUNAMADI: 'Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı.',
      // K1, R0 (proje sahibi, 27 Aralık 2026): sütun adı yokken. Öteki satırlar `hata.esik*`;
      // hepsi çekirdeğin `Metinler::hata` satırlarıyla aynıdır (`tests/esik.rs`).
      ESIK_ULASILAMAZ:
        'Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: o bilgideki bazı kişiler iki gruba yeterince eşit bölünemiyor. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin.',
      IC_HATA: 'Beklenmeyen bir iç hata oluştu. Sayfayı yenileyip yeniden deneyin; sorun sürerse alttaki kodla bildirin.',
      GECERSIZ_DURUM: 'Gruplar oluşturulurken bir sorun çıktı. Gruplar oluşturmayı yeniden başlatın.',
      // Web kodları
      WORKER_ACILAMADI: 'Hesap motoru başlatılamadı. Sayfayı yenileyin; sorun sürerse tarayıcınızı güncelleyin.',
      WORKER_HATASI: 'Hesap motoru beklenmedik biçimde durdu. Sayfayı yenileyip yeniden deneyin.',
      BASLATMA_ZAMAN_ASIMI: 'Hesap motoru zamanında başlamadı. Sayfayı yenileyin.',
      ISTEMCI_KAPALI: 'Hesap motoru kapalı. Sayfayı yenileyin.',
      ILETI_GONDERILEMEDI: 'Dosya hesap motoruna gönderilemedi. Dosyayı yeniden seçin.',
      IS_SURUYOR: 'Gruplar zaten oluşturuluyor. Bitmesini bekleyin ya da iptal edin.',
      IPTAL_EDILDI: 'İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz.',
      /** Dosya ekranında okuma iptali (atama iptali `IPTAL_EDILDI`, tasarım §5.4). */
      OKUMA_IPTAL_EDILDI: 'İptal edildi.',
      ANALIZ_YOK: 'Dosyanın bilgileri hesap motorunda bulunamadı. Dosyayı yeniden seçin.',
      WASM_BASLATILAMADI:
        'Hesaplama modülü bu tarayıcıda başlatılamadı. Tarayıcınızı güncelleyip sayfayı yeniden açın.',
      BILINMEYEN: 'Beklenmeyen bir hata oluştu. Sayfayı yenileyip yeniden deneyin.',
    },
    hucreSatirSutun: (satir, sutun) => `${satir}. satırın ${sutun} sütunundaki hücre ${HUCRE_SINIRI}`,
    hucreSatir: (satir) => `${satir}. satırdaki bir hücre ${HUCRE_SINIRI}`,
    // Tasarım §5.2: Devam nedeniyle ("… bu bilgiyi kapatın ya da dosyayı düzeltin.") aynı öneri.
    ondalikCeliski: (sutun) =>
      `“${sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.`,
    ondalikBelirsiz: (sutun) =>
      `“${sutun}” sütunundaki sayıların nasıl okunacağı belirsiz; Bilgiler ekranında bu sütun için bir seçim yapın.`,
    grupCokKucuk: (nT, nC) =>
      `Gruplar ${sayi(nT)} ve ${sayi(nC)} kişi olarak ayarlanmış; her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın.`,
    // K1 (proje sahibi, 27 Aralık 2026): R1, R2, R3a, R3b.
    esikEksik: (sutun) =>
      `“${sutun}” bilgisi boş olan kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın.`,
    esikEksikSecenek: (sutun) =>
      `“${sutun}” bilgisi boş olan kişiler (“Eksik” seçeneği) iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın.`,
    esikSecenekHassasiyet: (sutun, secenek) =>
      `“${sutun}” bilgisinin “${secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin, denge hassasiyetini “0,05” yapın ya da bu bilgiyi kapatın.`,
    esikSecenek: (sutun, secenek) =>
      `“${sutun}” bilgisinin “${secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin ya da bu bilgiyi kapatın.`,
    // Görev 12b (proje sahibi, 27 Aralık 2026); çekirdeğin `hata.esik_diger` ve
    // `hata.azami_cekim_05` satırlarıyla aynı (`tests/esik.rs`).
    esikDiger: (liste) => `Aynı sorun şu bilgilerde de var: ${liste}.`,
    azamiCekim05:
      'Yeterince dengeli gruplar bulunamadı. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin.',
    grupBuyukluguAsimi: (nT, nC, toplam, n) =>
      `Gruplar ${sayi(nT)} ve ${sayi(nC)} kişi olarak ayarlanmış; toplam ${sayi(toplam)} kişi, gruplara alınabilecek ${sayi(n)} kişiyi aşıyor. Grup büyüklüklerini azaltın.`,
    // Spec §4.5: Türkçe ad önce.
    sayfaYok: (trAd, enAd) => `${[trAd, enAd].filter((a): a is string => a !== null).map(tirnak).join(' / ')} sayfası yok`,
    // K3 (proje sahibi, 27 Aralık 2026).
    parametrelerBirdenCok: (liste) =>
      `Equiset ayarları birden çok sayfada var: ${liste}. Yalnızca birini bırakıp öbürlerini silin ve dosyayı yeniden seçin.`,
  },
  teknik: {
    isIptal: 'İş iptal edildi',
    atamaSuruyor: 'Bir atama zaten çalışıyor',
    zamanAsimi: (ms) => `Worker ${ms} ms içinde hazır olmadı`,
    kullanilamaz: (kod, ayrinti) => `Worker kullanılamaz (${kod}): ${ayrinti}`,
    sonucCozulemedi: (neden) => `Atama sonucu çözülemedi: ${neden}`,
    workerHatasi: 'Worker hatası',
    yanitCozulemedi: 'messageerror: Worker yanıtı çözülemedi',
    analizYok: 'Önce analizKur ile bir sayfa kurulmalı',
  },
  uyari: {
    ve: ' ve ',
    tirnak,
    satirKalan: (ilk, kalan) => `${ilk} ve ${sayi(kalan)} satır daha`,
    listeKalan: (ilk, kalan) => `${ilk} ve ${sayi(kalan)} tane daha`,
    kimlikOrnegi: (deger, satirlar, _satirSayisi) => `${tirnak(deger)} (satır ${satirlar})`,
    yinelenenKimlik: (sutun, ornekler, kalan) =>
      `${tirnak(sutun)} sütununda aynı kimlik birden çok kez geçiyor: ${ornekler}${kalan > 0 ? ` ve ${sayi(kalan)} değer daha` : ''}. Kimlikleri düzeltip dosyayı yeniden seçin.`,
    sabitSutun: (sutun) => `${tirnak(sutun)} sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz.`,
    bosSutun: (sutun) => `${tirnak(sutun)} sütununda hiç değer yok.`,
    cokDuzeyli: (sutun, n) =>
      `${tirnak(sutun)} sütununda ${sayi(n)} farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; bu bilgiyi açmadan önce az kişili seçenekleri birleştirmeyi düşünün.`,
    nadirDuzey: (sutun, liste) =>
      `${tirnak(sutun)} sütununda çok az kişide görülen seçenekler var: ${liste}. Bunları birleştirmeyi düşünün.`,
    birlesikHucre: (n) =>
      `Dosyada ${n === 1 ? 'bir' : sayi(n)} birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.`,
    hataliHucre: (sutun, satirlar, _satirSayisi) =>
      `${tirnak(sutun)} sütununda Excel hata değeri içeren hücreler eksik sayıldı (satır ${satirlar}).`,
    bosSatir: (n) => `${sayi(n)} boş satır atlandı.`,
    yinelenenBaslik: (baslik, yeniAd) =>
      `${tirnak(baslik)} başlığı birden çok sütunda geçiyor; bu sütuna ${tirnak(yeniAd)} adı verildi.`,
    hataliBaslik: (sutun, yeniAd) => `${sutun}. sütunun başlığı okunamadı; ${tirnak(yeniAd)} adı verildi.`,
    sayiOlmayanSatirlar: (sutun, satirlar, _satirSayisi) =>
      `${tirnak(sutun)} sütununda sayı olmayan değerler eksik sayıldı (satır ${satirlar}).`,
    sayiOlmayan: (sutun, n, ornek, tekDeger, disarida) => {
      const ne = tekDeger ? `${tirnak(ornek)} yazıyor` : `sayı olmayan bir değer yazıyor (örneğin ${tirnak(ornek)})`;
      const ek = disarida ? ' Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak.' : '';
      return `${sayi(n)} kişide ${tirnak(sutun)} yerine ${ne}. Bu kişilerin ${tirnak(sutun)} bilgisi boş sayılacak.${ek}`;
    },
    eksikNedeniyleDisarida: (n, deney, kontrol) =>
      deney !== null && kontrol !== null
        ? `${sayi(n)} kişinin bazı bilgileri eksik olduğu için ${tirnak(deney)} ya da ${tirnak(kontrol)} grubuna alınmadı.`
        : `${sayi(n)} kişinin bazı bilgileri eksik olduğu için gruplara alınmadı.`,
    birlestirme: (liste, tek, ortak) => {
      const neden = `${liste} ${tek ? 'seçeneğinde' : 'seçeneklerinde'} az kişi olduğu için`;
      if (ortak !== null) return `${neden} ${tirnak(ortak)} ile birlikte orantılı dağıtıldı.`;
      const ad = tirnak(AZ_KISILI);
      return tek
        ? `${neden} bu seçenek ${ad} adıyla ayrı olarak orantılı dağıtıldı.`
        : `${neden} bu seçenekler ${ad} adıyla birlikte orantılı dağıtıldı.`;
    },
    birlestirmeCoktu: 'Seçeneklerde gruplara bölünecek kadar kişi olmadığı için bu bilgi orantılı dağıtılamadı.',
    tabakalamaKapali: (liste, n) => {
      const coklu = n > 1;
      const bas =
        n === 0
          ? 'Orantılı dağıtım yapılamadı'
          : `${liste} ${coklu ? 'bilgilerine' : 'bilgisine'} göre orantılı dağıtım yapılamadı`;
      const bunlar = coklu ? 'Bu bilgiler' : 'Bu bilgi';
      return `${bas}: bazı seçenekler çok az kişide olduğu için gruplar ${coklu ? 'bu bilgilere' : 'bu bilgiye'} göre bölünemedi. ${bunlar} yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.`;
    },
    olcutYok: (durum) => {
      const ilk =
        durum === 'orantili'
          ? 'Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre orantılı dağıtıldı; geri kalanı rastgele belirlendi.'
          : durum === 'rastgele'
            ? 'Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu.'
            : 'Dengelenecek ek bir bilgi kalmadığı için gruplar ek bir denge araması yapılmadan oluşturuldu.';
      return `${ilk} Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.`;
    },
    rankDusuk:
      'Seçtiğiniz bilgilerden bazıları birbirini tekrarlıyor: biri bilinince diğeri de biliniyor. Bunlar dengelemeye bir kez katıldı; bu sonucu etkilemez. İsterseniz tekrarlayan bilgilerden birini kapatabilirsiniz.',
    sonluOlmayanIstatistik: (degisken) => `${tirnak(degisken)} için bir istatistik hesaplanamadı ve “—” gösterildi.`,
    kullanilmayanSutunUyarilari: (sutunSayisi, uyariSayisi) =>
      `Kullanılmayan ${sayi(sutunSayisi)} sütunda ${sayi(uyariSayisi)} okuma uyarısı var.`,
    kapaliSutunAtlandi: (sutun) =>
      `${tirnak(sutun)} sütununun ondalık ayırıcısı belirlenemediği için bu sütun APA tablosuna alınmadı. Bilgiler adımında ayırıcıyı seçerseniz tabloya girer.`,
  },
  // Dosya ekranındaki örnek kart (v0.3.0, proje sahibi 14 Aralık 2026): yalnız dosya seçilmeden görünür.
  ornek: {
    baslik: 'Dosyanız şöyle görünmeli',
    devami: '…',
    kurallar: ['İlk satırda başlıklar', 'Her satırda bir kişi', 'Her sütunda bir bilgi'],
    indir: 'Örnek dosyayı indir',
  },
  // Sonuç ekranındaki APA tablosu (v0.3.0 tasarım §5.5).
  apaTablosu: {
    baslik: 'APA tablosu',
    dilGrubu: 'Tablo dili ve ondalık ayırıcı',
    trVirgul: 'Türkçe, virgül',
    trNokta: 'Türkçe, nokta',
    en: 'English',
    kopyala: 'Tabloyu kopyala',
    kopyalandi: 'Tablo kopyalandı.',
    secildi: (kisayol) => `Tablo seçildi; ${kisayol} ile kopyalayın.`,
  },
  // Denge grafiği (v0.3.0 tasarım §6; Görev 25, 27; metin tablosu "Kararlar").
  grafik: {
    hepsiYakin: 'Bütün bilgilerde iki grup birbirine çok yakın.',
    disinda: (ogeler) => `${ogeler} dışında bütün bilgilerde iki grup birbirine çok yakın.`,
    cokFark: (k) => `${k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.`,
    karsilastirmaYok: 'Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok.',
    secenekSayisi: (n) => `${n} seçenek`,
    eksik: 'eksik',
    yonerge:
      'Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark.',
    serit: 'ihmal edilebilir fark (±0,1)',
    eksenAdi: 'Standartlaştırılmış ortalama farkı',
    yon: (grup) => `${grup} grubunda daha fazla`,
    fark: 'Fark',
    tabloBaglantisi: 'Aynı bilgiler aşağıdaki tabloda',
    grafikAdi: 'Denge grafiği',
    orantiliBilgiler: 'Orantılı dağıtılan bilgiler',
    ozetDegerleri: (deneyAdi, deney, kontrolAdi, kontrol) => `(${deneyAdi} ${deney} · ${kontrolAdi} ${kontrol})`,
    ozetGostergeEtiketi: (bilgi) => `“${bilgi}” bilgisi boş olanlar`,
    ozetYakin: (n) => `Grafikteki diğer ${sayi(n)} satırda iki grup birbirine çok yakın.`,
    ozetKalan: (n) => `ve ${sayi(n)} satır daha (ayrıntılı grafikte)`,
    ozetOrantili:
      'Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz.',
    ayrintiliGrafik: 'Ayrıntılı grafik',
    isaretAciklamasi: '▲ küçük fark (|fark| ≥ 0,1)',
    okunan: (ad, fark, yon, kucukFark, degerler) => {
      const govde = fark === null ? 'fark hesaplanamadı' : `fark ${fark}${yon === null ? '' : `; ${yon}`}`;
      return `${ad}: ${kucukFark ? 'küçük fark; ' : ''}${govde}${degerler ?? ''}.`;
    },
    okunanDegerler: (deneyAdi, deney, kontrolAdi, kontrol) => ` (${deneyAdi} ${deney}, ${kontrolAdi} ${kontrol})`,
    okunanAyni: 'iki grupta aynı',
    degerYok: 'değer yok',
  },
  // Bilgiler ekranı (v0.3.1 metin tablosu "Kararlar", proje sahibi 20 ve 22 Aralık 2026).
  bilgiler: {
    baslik: 'Hangi bilgiler dengelensin?',
    altSatir:
      'Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır.',
    turYardimi:
      '“türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır.',
    anahtarDurumu: (acik) => (acik ? 'dengelenir' : 'dengelenmez'),
    esitDagitEtiketi: 'Her seçeneği gruplara orantılı dağıt',
    esitDagitYardimi:
      'İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir.',
    tumuDurumu: (acik, toplam) => `Açık: ${acik} / ${toplam}`,
    tumunuAcKapa: 'Tüm bilgileri aç ya da kapat',
    kullanilamazTuru: 'kullanılamaz',
    secenekSayisi: (n) => `${n} seçenek`,
    sayi: 'Sayı',
    turuDegistir: 'türü değiştir',
    turuDegistirEtiketi: (baslik) => `türü değiştir: ${baslik}`,
    onayla: 'Onayla',
    onaylaEtiketi: (baslik) => `Onayla: ${baslik}`,
    dengelensinEtiketi: (baslik) => `${baslik} dengelensin`,
    kimlikBenzeriNedeni:
      'Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı.',
    tekDegerBos: (sutun, deger) =>
      `“${sutun}” sütununda tek bir değer (“${deger}”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar başka bir değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın.`,
    apaGosterEtiketi: 'APA tablosunda göster',
    cokSecenekBilgisi: (sutun, n) =>
      `“${sutun}” ${sayi(n)} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün.`,
    sabitSutunAciklamasi: 'Herkeste aynı değer.',
    bosSutunAciklamasi: 'Hiç değer yok; dengelemeye katılamaz.',
    kapaliCeliski: (sutun) =>
      `“${sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor. Bu bilgi dengelenmiyor; APA tablosunda yer alması için ondalık ayırıcıyı seçin. Seçime uymayan sayılar boş sayılır.`,
    rozetYeni: 'Yeni',
    rozetGozden: 'Gözden geçirin',
    ondalikSorusu: (sutun, ornek, binlik, binlikEk, ondalik, ondalikEk) =>
      `${sutun} sütununda ${ornek} yazıyor. Bu ${binlik} ${binlikEk}, yoksa ${ondalik} ${ondalikEk}?`,
    ondalikGenel: (sutun, ornek) =>
      ornek !== undefined
        ? `${sutun} sütununda ${ornek} yazıyor. Ondalık ayırıcı hangisi?`
        : `${sutun} sütunundaki sayılarda ondalık ayırıcı hangisi?`,
    nokta: 'Nokta',
    virgul: 'Virgül',
    ayiriciGrubu: (baslik) => `${baslik} ondalık ayırıcı`,
    digerOnerisi: (n, duzeyler, hedef) => {
      const ozet = `Az görülen ${n} seçenek (${duzeyler})`;
      return hedef !== null ? `${ozet} “${hedef}” adıyla birlikte ele alınacak.` : `${ozet} ayrı tutulacak.`;
    },
    ayriTut: 'Ayrı tut',
    birlestir: 'Birleştir',
    sablonUygulandi: 'Önceki ayarlar uygulandı.',
    sablonYeni: (yeni) => ['Bu dosyada ', { kalin: `${yeni} yeni bilgi` }, ' var; gözden geçirip onaylayın.'],
    sablonGozden: (gozden) => [{ kalin: `${gozden} bilgiyi` }, ' gözden geçirip onaylayın.'],
    sablonYeniVeGozden: (yeni, gozden) => [
      'Bu dosyada ',
      { kalin: `${yeni} yeni bilgi` },
      ' var ve ',
      { kalin: `${gozden} bilgi` },
      ' gözden geçirilmeli; onaylayın.',
    ],
    sablonDosyadaYok: (liste) => ` ${liste} bu dosyada yok, atlandı.`,
    sablonDuzeyYok: (sutun, liste, _sayi) => ` ${sutun}: ${liste} bu dosyada yok.`,
    kimlikSorusu: (sablondaki, sablondakiEk, yeni, yeniEk) =>
      `Kişileri tanıtan sütun hangisi: “${sablondaki}” ${sablondakiEk}, “${yeni}” ${yeniEk}?`,
    kimlikEtiketi: 'Kişileri tanıtan sütun:',
    kimlikDegistirEtiketi: 'Kişileri tanıtan sütunu değiştir',
    degistir: 'değiştir',
    kimlikYok: 'Kişileri tanıtan bir sütun bulunamadı; kişiler Excel satır numarasıyla tanınacak.',
    kimlikSecEtiketi: 'Kişileri tanıtan sütunu seç',
    sec: 'seç',
    kimlikSecimi: 'Kişileri tanıtan sütun',
    kimlikYokSecenegi: 'Yok (Excel satır numarası)',
  },
  denetim: {
    onceDosya: 'Önce bir dosya seçin.',
    eslestiriliyor: 'Ayarlar eşleştiriliyor…',
    belirsizSecim: (baslik) => `${baslik} sütunu için bir seçim yapın.`,
    celiskiOkunamiyor: (baslik) =>
      `${baslik} sütunundaki sayılar okunamıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.`,
    gozdenOnayla: (n) => `${n} bilgiyi gözden geçirip onaylayın.`,
    yeniOnayla: (n) => `Yeni ${n} bilgiyi onaylayın.`,
    kimlikSecin: 'Kişileri tanıtan sütunu seçin.',
    enAzBir: 'En az bir bilgi seçin.',
    adBos: 'Grup adı boş olamaz.',
    adYasak: (ad) => `Grup adı “${ad}” olamaz.`,
    adlarAyni: 'İki grubun adı aynı olamaz.',
    adUzun: (sinir) => `Grup adı en çok ${sinir} karakter olabilir.`,
    sayiAz: 'Her grupta en az 2 kişi olmalı.',
    sayiToplam: (kalan) => `Toplam ${kalan} kişiyi geçemez.`,
    tohumGecersiz: 'Başlangıç sayısı geçersiz.',
  },
  sonuc: {
    pNotu:
      "p-değerleri yalnızca betimleyicidir: bu yöntem dengeli atamaları seçtiği için büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz. Dengeyi SMD'ye bakarak değerlendirin.",
    testAdlari: { WelchT: 'Welch t', KiKare: 'Ki-kare', FisherKesin: 'Fisher kesin', Permutasyon: 'Permütasyon' },
    kucukFark: '▲ Küçük fark',
    dengeli: '● Dengeli',
    herkesteAyni: '— Herkeste aynı',
    orantiliDagitildi: ' · orantılı dağıtıldı',
    orantiliDagitilamadi: '· orantılı dağıtılamadı',
    tabloBilgi: 'Bilgi',
    tabloSecenek: 'Seçenek',
    tabloTest: 'Test',
    tabloEksik: 'eksik',
    grupSayilari: (deneyAdi, nT, kontrolAdi, nC) => `${deneyAdi} ${sayi(nT)} kişi · ${kontrolAdi} ${sayi(nC)} kişi`,
    disarida: (n) => ` · gruba alınmayan ${sayi(n)}`,
    excelIndir: "Excel'i indir",
    indirildi: 'İndirildi.',
    sablonKaydet: 'Bu ayarları sonraki çalışma için kaydet',
    ayrintiliRapor: 'Ayrıntılı denge raporu',
    tablo: 'Tablo',
    teknikOzet: 'Teknik özet',
    teknikOzetBas: (m, a, r) => `M = ${m} · eşik a = ${a} · r = ${sayi(r)} · p`,
    teknikOzetSon: (pA, cekim) => ` = ${pA} (nominal) · ${sayi(cekim)} çekim · başlangıç sayısı `,
    uyarilar: 'Uyarılar',
    ayarlaraDon: 'Ayarlara dön',
    yeniDosya: 'Yeni dosyayla başla',
    oneri:
      'Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın.',
    farkSayisal: (grup) => `${grup} grubunda biraz daha yüksek.`,
    farkDuzey: (secenek, grup, a, b) => `“${secenek}” seçeneği ${grup} grubunda biraz daha fazla (${a} / ${b}).`,
    farkGosterge: (bilgi, grup, a, b) =>
      `“${bilgi}” bilgisi boş olan kişiler ${grup} grubunda biraz daha fazla (${a} / ${b}).`,
    olusturuldu: '● Gruplar oluşturuldu',
    orantiliEkAramaYok: 'Seçilen bilgiler orantılı dağıtıldı; ek denge araması yapılmadı.',
    rastgele: 'Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı.',
    gruplarDengeli: '● Gruplar dengeli',
    birFark: '▲ Bir bilgide küçük fark var',
    cokFark: (k) => `▲ ${k} bilgide küçük fark var`,
    eksikDokumu: (kisi, yuzde, liste) =>
      `Eksik bilgi yüzünden ${sayi(kisi)} kişi (listenin ${yuzde}) gruplara alınmadı: ${liste}.`,
    eksikDokumuKalan: (n) => `ve ${sayi(n)} bilgi daha`,
    eksikDokumuCakisma: 'Bir kişi birden fazla bilgide eksik olabilir.',
    eksikDokumuRastgele: (n) =>
      `Öteki ${sayi(n)} kişi, grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele seçimle dışarıda kaldı.`,
    yuzde: (y) => `%${y}'${yuzdeEki(y)}`,
    yuzdeBirdenAz: "%1'inden azı",
    yuzdeDoksanDokuzdanFazla: "%99'undan fazlası",
    alfaEtiketi: 'Anlamlılık düzeyi (α)',
    alfa: alfaMetni,
    alfaIndirmeNotu: (alfa) => `APA sayfaları α = ${alfaMetni(alfa)} ile yazılır.`,
    tekrarUyarisi:
      'Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir.',
    yeniDosyaSorusu: "Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?",
    yeniDosyaSorusuAlfa: (alfa) =>
      `α = ${alfaMetni(alfa)} ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?`,
  },
  // Lisanslar penceresindeki bildirim metninin çerçevesi (lisans metinleri özgün dilinde kalır).
  lisansCercevesi: {
    gomuluEtiket: (kimlik, paket, surum, lisans) => `${kimlik} [${paket} ${surum} içinde; ${lisans}]`,
    telifMetinde: '(Telif satırları aşağıdaki lisans metninin içinde.)',
    telifYok: '(Lisans dosyasında telif satırı yok.)',
    bolum: (sira, lisans, bilesen) => `${sira}. ${lisans} (${bilesen} bileşen)`,
    lisansMetni: 'Lisans metni:',
    giris: (surum, bilesen) => `Equiset ${surum}: üçüncü taraf lisansları

equiset-v${surum}.html dosyasına kodu ya da çıktısı giren ${bilesen} bileşenin telif
bildirimleri ve lisans metinleri. Aynı lisans metni bir kez yazılır; üstünde onu
kullanan bileşenler, her birinin kendi telif satırlarıyla listelenir. Köşeli
ayraçta bileşenin kaynağı ve beyan ettiği lisans vardır; seçenekli lisanslarda
bölüm başlığındaki seçilmiştir. wasm-bindgen'in ürettiği JavaScript,
wasm-bindgen'in bildirimi kapsamındadır.`,
    rustStd: RUST_STD,
    rustStdBolum: (yol) => `${RUST_STD}, ${yol}`,
    yolsuzBolum: 'belgede yolu yazılmamış bölüm',
  },
};

/** Birler ve onlar basamağının okunuşuna göre iyelik eki (bir → i, iki → si, …; on → u, yirmi → si, …). */
const BIRLER_EKI = ['', 'i', 'si', 'ü', 'ü', 'i', 'sı', 'si', 'i', 'u'];
const ONLAR_EKI = ['', 'u', 'si', 'u', 'ı', 'si', 'ı', 'i', 'i', 'ı'];

/**
 * Yüzde sayısından (1–100) sonra gelen iyelik eki: okunuşun son sözcüğüne göre ("%35'i", "%43'ü",
 * "%40'ı", "%50'si", "%6'sı", "%100'ü").
 */
export function yuzdeEki(n: number): string {
  if (n === 100) return 'ü';
  return n % 10 !== 0 ? BIRLER_EKI[n % 10] : ONLAR_EKI[n / 10];
}
