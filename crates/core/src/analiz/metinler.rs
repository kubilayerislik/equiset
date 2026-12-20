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

/// İç hata.
pub const IC_HATA: &str = "İç hata";
