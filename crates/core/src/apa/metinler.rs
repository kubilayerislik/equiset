//! APA tablosunun pilot sonrası kesinleşecek metinleri (tasarım §10). Hepsi yer tutucudur;
//! kesin metin geldiğinde yalnızca burası değişir. '*' ile çevrili bölümler italik yazılır.

/// Karar sütununun başlığı; ardından " (*α* = .05)" gelir (§10/1).
pub const KARAR_BASLIK_TR: &str = "Karar";
/// Karar sütununun İngilizce başlığı.
pub const KARAR_BASLIK_EN: &str = "Decision";

/// Ham *p* < α (§10/1).
pub const KARAR_ANLAMLI_TR: &str = "Fark anlamlı";
/// Ham *p* ≥ α (§10/1).
pub const KARAR_ANLAMSIZ_TR: &str = "Fark anlamlı değil";
/// Ham *p* < α, İngilizce.
pub const KARAR_ANLAMLI_EN: &str = "Significant";
/// Ham *p* ≥ α, İngilizce.
pub const KARAR_ANLAMSIZ_EN: &str = "Not significant";

/// Tabloda herhangi bir bilgide eksik varsa Not'a eklenen cümle (§7.3, §10/5).
pub const NOT_EKSIK_TR: &str = "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır.";
/// Eksik cümlesi, İngilizce.
pub const NOT_EKSIK_EN: &str = "Summaries were computed from participants with available data.";

/// Dengelemede kullanılmayan (kapalı) bilgilerin dipnotu (§7.4, §10/6).
pub const DIPNOT_KAPALI_TR: &str = "Bu değişkenler dengelemede kullanılmamıştır.";
/// Kapalı bilgilerin dipnotu, İngilizce.
pub const DIPNOT_KAPALI_EN: &str = "These variables were not used for balancing.";

/// Karar sütununun açıklaması; Not'ta bugünkü *p*/SMD cümlesinin hemen ardından gelir (§7.5).
/// Geçici cümle, pilot sonrası kesinleşecek (§10/4: *p*/SMD ve CONSORT cümleleriyle tek cümlede
/// birleşecek). İçerik şartı: dengelenen bilgilerde *p* tasarım gereği yüksektir; dengelemede
/// kullanılmayan bilgilerde gerçek bir fark olmasa da yaklaşık α oranında "anlamlı" sonuç beklenir.
pub const NOT_KARAR_TR: &str = "Karar sütunu *p* değerini *α* ile karşılaştırır; dengelenen değişkenlerde *p* değerleri tasarım gereği yüksektir, dengelemede kullanılmayan değişkenlerde ise gruplar arasında gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir.";
/// Karar açıklaması, İngilizce; pilot sonrası kesinleşecek.
pub const NOT_KARAR_EN: &str = "The Decision column compares *p* with *α*; for balanced variables, *p* values are high by design, whereas for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference between the groups.";
