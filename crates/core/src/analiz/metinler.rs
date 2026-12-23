//! Analiz modunun metinleri (spec §4.3). Kesin metinler proje sahibinindir (23 Aralık 2026;
//! metin tablosu `docs/superpowers/specs/2026-12-21-v050-analiz-metinleri.md`, "Durum" sütunu
//! "Kesin (23 Aralık)"). Metin değişirse yalnızca burası ve tablo değişir.
//!
//! **Dil anahtarı** (Görev 11 kararı 8, proje sahibi, 21 Aralık 2026). Metinler dile göre
//! modüllerde durur: Türkçe [`tr`]. İngilizce, v0.4.0'da aynı adlarla bir `en` modülü olarak
//! eklenir; kullanan kod modülü dile göre seçer. Bugün etkin tek dil Türkçedir. İngilizce
//! karşılıklar metin tablosunun "İngilizce" sütunundadır.
//!
//! `…_ONCE` / `…_SONRA` gibi parçalara bölünen cümleler, tablodaki tam cümleden aynı yerlerden
//! bölünmüştür; parçalar arasına birer boşluk ve değişen yer ({N}, {sütun adları} …) gelir.

/// Türkçe metinler.
pub mod tr {

    // 4.1 madde 3: denetim iletileri.

    /// Desteklenmeyen sürüm (spec §4.1 madde 3, §5.4); ardından " ({sürüm}). " ve
    /// [`SURUM_DESTEKLENEN`] yazılır.
    pub const SURUM_DESTEKLENMIYOR: &str =
        "Bu dosya, analizin desteklemediği bir Equiset sürümüyle üretilmiş";
    /// Desteklenen sürümler.
    pub const SURUM_DESTEKLENEN: &str =
        "Analiz, Equiset v0.2.0 ve sonraki sürümlerin sonuç dosyalarıyla çalışır.";

    /// `Satır no` sütunu kuralı bozulmuş (plan, "`Satır no` kuralı"); ardından " [`SATIR`]
    /// {satır}: “{değer}”, {neden}." yazılır.
    pub const SATIR_NO_GECERSIZ: &str = "Atama sayfasındaki \u{201c}Satır no\u{201d} sütunu \
     değiştirilmiş. Bu sütun her kişinin özgün dosyadaki Excel satır numarasını tutar; her değer \
     birbirinden farklı bir pozitif tam sayı olmalıdır.";
    /// `Satır no` değeri başka bir satırda da var.
    pub const SATIR_NO_YINELENEN: &str = "bu değer başka bir satırda da var";
    /// `Satır no` değeri pozitif tam sayı değil.
    pub const SATIR_NO_TAM_SAYI_DEGIL: &str = "pozitif tam sayı değil";

    /// Dosya ile tasarım uyuşmuyor (spec §4.1 madde 3); ardından ": " ve neden yazılır.
    pub const YENIDEN_URETILEMEDI: &str =
        "Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor";
    /// Grup sütununda tanınmayan grup adı; ardından ": [`SATIR_KUCUK`] {satır}, “{değer}”".
    pub const GRUP_TANINMIYOR: &str = "Grup sütununda tanınmayan bir grup adı var";
    /// Atama sayfasının özgün ve ek sütunları sonuç dosyasındakiyle aynı değil.
    pub const SUTUNLAR_UYUSMUYOR: &str =
        "Atama sayfasının sütunları Equiset'in yazdığı sırada değil";
    /// İlk farklı sütun: beklenen sütunun adından önce.
    pub const SUTUN_BEKLENEN: &str = "beklenen";
    /// İlk farklı sütun: bulunan sütunun adından önce.
    pub const SUTUN_BULUNAN: &str = "bulunan";
    /// Beklenen konumda sütun yok.
    pub const SUTUN_YOK: &str = "(sütun yok)";
    /// Sonuç sütununun yeri.
    pub const SONUC_SUTUNU_EN_SAGA: &str = "Sonuç sütununu en sağa, Equiset'in eklediği dört \
     sütundan (Satır no, Grup, Tabaka, Atanmama nedeni) sonra ekleyin; özgün sütunların yerini ve \
     adını değiştirmeyin.";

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
    /// Yeniden üretim tutmadı ve Atama'daki satır sayısı Parametreler'deki kişi sayısından az
    /// (spec §4.1 madde 3; düzeltme turu 1, seçenek B; kesin metinlerin koşulları, madde 7):
    /// iletinin sonuna eklenir.
    pub const SATIR_SILMEYIN: &str =
        "Sonucu olmayan kişinin satırını silmeyin; sonuç hücresini boş bırakın.";
    /// M bit düzeyinde tutmadı (spec §5.7, Karar 3 madde 2).
    pub const M_TUTMADI: &str = "Atamanın M değeri yeniden üretilemedi; dosya, kaydedilen \
     tasarımla uyuşmuyor";
    /// Veri özetleri Parametreler'dekilerle aynı değil; ardından ": “{sütun}”" yazılır (kesin
    /// metinlerin koşulları, madde 6).
    pub const VERI_OZETI_FARKLI: &str =
        "Atama dosyasındaki bir sütunun değerleri atamadan sonra değiştirilmiş";

    /// Kimlik yerine `Satır no` gösterilirken ve satır numarasından önce önek ("Satır 17").
    pub const SATIR: &str = "Satır";
    /// Cümle içinde satır numarasından önce ("satır 17"): tanınmayan grup adı nedeni.
    pub const SATIR_KUCUK: &str = "satır";

    // Sorunlu hücreler listesinde görünmeyen değerlerin adı (düzeltme turu 1).

    /// Yalnızca boşluk içeren metin.
    pub const DEGER_BOSLUK: &str = "(yalnızca boşluk)";
    /// Formülün verdiği boş metin.
    pub const DEGER_BOS_METIN: &str = "(formülden boş metin)";
    /// Tarih hücresi.
    pub const DEGER_TARIH: &str = "(tarih)";
    /// Mantıksal hücre, doğru (Excel'in Türkçe adı).
    pub const MANTIKSAL_DOGRU: &str = "DOĞRU";
    /// Mantıksal hücre, yanlış (Excel'in Türkçe adı).
    pub const MANTIKSAL_YANLIS: &str = "YANLIŞ";

    // 4.1 madde 8: sayı olmayan değer iletisi.

    /// Sonuç sütununda sayı olmayan değer.
    pub const SAYI_DEGIL: &str = "Sonuç sütununda sayı olmayan değerler var. Eksik sonuç için hücreyi \
     boş bırakın; NA, - ya da metin olarak yazılmış sayı kabul edilmez.";

    // 4.1 madde 5: iki değerli sonuç.

    /// 0/1 dışındaki iki değerli kodlar ve "Evet"/"Hayır" metni.
    pub const IKI_DEGERLI_KOD: &str = "Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın \
     gerçekleştiğini gösterir. Sütunu 0/1 olarak yeniden kodlayın.";
    /// İkiden fazla seçenekli sonuç.
    pub const IKIDEN_FAZLA_SECENEK: &str = "İkiden fazla seçenekli sonuç desteklenmez.";

    /// Listenin son satırında, listelenmeyen sorunlu hücrelerin sayısından önce.
    pub const VE_KALAN: &str = "Listelenmeyen hücre sayısı";

    // §5.6: ön çekim.

    /// Ön çekimde hiçbir atama kabul edilmedi; ardından " ({deneme} [`DENEME`])." yazılır.
    pub const ON_CEKIM_KABUL_YOK: &str = "Analiz yapılamıyor: ön çekimde, atamadaki denge eşiğini \
     karşılayan hiçbir referans ataması bulunamadı";
    /// Deneme sayısından sonra.
    pub const DENEME: &str = "deneme";

    // Parametreler okunamadı ayrıntıları (çekirdeğin `ParametrelerOkunamadi` iletisine eklenir).

    /// Sayfa yok: “{sayfa}” ve ardından bu.
    pub const OKUNAMADI_SAYFA_YOK: &str = "sayfası yok";
    /// `{arac_surumu}` ve ardından bu.
    pub const OKUNAMADI_DEGER_METIN_DEGIL: &str = "değeri metin değil";
    /// `{arac_surumu}` ve ardından bu.
    pub const OKUNAMADI_SATIR_YOK: &str = "satırı yok";
    /// `{arac_surumu}`, bu, ": " ve sürüm metni.
    pub const OKUNAMADI_SURUM: &str = "okunamadı";
    /// `atama_basliklari, ` ve ardından bu.
    pub const OKUNAMADI_EK_SUTUNLAR: &str = "Equiset'in eklediği sütunlarla bitmiyor";
    /// Kimlik sütunu özgün sütunlarda yok: bu, “{sütun}” (sütunun adı) ve
    /// [`OKUNAMADI_KIMLIK_SONRA`].
    pub const OKUNAMADI_KIMLIK_ONCE: &str = "kimlik sütunu";
    /// Kimlik sütununun adından ya da sıra numarasından sonra.
    pub const OKUNAMADI_KIMLIK_SONRA: &str = "yok";
    /// Kimlik sütununun adı hiçbir yerde yoksa: [`OKUNAMADI_KIMLIK_ONCE`], "({n}" ve bu, ")" ve
    /// [`OKUNAMADI_KIMLIK_SONRA`]: "kimlik sütunu ({n}. sütun) yok" ({n} 1'den sayılan sıra).
    pub const OKUNAMADI_KIMLIK_SIRA: &str = ". sütun";

    // Koruma kuralları (proje sahibi, 20–23 Aralık 2026).

    /// K2: histogram verilmediğinde onun yerine yazılan cümle.
    pub const HISTOGRAM_YOK: &str = "Gruplar küçük olduğu için randomizasyon dağılımının histogramı \
     gösterilmiyor; histogram tek tek kişilerin sonuçlarını ele verebilirdi.";
    /// K5 ve S4: küçük örnek uyarısı (`AnalizSonucu::kucuk_ornek_uyarisi`); tahmin varken analiz
    /// örneğinin, yokken sonucu olanların küçüklüğünü kapsar (kesin metinlerin koşulları, madde 5).
    pub const KUCUK_ORNEK_UYARISI: &str = "Gruplar küçük olduğu için bu dosyadaki özet değerler bile \
     tek tek kişilerin sonuçlarını ya da kimin sonucunun eksik olduğunu ele verebilir. Bu dosyayı \
     kişisel veri içeren bir dosya gibi saklayın ve paylaşın.";
    /// K5'in genişlemesi (proje sahibi, 23 Aralık 2026): küçük tabaka uyarısı
    /// (`AnalizSonucu::kucuk_tabaka_uyarisi`). Özet'in başında, [`KUCUK_ORNEK_UYARISI`]
    /// yazılmadığında yazılır.
    pub const KUCUK_TABAKA_UYARISI: &str = "Bazı tabakalar küçük olduğu için bu dosyadan kimin \
     sonucunun eksik olduğu çıkarılabilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın \
     ve paylaşın.";

    /// S2 (proje sahibi, 20 Aralık 2026): analiz örneğinde denge verilmediğinde
    /// (`AnalizSonucu::analiz_ornegi_dengesi_yok`) Excel'de ve ekranda onun yerine yazılan cümle.
    pub const ANALIZ_ORNEGI_DENGESI_YOK: &str = "Bu sayfa gösterilmiyor: gruplar küçük ya da sonucu \
     eksik kişi çok az olduğu için tablo, tek tek kişilerin bilgilerini ele verebilirdi.";

    /// K3a/K3b (proje sahibi, 21 Aralık 2026): analiz örneğinde dengede gösterilmeyen satırların
    /// özet satırı, sayıdan önce. Cümle: "Az kişili seçenekleri korumak için {N} satır
    /// gösterilmiyor." Sayım (`AnalizOrnegiDengesi::az_kisili_secenek`), gizlenen eksik veri
    /// göstergesi satırlarını ve tamamlayıcı gizlenen seçenekleri de kapsar; K3e'nin çıkardığı
    /// tabakalama sütunu satırlarını kapsamaz.
    pub const AZ_KISILI_SECENEK_ONCE: &str = "Az kişili seçenekleri korumak için";
    /// K3a/K3b: özet satırında sayıdan sonra.
    pub const AZ_KISILI_SECENEK_SONRA: &str = "satır gösterilmiyor.";

    /// K3d (proje sahibi, 22 Aralık 2026): Tabakalar tablosunun altındaki özet satırı, sayıdan
    /// önce. Cümle: "Az kişili tabakaları korumak için {N} tabakada sonucu olan kişi sayıları
    /// gösterilmiyor."
    pub const K3D_TABAKA_ONCE: &str = "Az kişili tabakaları korumak için";
    /// K3d: sayıdan sonra.
    pub const K3D_TABAKA_SONRA: &str = "tabakada sonucu olan kişi sayıları gösterilmiyor.";
    /// K3d (proje sahibi, 22 Aralık 2026): Tabakalar'da gizlenen tabakanın "Sonucu olan"
    /// hücrelerine boş yerine yazılan metin.
    pub const K3D_GIZLI: &str = "gizli";

    /// K3e (proje sahibi, 23 Aralık 2026): analiz örneğinde dengede satırların üstündeki cümle,
    /// sütun adlarından önce. Cümle "Tabakalamada kullanılan bilgiler ({sütun adları}) bu sayfada
    /// yok: …" biçimindedir: bu parça, parantez içinde ", " ile birleştirilmiş sütun adları
    /// (`AnalizOrnegiDengesi::tabakalama_sutunlari`, dosya sırasıyla) ve [`K3E_SONRA`].
    pub const K3E_ONCE: &str = "Tabakalamada kullanılan bilgiler";
    /// K3e: sütun adlarından sonra.
    pub const K3E_SONRA: &str = "bu sayfada yok: analiz her tabakayı kendi içinde karşılaştırıp \
     tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu bilgiler tahminde zaten dengelidir.";

    /// İç hata.
    pub const IC_HATA: &str = "İç hata";

    // -------------------------------------------------------------------------------------------
    // Analiz Excel'i (Görev 11; spec §4.2, §4.3). Sayfa adları spec §4.2'dendir.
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

    /// Listedeki toplam kişi (Görev 11 kararı 3).
    pub const ETIKET_LISTEDE: &str = "Listedeki kişi";
    /// Atanan kişi sayısı (spec §5.8).
    pub const ETIKET_ATANAN: &str = "Atanan";
    /// Sonucu olan kişi sayısı (spec §5.8).
    pub const ETIKET_SONUCLU: &str = "Sonucu olan";
    /// Analize giren kişi sayısı (spec §5.8).
    pub const ETIKET_ANALIZE_GIREN: &str = "Analize giren";

    // Özet.

    /// Sonuç sütununun adı.
    pub const ETIKET_SONUC_SUTUNU: &str = "Sonuç sütunu";
    /// Sonuç türü (spec §5.3).
    pub const ETIKET_SONUC_TURU: &str = "Sonuç türü";
    /// Spec §5.3.
    pub const TUR_SAYI: &str = "Sayı";
    /// Spec §5.3.
    pub const TUR_EVET_HAYIR: &str = "Evet/hayır (0/1)";
    /// Analiz α'sı (spec §5.10).
    pub const ETIKET_ANALIZ_ALFA: &str = "Analiz α'sı";
    /// Spec K7.
    pub const ETIKET_ORTALAMA: &str = "Tabaka ağırlıklı ortalama";
    /// Spec K7, 0/1 sonuç.
    pub const ETIKET_ORAN: &str = "Tabaka ağırlıklı oran";
    /// Spec K7.
    pub const ETIKET_SS: &str = "Standart sapma (ağırlıksız)";
    /// Spec §4.2.
    pub const ETIKET_G: &str = "Hedges' g";
    /// K1 (spec §4.2, §5.8): grup küçük olduğu için grup özetleri verilmiyor.
    pub const NEDEN_KUCUK_GRUP: &str = "Gruplardan birinde analize giren kişi sayısı 3'ten az olduğu \
     için grupların özet değerleri verilmiyor; bu değerler tek tek kişilerin sonuçlarını ele \
     verebilirdi.";
    /// Spec K6: SD_p = 0.
    pub const NEDEN_SDP_SIFIR: &str = "Her grupta bütün sonuçlar birbirine eşit olduğu için \
     (birleşik standart sapma 0) g hesaplanamıyor.";
    /// Spec §4.1 madde 1, sayı sonucu; ardından " ({grup1} − {grup2})" gelir.
    pub const ETIKET_ETKI: &str = "Tahmin edilen etki, τ̂";
    /// Spec §4.1 madde 5, 0/1 sonucu; ardından " ({grup1} − {grup2})" gelir.
    pub const ETIKET_ORAN_FARKI: &str = "Oranlar arasındaki fark, τ̂";
    /// Karar 4.
    pub const ETIKET_P: &str = "p (iki yönlü)";
    /// Karar 4.
    pub const ETIKET_KARAR: &str = "Karar";
    /// Karar 4: p ≤ α.
    pub const KARAR_ANLAMLI: &str = "Anlamlı (p ≤ α)";
    /// Karar 4: p > α.
    pub const KARAR_ANLAMSIZ: &str = "Anlamlı değil (p > α)";
    /// Karar 5 madde 3.
    pub const ETIKET_MC_SE: &str = "p'nin Monte Carlo standart hatası";
    /// Karar 5 madde 3: |p − α| < 2·SE.
    pub const MC_DUYARLI: &str = "p, α'ya Monte Carlo standart hatasının iki katından daha yakın; \
     bu yüzden karar, referans atamaların rastgele seçiminden etkilenebilir. Raporda p'yi standart \
     hatasıyla birlikte verin.";
    /// Karar 4: aralık etiketinin düzeyden önceki kısmı ("%95").
    pub const ARALIK_ONEK: &str = "%";
    /// Karar 4: aralık etiketinin düzeyden sonraki kısmı.
    pub const ETIKET_ARALIK: &str = "güven aralığı (alt, üst)";
    /// Karar 4 madde 6: sınırsız aralık.
    pub const ARALIK_SINIRSIZ: &str = "Güven aralığı sınırsız: referans atamalarının α/2'den büyük \
     bir bölümü, etki ne olursa olsun en az gözlenen kadar uç sonuç verdiği için hiçbir etki \
     değeri reddedilemiyor.";
    /// Spec §4.1 madde 5: 0/1 sonuçta aralık verilmez.
    pub const ARALIK_IKILI_YOK: &str = "Evet/hayır sonuçta güven aralığı verilmez: aralığın dayandığı \
     \u{201c}herkeste aynı etki\u{201d} varsayımı 0/1 bir sonuçta geçerli olamaz.";
    /// Karar 2, boş tabaka kuralı madde 4: gözlenen atamada τ̂ tanımsız. Bu durumda Özet'in
    /// yorum cümleleri yazılmaz; bu cümle tek başına kalır (kesin metinlerin koşulları, madde 1).
    pub const TAU_TANIMSIZ: &str = "Bütün tabakalar düştü: her tabakada gruplardan birinde sonucu \
     olan kimse yok. Etki ve p hesaplanamıyor; yalnızca ayrılma raporu verilir.";
    /// Karar 3 madde 4; kesin metinlerin koşulları, madde 2. Tasarım cümlesi, {N}'den önce. Cümle
    /// tek kalıptır: "Listedeki {N} kişiden {m} kişi atandı ({nedenler} dışarıda kaldı). Etki
    /// tahmini listenin tamamı için değil, atananlar içindir." {nedenler}: "{e}
    /// [`TASARIM_EKSIK`]", "{r} [`TASARIM_RASTGELE`]" ya da ikisi ", " ile; sıfır olan neden
    /// yazılmaz. Herkes atandıysa ya da tahmin yoksa cümle yazılmaz.
    pub const TASARIM_ONCE: &str = "Listedeki";
    /// {N}'den sonra.
    pub const TASARIM_ORTA: &str = "kişiden";
    /// {m}'den sonra, parantezden önce.
    pub const TASARIM_ATANDI: &str = "kişi atandı";
    /// {e}'den sonra: eksik bilgi yüzünden dışarıda kalanlar.
    pub const TASARIM_EKSIK: &str = "kişi eksik bilgi yüzünden";
    /// {r}'den sonra: rastgele seçimle dışarıda kalanlar.
    pub const TASARIM_RASTGELE: &str = "kişi rastgele seçimle";
    /// Nedenlerden sonra, parantezin içinde.
    pub const TASARIM_DISARIDA: &str = "dışarıda kaldı";
    /// Parantezden ve noktadan sonraki cümle.
    pub const TASARIM_SONRA: &str = "Etki tahmini listenin tamamı için değil, atananlar içindir.";
    /// Spec §4.1 madde 1 (a).
    pub const IKI_KATMAN_A: &str = "Bu tahmin sonucu olan kişileri karşılaştırır; tabakalar \
     atamadaki paylarıyla ağırlıklandırılmıştır.";
    /// Spec §4.1 madde 1 (b): hiçbir tabaka düşmediyse.
    pub const IKI_KATMAN_B: &str = "Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu \
     olanlara benziyorsa, tahmin bütün atananlar için de geçerlidir.";
    /// Spec §4.1 madde 1 (b): bazı tabakalar düştüyse [`IKI_KATMAN_B`] yerine (kesin metinlerin
    /// koşulları, madde 4).
    pub const IKI_KATMAN_B_DUSEN: &str = "Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu \
     olanlara benziyorsa, tahmin düşmeyen tabakalardaki bütün atananlar için de geçerlidir.";
    /// Karar 1 madde 5.
    pub const SIFIR_HIPOTEZI: &str = "p değeri, \u{201c}müdahale ne sonucu ne de ayrılmayı \
     etkiledi\u{201d} birleşik sıfır hipotezini sınar.";
    /// Karar 1 madde 5; yalnızca aralık verildiğinde.
    pub const ARALIK_VARSAYIMI: &str = "Güven aralığı iki varsayıma dayanır: etki herkeste aynıdır \
     ve müdahale kimin ayrıldığını etkilemez.";
    /// Spec §4.1 madde 6.
    pub const COKLU_KARSILASTIRMA: &str = "Aynı dosyadaki birden fazla sonuç sütunu analiz edilirse \
     her biri ayrı bir testtir; bazıları yalnızca şans eseri anlamlı çıkabilir. Analiz edeceğiniz \
     sonuçları önceden belirleyin.";
    /// Spec §4.1 madde 9, sayıdan önce.
    pub const ATANMAYAN_ONCE: &str = "Atanmamış";
    /// Spec §4.1 madde 9, sayıdan sonra.
    pub const ATANMAYAN_SONRA: &str = "kişinin sonuç hücresi dolu; bu değerler analize katılmadı. \
     Beklenmiyorsa veri girişini kontrol edin.";

    // Ayrılma.

    /// Karar 1 madde 3.
    pub const ETIKET_GENEL_AYRILMA: &str = "Genel ayrılma";
    /// Spec §5.2. Ardından parantez içinde grup adlarıyla yön gelir: "({grup1} − {grup2})"
    /// (beş noktadaki kararlar 1).
    pub const ETIKET_AYRILMA_FARKI: &str = "Ayrılma farkı";
    /// Spec §4.1 madde 2.
    pub const ETIKET_AYRILMA_P: &str = "Ayrılma farkının p'si (iki yönlü)";
    /// Bölüm 3.
    pub const ETIKET_WWC_TEMKINLI: &str = "WWC sınıflandırması, temkinli sınır";
    /// Bölüm 3.
    pub const ETIKET_WWC_IYIMSER: &str = "WWC sınıflandırması, iyimser sınır";
    /// Bölüm 3.
    pub const WWC_DUSUK: &str = "Düşük ayrılma";
    /// Bölüm 3.
    pub const WWC_YUKSEK: &str = "Yüksek ayrılma";
    /// Bölüm 3.
    pub const ETIKET_KAYNAK: &str = "Kaynak";

    // Analiz örneğinde denge.

    /// Karar 1 madde 4.
    pub const ETIKET_BILGI: &str = "Bilgi";
    /// Karar 1 madde 4.
    pub const ETIKET_SECENEK: &str = "Seçenek";
    /// Karar 1 madde 4; Görev 11 kararı 1.
    pub const ETIKET_SMD_ATAMA: &str = "SMD (atamada)";
    /// Karar 1 madde 4; Görev 11 kararı 1.
    pub const ETIKET_SMD_ANALIZ: &str = "SMD (analiz örneğinde)";
    /// Analiz örneğindeki grup toplamları satırı. Sayılar Özet'teki "Analize giren" ile aynı
    /// kişileri sayar (düşmeyen tabakalarda sonucu olanlar), bu yüzden etiket de aynıdır.
    pub const ETIKET_N_ANALIZ: &str = "Analize giren";

    // Tabakalar.

    /// Spec §4.2.
    pub const ETIKET_TABAKA: &str = "Tabaka";
    /// m_s.
    pub const ETIKET_M_S: &str = "Atanan kişi, toplam (m_s)";
    /// Görev 8 kararı 1.
    pub const ETIKET_TASARIM_AGIRLIGI: &str = "Tasarım ağırlığı";
    /// Görev 8 kararı 1.
    pub const ETIKET_ANALIZ_AGIRLIGI: &str = "Analizde kullanılan ağırlık";
    /// Spec §4.2.
    pub const ETIKET_DURUM: &str = "Durum";
    /// Görev 8 kararı 1: düşen tabakanın işareti.
    pub const DUSTU: &str = "düştü";
    /// Görev 8 kararı 1: düşen tabakanın analiz ağırlığı.
    pub const TIRE: &str = "—";
    /// Karar 2, boş tabaka kuralı madde 6: yalnızca bazı tabakalar düştüyse; hepsi düştüyse
    /// yazılmaz (kesin metinlerin koşulları, madde 3).
    pub const DUSEN_TABAKA: &str = "\u{201c}düştü\u{201d} işaretli tabakalarda gruplardan birinde \
     sonucu olan kimse kalmadığı için bu tabakalar analize girmedi. Kalan tabakaların ağırlıkları, \
     toplamları 1 olacak biçimde yeniden ölçeklendi; bu yüzden tahmin düşen tabakaları temsil \
     etmez.";
    /// Karar 2, boş tabaka kuralı madde 6: hesap dışında kalan atananların payı.
    pub const ETIKET_HESAP_DISI: &str = "Düşen tabakalardaki atanan kişilerin payı";

    // Randomizasyon dağılımı.

    /// Spec K12.
    pub const DAGILIM_ACIKLAMA: &str = "Etki yokken (τ₀ = 0) referans atamalarında istatistiğin \
     dağılımı; 40 eşit genişlikte sınıf. p, gözlenen τ̂'nın bu dağılımın neresine düştüğüne \
     bakar.";
    /// Spec K12.
    pub const ETIKET_SINIF_ALT: &str = "Sınıfın alt sınırı";
    /// Spec K12.
    pub const ETIKET_SINIF_UST: &str = "Sınıfın üst sınırı";
    /// Spec K12.
    pub const ETIKET_SIKLIK: &str = "Sıklık";
    /// Gözlenen τ̂'nın düştüğü sınıfın işareti.
    pub const GOZLENEN_ISARETI: &str = "◀ gözlenen τ̂";
    /// Spec K12.
    pub const ETIKET_GOZLENEN: &str = "Gözlenen τ̂";
    /// Spec K12.
    pub const ETIKET_TANIMSIZ: &str =
        "İstatistiği hesaplanamayan referans ataması (histogramda yok)";
    /// Görev 11 kararı 7: τ̂ tanımsızken histogramın yerindeki cümle.
    pub const DAGILIM_TAU_YOK: &str =
        "Bütün tabakalar düştüğü için randomizasyon dağılımı gösterilmiyor.";

    // Parametreler (sonuç dosyasındaki düzen: Anahtar, Açıklama, Değer; Görev 11 kararı 5).

    /// Sütun başlığı.
    pub const ETIKET_ANAHTAR: &str = "Anahtar";
    /// Sütun başlığı.
    pub const ETIKET_ACIKLAMA: &str = "Açıklama";
    /// Sütun başlığı.
    pub const ETIKET_DEGER: &str = "Değer";
    /// Spec §4.2.
    pub const P_ARAC_SURUMU: &str = "Araç sürümü";
    /// Görev 11 kararı 4; çalışma ölçümü.
    pub const P_ANALIZ_ZAMANI: &str = "Analiz zamanı (UTC; her çalıştırmada değişir)";
    /// Beş noktadaki kararlar 2: değer atama dosyasından olduğu gibi.
    pub const P_ATAMA_ZAMANI: &str = "Atama zamanı (atama dosyasından)";
    /// Spec §5.5.
    pub const P_DOSYA_SHA256: &str = "Analiz edilen dosyanın SHA-256'sı";
    /// Spec §5.5.
    pub const P_PARMAK_IZI: &str = "Atamanın parmak izi (dosya içeriğinden hesaplanır)";
    /// Karar 5 madde 2.
    pub const P_ANALIZ_TOHUMU: &str = "Analiz tohumu (atamanın tohumundan türetilir)";
    /// Spec §4.2.
    pub const P_B: &str = "Referans atama sayısı (B)";
    /// Spec §4.2.
    pub const P_ALFA: &str = "Analiz α'sı";
    /// Sonuç sütununun adı.
    pub const P_SONUC_SUTUNU: &str = "Sonuç sütunu";
    /// Spec §5.3.
    pub const P_SONUC_TURU: &str = "Sonuç türü";
    /// Spec §5.6; çalışma ölçümü.
    pub const P_ON_CEKIM_DENEME: &str =
        "Ön çekim (süre tahmini için): deneme sayısı (her çalıştırmada değişebilir)";
    /// Spec §5.6; çalışma ölçümü.
    pub const P_ON_CEKIM_KABUL: &str =
        "Ön çekim: kabul edilen atama sayısı (her çalıştırmada değişebilir)";
    /// Spec §4.2; çalışma ölçümü.
    pub const P_ON_CEKIM_KABUL_ORANI: &str = "Ön çekim: kabul oranı (her çalıştırmada değişebilir)";
    /// Spec §4.2; çalışma ölçümü.
    pub const P_ON_CEKIM_FARKLI: &str =
        "Ön çekim: birbirinden farklı atama sayısı (her çalıştırmada değişebilir)";
    /// Spec §4.2, K4.
    pub const P_FARKLI_ATAMA: &str =
        "B referans ataması içinde birbirinden farklı olanların sayısı";
    /// Spec §4.2.
    pub const P_EN_KUCUK_P: &str = "Ulaşılabilir en küçük p";
    /// Spec §4.2, Karar 2 madde 3.
    pub const P_TANIMSIZ: &str = "İstatistiği hesaplanamayan referans ataması sayısı";
    /// Spec §5.1 madde 1.
    pub const P_AYNI_BOLUNME: &str =
        "Gözlenen atamayla aynı bölünmeyi veren referans ataması sayısı";
    /// Karar 5 madde 6 düzeltmesi.
    pub const P_DUSEN_CEKILIS: &str = "En az bir tabakası düşen referans ataması sayısı";
    /// Spec §4.2; çalışma ölçümü.
    pub const P_SURE: &str = "Analiz süresi (saniye; her çalıştırmada değişir)";
    /// Plan, "Denetim kapsamı satırı".
    pub const P_DENETIM_KAPSAMI: &str = "Denetim kapsamı";
    /// Plan, "Sütun düzeni ve denetim kapsamının metni"; kesin metinlerin koşulları, madde 6.
    pub const DENETIM_KAPSAMI: &str = "Denetlenenler: sütunların sırası ve başlıkları, grup sütunu \
     (satır satır, atama yeniden üretilerek), M değeri (bit düzeyinde) ve kimlik sütunu, \
     dengelenen bilgiler ile APA tablosunda gösterilen bilgilerin veri özetleri (Parametreler'deki \
     kayıtla). Öteki sütunların değerleri denetlenmez; bu değerler analizi etkilemez.";
    /// JSON parçasının açıklaması; ardından " {i}/{n} " ve [`P_JSON_SONRA`].
    pub const P_JSON: &str = "Analiz JSON'u, parça";
    /// JSON parçasının açıklaması, parça numarasından sonra.
    pub const P_JSON_SONRA: &str = "— parçalar sırayla art arda birleştirilir";
}
