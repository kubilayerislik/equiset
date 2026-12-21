//! Analiz modunun pilot sonrası kesinleşecek metinleri (spec §4.3). Hepsi yer tutucudur; kesin
//! metin geldiğinde yalnızca burası değişir.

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
pub const SATIR_SILMEYIN: &str = "Ayrılan kişinin satırını silmeyin, sonuç hücresini boş bırakın.";
/// M bit düzeyinde tutmadı (spec §5.7, Karar 3 madde 2).
pub const M_TUTMADI: &str = "Atamanın M değeri yeniden üretilemedi; dosya ile tasarım uyuşmuyor";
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
/// eksik veri göstergesi satırlarını ve tamamlayıcı gizlenen seçenekleri de kapsar (eski yer
/// tutucu: "Az kişili N seçenek gösterilmiyor.").
pub const AZ_KISILI_SECENEK_ONCE: &str = "Az kişili seçenekleri korumak için";
/// YER TUTUCU (K3a/K3b): özet satırında sayıdan sonra.
pub const AZ_KISILI_SECENEK_SONRA: &str = "satır gösterilmiyor.";

/// İç hata.
pub const IC_HATA: &str = "İç hata";
