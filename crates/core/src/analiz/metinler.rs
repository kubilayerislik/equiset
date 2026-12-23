//! Analiz modunun pilot sonrası kesinleşecek metinleri (spec §4.3). Hepsi yer tutucudur; kesin
//! metin geldiğinde yalnızca burası değişir.
//!
//! **Dil anahtarı** (Görev 11 kararı 8, proje sahibi, 21 Aralık 2026). Metinler dile göre
//! modüllerde durur: Türkçe [`tr`]. İngilizce, v0.4.0'da aynı adlarla bir `en` modülü olarak
//! eklenir; kullanan kod modülü dile göre seçer. Bugün etkin tek dil Türkçedir.
//! "YER TUTUCU" işaretli metinler taslaktır; kesin metni proje sahibi verir
//! (`task-11-placeholders.md`).

/// Türkçe metinler.
pub mod tr {

    // 4.1 madde 3: denetim iletileri.

    /// Desteklenmeyen sürüm (spec §4.1 madde 3, §5.4); ardından sürüm yazılır.
    pub const SURUM_DESTEKLENMIYOR: &str =
        "Bu dosya, analizin desteklemediği bir Equiset sürümüyle üretilmiş; sürüm desteklenmiyor";
    /// Desteklenen sürümler.
    pub const SURUM_DESTEKLENEN: &str =
        "Analiz, v0.2.0 ve sonraki sürümlerle üretilmiş sonuç dosyalarını destekler.";

    /// `Satır no` sütunu kuralı bozulmuş (plan, "`Satır no` kuralı").
    pub const SATIR_NO_GECERSIZ: &str = "Atama sayfasındaki \u{201c}Satır no\u{201d} sütunu bozulmuş. \
     Her değer, girdi dosyasındaki Excel satır numarasıdır ve birbirinden farklı bir pozitif tam \
     sayı olmalıdır.";
    /// `Satır no` değeri başka bir satırda da var.
    pub const SATIR_NO_YINELENEN: &str = "bu değer başka bir satırda da var";
    /// `Satır no` değeri pozitif tam sayı değil.
    pub const SATIR_NO_TAM_SAYI_DEGIL: &str = "pozitif tam sayı değil";

    /// Dosya ile tasarım uyuşmuyor (spec §4.1 madde 3); ardından neden yazılır.
    pub const YENIDEN_URETILEMEDI: &str = "Dosya ile tasarım uyuşmuyor; atama yeniden üretilemez";
    /// Grup sütununda tanınmayan etiket.
    pub const GRUP_TANINMIYOR: &str = "Grup sütununda tanınmayan etiket";
    /// Atama sayfasının özgün ve ek sütunları sonuç dosyasındakiyle aynı değil.
    pub const SUTUNLAR_UYUSMUYOR: &str =
        "Atama sayfasının sütunları, aracın yazdığı sütunlarla aynı sırada değil";
    /// İlk farklı sütun: beklenen sütunun adından önce.
    pub const SUTUN_BEKLENEN: &str = "beklenen";
    /// İlk farklı sütun: bulunan sütunun adından önce.
    pub const SUTUN_BULUNAN: &str = "bulunan";
    /// Beklenen konumda sütun yok.
    pub const SUTUN_YOK: &str = "(sütun yok)";
    /// Sonuç sütununun yeri.
    pub const SONUC_SUTUNU_EN_SAGA: &str = "Sonuç sütununu en sağa, aracın eklediği dört sütundan \
     (Satır no, Grup, Tabaka, Atanmama nedeni) sonra ekleyin; özgün sütunların yerini ve adını \
     değiştirmeyin.";

    /// Atama sayfasında birleştirilmiş hücre bölgesi var (proje sahibi, 20 Aralık 2026); ardından
    /// bölgenin yeri yazılır ("F12:F13").
    pub const BIRLESIK_HUCRE: &str = "Atama sayfasında birleştirilmiş hücre var";
    /// Birleştirilmiş hücre: kullanıcıdan istenen.
    pub const BIRLESIK_HUCRE_KALDIR: &str =
        "Birleştirmeyi kaldırın; her kişinin değeri kendi satırında olsun.";

    // Görev 2: yeniden üretimin üç denetimi (Grup sütunu, M, veri özetleri).

    /// Grup sütunu yeniden üretilen atamayla aynı değil; ardından ilk farklı satır yazılır.
    pub const GRUP_FARKLI: &str = "Grup sütunu, yeniden üretilen atamayla aynı değil";
    /// İlk farklı satırda dosyadaki grubun önünde.
    pub const GRUP_DOSYADA: &str = "dosyada";
    /// İlk farklı satırda yeniden üretilen grubun önünde.
    pub const GRUP_URETILEN: &str = "yeniden üretimde";
    /// Yeniden üretim tutmadı ve Atama'daki satır sayısı Parametreler'deki kişi sayısından farklı
    /// (spec §4.1 madde 3; düzeltme turu 1, seçenek B): iletinin sonuna eklenir.
    pub const SATIR_SILMEYIN: &str =
        "Ayrılan kişinin satırını silmeyin, sonuç hücresini boş bırakın.";
    /// M bit düzeyinde tutmadı (spec §5.7, Karar 3 madde 2).
    pub const M_TUTMADI: &str =
        "Atamanın M değeri yeniden üretilemedi; dosya ile tasarım uyuşmuyor";
    /// Veri özetleri Parametreler'dekilerle aynı değil; ardından ilk farklı sütun yazılır.
    pub const VERI_OZETI_FARKLI: &str =
        "Atamada kullanılan bir sütunun değerleri, atamadakiyle aynı değil";

    /// Kimlik yerine `Satır no` gösterilirken önek ("Satır 17").
    pub const SATIR: &str = "Satır";

    // Sorunlu hücreler listesinde görünmeyen değerlerin adı (düzeltme turu 1).

    /// Yalnızca boşluk içeren metin.
    pub const DEGER_BOSLUK: &str = "(yalnızca boşluk)";
    /// Formülün verdiği boş metin.
    pub const DEGER_BOS_METIN: &str = "(formülden boş metin)";
    /// Tarih hücresi.
    pub const DEGER_TARIH: &str = "(tarih)";

    // 4.1 madde 8: sayı olmayan değer iletisi.

    /// Sonuç sütununda sayı olmayan değer.
    pub const SAYI_DEGIL: &str = "Sonuç sütununda sayı olmayan değerler var. Eksik sonuç için hücreyi \
     boş bırakın; NA, - ya da metin olarak yazılmış sayı kabul edilmez.";

    // 4.1 madde 5: iki değerli sonuç.

    /// 0/1 dışındaki iki değerli kodlar ve "Evet"/"Hayır" metni.
    pub const IKI_DEGERLI_KOD: &str = "Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın \
     gerçekleştiğini gösterir. Sütunu 0/1'e çevirin.";
    /// İkiden fazla seçenekli sonuç.
    pub const IKIDEN_FAZLA_SECENEK: &str = "İkiden fazla seçenekli sonuç desteklenmez.";

    /// Listelenmeyen sorunlu hücrelerin sayısından önce.
    pub const VE_KALAN: &str = "listelenmeyen hücre sayısı";

    // §5.6: ön çekim.

    /// Ön çekimde hiçbir atama kabul edilmedi; ardından deneme sayısı yazılır.
    pub const ON_CEKIM_KABUL_YOK: &str = "Ön çekimde hiçbir referans ataması kabul edilmedi; atananlar \
     sabitken eşiği karşılayan bir grup dağılımı bulunamadığı için analiz yapılamaz";
    /// Deneme sayısından sonra.
    pub const DENEME: &str = "deneme";

    // Koruma kuralları K2 ve K5 (proje sahibi, 20 Aralık 2026). İkisi de YER TUTUCUDUR; kesin metni
    // proje sahibi sonra onaylar.

    /// YER TUTUCU (K2): histogram verilmediğinde onun yerine yazılan cümle.
    pub const HISTOGRAM_YOK: &str = "Gruplar küçük olduğu için randomizasyon dağılımının histogramı \
     gösterilmiyor.";
    /// YER TUTUCU (K5): küçük örnek uyarısı; metin plandaki gibidir.
    pub const KUCUK_ORNEK_UYARISI: &str = "Gruplar küçük olduğu için bu dosyadaki toplam değerler bile \
     tek tek kişilerin sonuçlarını ele verebilir. Paylaşırken dikkat edin.";
    /// YER TUTUCU (K5'in genişlemesi, proje sahibi, 23 Aralık 2026; kesin metni proje sahibi sonra
    /// onaylar): küçük tabaka uyarısı (`AnalizSonucu::kucuk_tabaka_uyarisi`). Özet'in başında,
    /// [`KUCUK_ORNEK_UYARISI`] yazılmadığında yazılır.
    pub const KUCUK_TABAKA_UYARISI: &str = "Bazı tabakalar küçük olduğu için bu dosyadan tek tek \
     kişilerin ayrılıp ayrılmadığı çıkarılabilir. Paylaşırken dikkat edin.";

    /// YER TUTUCU (S2, proje sahibi, 20 Aralık 2026; kesin metni proje sahibi sonra onaylar): analiz
    /// örneğinde denge verilmediğinde (`AnalizSonucu::analiz_ornegi_dengesi_yok`) Excel'de ve ekranda
    /// onun yerine yazılan cümle.
    pub const ANALIZ_ORNEGI_DENGESI_YOK: &str = "Analiz örneğinde denge, gruplar küçük olduğu ya da \
     gruplardan ayrılan kişi az olduğu için gösterilmiyor; az sayıda kişinin bilgisi tek tek \
     görülebilirdi.";

    /// YER TUTUCU (K3a/K3b, proje sahibi, 21 Aralık 2026; kesin metni proje sahibi sonra onaylar):
    /// analiz örneğinde dengede gösterilmeyen satırların özet satırı. Cümle
    /// "Az kişili seçenekleri korumak için N satır gösterilmiyor." biçimindedir: bu parça, sayı
    /// (`AnalizOrnegiDengesi::az_kisili_secenek`) ve [`AZ_KISILI_SECENEK_SONRA`]. Sayım, gizlenen
    /// eksik veri göstergesi satırlarını ve tamamlayıcı gizlenen seçenekleri de kapsar; K3e'nin
    /// çıkardığı tabakalama sütunu satırlarını kapsamaz (eski yer tutucu: "Az kişili N seçenek
    /// gösterilmiyor.").
    pub const AZ_KISILI_SECENEK_ONCE: &str = "Az kişili seçenekleri korumak için";
    /// YER TUTUCU (K3a/K3b): özet satırında sayıdan sonra.
    pub const AZ_KISILI_SECENEK_SONRA: &str = "satır gösterilmiyor.";

    /// YER TUTUCU (K3d, proje sahibi, 22 Aralık 2026): Tabakalar tablosunun altındaki özet satırı,
    /// sayıdan önce. Cümle: "Az kişili tabakaları korumak için N tabakada sonucu olan kişi sayıları
    /// gösterilmiyor."
    pub const K3D_TABAKA_ONCE: &str = "Az kişili tabakaları korumak için";
    /// YER TUTUCU (K3d): sayıdan sonra.
    pub const K3D_TABAKA_SONRA: &str = "tabakada sonucu olan kişi sayıları gösterilmiyor.";
    /// YER TUTUCU (K3d, proje sahibi, 22 Aralık 2026): Tabakalar'da gizlenen tabakanın "Sonucu
    /// olan" hücrelerine boş yerine yazılan metin.
    pub const K3D_GIZLI: &str = "gizli";

    /// YER TUTUCU (K3e, proje sahibi, 23 Aralık 2026; kesin metni proje sahibi sonra onaylar):
    /// analiz örneğinde dengede satırların üstündeki cümle, sütun adlarından önce. Cümle
    /// "Tabakalamada kullanılan bilgiler ({sütun adları}) bu sayfada gösterilmez: …" biçimindedir:
    /// bu parça, parantez içinde ", " ile birleştirilmiş sütun adları
    /// (`AnalizOrnegiDengesi::tabakalama_sutunlari`, dosya sırasıyla) ve [`K3E_SONRA`].
    pub const K3E_ONCE: &str = "Tabakalamada kullanılan bilgiler";
    /// YER TUTUCU (K3e): sütun adlarından sonra.
    pub const K3E_SONRA: &str = "bu sayfada gösterilmez: analiz her tabakayı kendi içinde \
     karşılaştırdığı ve tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu bilgiler \
     tahminde dengelidir.";

    /// İç hata.
    pub const IC_HATA: &str = "İç hata";

    // -------------------------------------------------------------------------------------------
    // Analiz Excel'i (Görev 11; spec §4.2, §4.3). Hepsi YER TUTUCU; sayfa adları spec §4.2'dendir.
    // -------------------------------------------------------------------------------------------

    /// Sayfa adı (spec §4.2).
    pub const SAYFA_OZET: &str = "Özet";
    /// Sayfa adı (spec §4.2).
    pub const SAYFA_AYRILMA: &str = "Ayrılma";
    /// Sayfa adı (spec §4.2); yalnızca ayrılma varken.
    pub const SAYFA_DENGE: &str = "Analiz örneğinde denge";
    /// Sayfa adı (spec §4.2).
    pub const SAYFA_TABAKALAR: &str = "Tabakalar";
    /// Sayfa adı (spec §4.2).
    pub const SAYFA_DAGILIM: &str = "Randomizasyon dağılımı";
    /// Sayfa adı (spec §4.2).
    pub const SAYFA_PARAMETRELER: &str = "Parametreler";

    // Ortak etiketler.

    /// YER TUTUCU: listedeki toplam kişi (Görev 11 kararı 3).
    pub const ETIKET_LISTEDE: &str = "Listedeki kişi";
    /// YER TUTUCU: atanan kişi sayısı (spec §5.8).
    pub const ETIKET_ATANAN: &str = "Atanan";
    /// YER TUTUCU: sonucu olan kişi sayısı (spec §5.8).
    pub const ETIKET_SONUCLU: &str = "Sonucu olan";
    /// YER TUTUCU: analize giren kişi sayısı (spec §5.8).
    pub const ETIKET_ANALIZE_GIREN: &str = "Analize giren";

    // Özet.

    /// YER TUTUCU.
    pub const ETIKET_SONUC_SUTUNU: &str = "Sonuç sütunu";
    /// YER TUTUCU.
    pub const ETIKET_SONUC_TURU: &str = "Sonuç türü";
    /// YER TUTUCU (spec §5.3).
    pub const TUR_SAYI: &str = "Sayı";
    /// YER TUTUCU (spec §5.3).
    pub const TUR_EVET_HAYIR: &str = "Evet/hayır (0/1)";
    /// YER TUTUCU.
    pub const ETIKET_ANALIZ_ALFA: &str = "Analiz α'sı";
    /// YER TUTUCU (spec K7).
    pub const ETIKET_ORTALAMA: &str = "Tabaka ağırlıklı ortalama";
    /// YER TUTUCU (spec K7, 0/1 sonuç).
    pub const ETIKET_ORAN: &str = "Tabaka ağırlıklı oran";
    /// YER TUTUCU (spec K7).
    pub const ETIKET_SS: &str = "Standart sapma (ağırlıksız)";
    /// YER TUTUCU (spec §4.2).
    pub const ETIKET_G: &str = "Hedges' g";
    /// YER TUTUCU (spec §4.2, §5.8): grup küçük olduğu için ortalama, SS ve g verilmiyor.
    pub const NEDEN_KUCUK_GRUP: &str = "Gruplardan birinde analize giren kişi sayısı 3'ten az olduğu \
     için ortalamalar, standart sapmalar ve g verilmiyor.";
    /// YER TUTUCU (spec K6): SD_p = 0.
    pub const NEDEN_SDP_SIFIR: &str =
        "Bütün sonuçlar eşit olduğu için (birleşik standart sapma 0) g verilmiyor.";
    /// YER TUTUCU (spec §4.1 madde 1, sayı sonucu).
    pub const ETIKET_ETKI: &str = "Tahmin edilen etki (τ̂)";
    /// YER TUTUCU (spec §4.1 madde 5, 0/1 sonucu).
    pub const ETIKET_ORAN_FARKI: &str = "Oranlar arasındaki fark (τ̂)";
    /// YER TUTUCU.
    pub const ETIKET_P: &str = "p (iki yönlü)";
    /// YER TUTUCU (Karar 4).
    pub const ETIKET_KARAR: &str = "Karar";
    /// YER TUTUCU (Karar 4: p ≤ α).
    pub const KARAR_ANLAMLI: &str = "Anlamlı (p ≤ α)";
    /// YER TUTUCU (Karar 4: p > α).
    pub const KARAR_ANLAMSIZ: &str = "Anlamlı değil (p > α)";
    /// YER TUTUCU (Karar 5 madde 3).
    pub const ETIKET_MC_SE: &str = "Monte Carlo standart hatası";
    /// YER TUTUCU (Karar 5 madde 3): |p − α| < 2·SE.
    pub const MC_DUYARLI: &str = "p, α'ya Monte Carlo standart hatasının iki katından daha yakın; \
     karar, referans atamaların rastgeleliğine duyarlıdır.";
    /// YER TUTUCU (Karar 4): aralık etiketinin düzeyden önceki kısmı ("%95").
    pub const ARALIK_ONEK: &str = "%";
    /// YER TUTUCU (Karar 4): aralık etiketinin düzeyden sonraki kısmı.
    pub const ETIKET_ARALIK: &str = "güven aralığı (alt, üst)";
    /// YER TUTUCU (Karar 4 madde 6): sınırsız aralık.
    pub const ARALIK_SINIRSIZ: &str = "Güven aralığı bütün gerçek sayıları kapsıyor: referans \
     atamalarının çoğu en az gözlenen kadar uç olduğu için hiçbir etki değeri reddedilemiyor.";
    /// YER TUTUCU (spec §4.1 madde 5): 0/1 sonuçta aralık verilmez.
    pub const ARALIK_IKILI_YOK: &str = "Evet/hayır sonuçta güven aralığı verilmez: aralığın dayandığı \
     sabit etki varsayımı evet/hayır sonuçta sağlanamaz.";
    /// YER TUTUCU (Karar 2, boş tabaka kuralı madde 4): gözlenen atamada τ̂ tanımsız.
    pub const TAU_TANIMSIZ: &str = "Gözlenen atamada bütün tabakalar düştü (her tabakada gruplardan \
     birinde sonucu olan kimse yok); etki ve p hesaplanamıyor. Yalnızca ayrılma raporu verilir.";
    /// YER TUTUCU (Karar 3 madde 4), sayıdan önce: "Listedeki N kişiden m kişi, her tabakada
    /// rastgele seçilerek atandı."
    pub const TASARIM_ONCE: &str = "Listedeki";
    /// YER TUTUCU (Karar 3 madde 4), N'den sonra.
    pub const TASARIM_ORTA: &str = "kişiden";
    /// YER TUTUCU (Karar 3 madde 4), m'den sonra.
    pub const TASARIM_SONRA: &str = "kişi, her tabakada rastgele seçilerek atandı.";
    /// YER TUTUCU (Karar 3 madde 4).
    pub const ETKI_KIMLER: &str = "Tahmin edilen etki atanan (ve sonucu olan) kişiler içindir.";
    /// YER TUTUCU (spec §4.1 madde 1 (a)).
    pub const IKI_KATMAN_A: &str = "Bu tahmin, sonucu olan kişiler içindir; tabakalar atamadaki \
     paylarıyla ağırlıklandırılmıştır.";
    /// YER TUTUCU (spec §4.1 madde 1 (b)).
    pub const IKI_KATMAN_B: &str = "Ayrılan kişiler her tabakada ve grupta kalanlara benziyorsa bu, \
     bütün atanan örneğin etkisidir.";
    /// YER TUTUCU (Karar 1 madde 5).
    pub const SIFIR_HIPOTEZI: &str = "Test, \u{201c}müdahale ne sonucu ne de ayrılmayı etkiledi\u{201d} \
     birleşik sıfır hipotezini sınar.";
    /// YER TUTUCU (Karar 1 madde 5); yalnızca aralık verildiğinde.
    pub const ARALIK_VARSAYIMI: &str =
        "Güven aralığı, sabit etki ve müdahaleden bağımsız ayrılma varsayımına dayanır.";
    /// YER TUTUCU (spec §4.1 madde 6).
    pub const COKLU_KARSILASTIRMA: &str = "Aynı dosyadaki birden fazla sonuç sütunu analiz edilirse \
     her biri ayrı bir testtir; testlerden bazıları yalnızca şans eseri anlamlı çıkabilir.";
    /// YER TUTUCU (spec §4.1 madde 9), sayıdan önce.
    pub const ATANMAYAN_ONCE: &str = "Atanmayan";
    /// YER TUTUCU (spec §4.1 madde 9), sayıdan sonra.
    pub const ATANMAYAN_SONRA: &str = "kişinin sonuç değeri var; analize katılmadı. Bu beklenmiyorsa \
     veri girişini kontrol edin.";

    // Ayrılma.

    /// YER TUTUCU (Karar 1 madde 3).
    pub const ETIKET_GENEL_AYRILMA: &str = "Genel ayrılma";
    /// YER TUTUCU (spec §5.2).
    /// Ardından parantez içinde grup adlarıyla yön gelir: "({ilk grup} − {ikinci grup})"
    /// (beş noktadaki kararlar 1).
    pub const ETIKET_AYRILMA_FARKI: &str = "Ayrılma farkı";
    /// YER TUTUCU (spec §4.1 madde 2).
    pub const ETIKET_AYRILMA_P: &str = "Ayrılma testinin p'si (iki yönlü)";
    /// YER TUTUCU (bölüm 3).
    pub const ETIKET_WWC_TEMKINLI: &str = "WWC sınıflandırması, temkinli sınır";
    /// YER TUTUCU (bölüm 3).
    pub const ETIKET_WWC_IYIMSER: &str = "WWC sınıflandırması, iyimser sınır";
    /// YER TUTUCU (bölüm 3).
    pub const WWC_DUSUK: &str = "Düşük ayrılma";
    /// YER TUTUCU (bölüm 3).
    pub const WWC_YUKSEK: &str = "Yüksek ayrılma";
    /// YER TUTUCU.
    pub const ETIKET_KAYNAK: &str = "Kaynak";

    // Analiz örneğinde denge.

    /// YER TUTUCU.
    pub const ETIKET_BILGI: &str = "Bilgi";
    /// YER TUTUCU.
    pub const ETIKET_SECENEK: &str = "Seçenek";
    /// YER TUTUCU (Karar 1 madde 4; Görev 11 kararı 1).
    pub const ETIKET_SMD_ATAMA: &str = "SMD (atamada)";
    /// YER TUTUCU (Karar 1 madde 4; Görev 11 kararı 1).
    pub const ETIKET_SMD_ANALIZ: &str = "SMD (analiz örneğinde)";
    /// YER TUTUCU: analiz örneğindeki grup toplamları satırı.
    pub const ETIKET_N_ANALIZ: &str = "Analiz örneğindeki kişi";

    // Tabakalar.

    /// YER TUTUCU.
    pub const ETIKET_TABAKA: &str = "Tabaka";
    /// YER TUTUCU (m_s).
    pub const ETIKET_M_S: &str = "Atanan kişi (m_s)";
    /// Görev 8 kararı 1.
    pub const ETIKET_TASARIM_AGIRLIGI: &str = "Tasarım ağırlığı";
    /// Görev 8 kararı 1.
    pub const ETIKET_ANALIZ_AGIRLIGI: &str = "Analizde kullanılan ağırlık";
    /// YER TUTUCU.
    pub const ETIKET_DURUM: &str = "Durum";
    /// Görev 8 kararı 1: düşen tabakanın işareti.
    pub const DUSTU: &str = "düştü";
    /// Görev 8 kararı 1: düşen tabakanın analiz ağırlığı.
    pub const TIRE: &str = "—";
    /// YER TUTUCU (Karar 2, boş tabaka kuralı madde 6): düşen tabaka varsa.
    pub const DUSEN_TABAKA: &str = "\u{201c}düştü\u{201d} işaretli tabakalarda gruplardan birinde \
     sonucu olan kimse kalmadığı için bu tabakalar analize girmedi; ağırlıkları kalan tabakalar \
     arasında yeniden ölçeklendi.";
    /// YER TUTUCU (Karar 2, boş tabaka kuralı madde 6): hesap dışında kalan atananların payı.
    pub const ETIKET_HESAP_DISI: &str = "Düşen tabakalarda kalan atanan kişilerin payı";

    // Randomizasyon dağılımı.

    /// YER TUTUCU (spec K12).
    pub const DAGILIM_ACIKLAMA: &str = "Referans atamalarında (τ₀ = 0) istatistiğin dağılımı; \
     40 eşit genişlikli sınıf.";
    /// YER TUTUCU.
    pub const ETIKET_SINIF_ALT: &str = "Sınıfın alt sınırı";
    /// YER TUTUCU.
    pub const ETIKET_SINIF_UST: &str = "Sınıfın üst sınırı";
    /// YER TUTUCU.
    pub const ETIKET_SIKLIK: &str = "Sıklık";
    /// YER TUTUCU: gözlenen τ̂'nın düştüğü sınıfın işareti.
    pub const GOZLENEN_ISARETI: &str = "◀ gözlenen τ̂";
    /// YER TUTUCU.
    pub const ETIKET_GOZLENEN: &str = "Gözlenen τ̂";
    /// YER TUTUCU (spec K12).
    pub const ETIKET_TANIMSIZ: &str = "İstatistiği tanımsız referans ataması (histogramda yok)";
    /// YER TUTUCU (Görev 11 kararı 7): τ̂ tanımsızken histogramın yerindeki cümle.
    pub const DAGILIM_TAU_YOK: &str = "Gözlenen atamada bütün tabakalar düştüğü için randomizasyon \
     dağılımı gösterilmiyor.";

    // Parametreler (sonuç dosyasındaki düzen: Anahtar, Açıklama, Değer; Görev 11 kararı 5).

    /// Sütun başlığı.
    pub const ETIKET_ANAHTAR: &str = "Anahtar";
    /// Sütun başlığı.
    pub const ETIKET_ACIKLAMA: &str = "Açıklama";
    /// Sütun başlığı.
    pub const ETIKET_DEGER: &str = "Değer";
    /// YER TUTUCU.
    pub const P_ARAC_SURUMU: &str = "Araç sürümü";
    /// YER TUTUCU (Görev 11 kararı 4).
    pub const P_ANALIZ_ZAMANI: &str = "Analiz zamanı (UTC)";
    /// YER TUTUCU (beş noktadaki kararlar 2): değer atama dosyasından olduğu gibi.
    pub const P_ATAMA_ZAMANI: &str = "Atama zamanı (atama dosyasından)";
    /// YER TUTUCU (spec §5.5).
    pub const P_DOSYA_SHA256: &str = "Analiz edilen dosyanın SHA-256'sı";
    /// YER TUTUCU (spec §5.5).
    pub const P_PARMAK_IZI: &str = "Atamanın parmak izi (içerikten)";
    /// YER TUTUCU (Karar 5 madde 2).
    pub const P_ANALIZ_TOHUMU: &str = "Analiz tohumu";
    /// YER TUTUCU.
    pub const P_B: &str = "Referans atama sayısı (B)";
    /// YER TUTUCU.
    pub const P_ALFA: &str = "Analiz α'sı";
    /// YER TUTUCU.
    pub const P_SONUC_SUTUNU: &str = "Sonuç sütunu";
    /// YER TUTUCU.
    pub const P_SONUC_TURU: &str = "Sonuç türü";
    /// YER TUTUCU (spec §5.6).
    pub const P_ON_CEKIM_DENEME: &str = "Ön çekimdeki deneme sayısı";
    /// YER TUTUCU (spec §5.6).
    pub const P_ON_CEKIM_KABUL: &str = "Ön çekimdeki kabul sayısı";
    /// YER TUTUCU (spec §4.2).
    pub const P_ON_CEKIM_KABUL_ORANI: &str = "Ön çekimdeki kabul oranı";
    /// YER TUTUCU (spec §4.2).
    pub const P_ON_CEKIM_FARKLI: &str = "Ön çekimdeki farklı atama sayısı";
    /// YER TUTUCU (spec §4.2, K4).
    pub const P_FARKLI_ATAMA: &str = "B referans ataması arasında farklı atama sayısı";
    /// YER TUTUCU (spec §4.2).
    pub const P_EN_KUCUK_P: &str = "Ulaşılabilir en küçük p";
    /// YER TUTUCU (spec §4.2, Karar 2 madde 3).
    pub const P_TANIMSIZ: &str = "İstatistiği tanımsız referans ataması";
    /// YER TUTUCU (spec §5.1 madde 1).
    pub const P_AYNI_BOLUNME: &str = "Gözlenen atama gibi bölen referans ataması";
    /// YER TUTUCU (Karar 5 madde 6 düzeltmesi).
    pub const P_DUSEN_CEKILIS: &str = "En az bir tabakası düşen referans ataması";
    /// YER TUTUCU (spec §4.2).
    pub const P_SURE: &str = "Süre (saniye)";
    /// YER TUTUCU (plan, "Denetim kapsamı satırı").
    pub const P_DENETIM_KAPSAMI: &str = "Denetim kapsamı";
    /// YER TUTUCU (plan, "Sütun düzeni ve denetim kapsamının metni"; proje sahibi, 20 Aralık 2026).
    pub const DENETIM_KAPSAMI: &str = "Denetlenen: sütunların sırası ve başlıkları, grup sütunu \
     (satır satır), M (bit düzeyinde) ve veri özetleri (Parametreler'le). Dengede kullanılmayan \
     sütunların değerleri denetlenmez; bu değerler analizi etkilemez.";
    /// YER TUTUCU: JSON parçasının açıklaması; ardından " i/n" ve [`P_JSON_SONRA`].
    pub const P_JSON: &str = "Analiz JSON'u, parça";
    /// YER TUTUCU.
    pub const P_JSON_SONRA: &str = "— parçalar sırayla art arda birleştirilir";
}
