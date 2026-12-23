//! APA tablosunun pilot sonrası kesinleşen metinleri (tasarım §10). Kesin metinler
//! `docs/superpowers/specs/2026-12-20-v031-metin-tablosu.md`'nin "Kararlar" bölümündedir (proje
//! sahibi, 20 Aralık 2026). '*' ile çevrili bölümler italik yazılır.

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

/// Sayı satırının adının eki (§10/2): Türkçe tabloda "Ort. (SS)".
pub const SAYI_SATIRI_TR: &str = ", Ort. (SS)";
/// Sayı satırının adının eki, İngilizce tabloda "*M* (*SD*)".
pub const SAYI_SATIRI_EN: &str = ", *M* (*SD*)";

/// Tabloda herhangi bir bilgide eksik varsa Not'a eklenen cümle (§7.3, §10/5).
pub const NOT_EKSIK_TR: &str = "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır.";
/// Eksik cümlesi, İngilizce.
pub const NOT_EKSIK_EN: &str = "Summaries were computed from participants with available data.";

/// Dengelemede kullanılmayan (kapalı) bilgilerin dipnotu (§7.4, §10/6).
pub const DIPNOT_KAPALI_TR: &str = "Bu değişkenler dengelemede kullanılmamıştır.";
/// Kapalı bilgilerin dipnotu, İngilizce.
pub const DIPNOT_KAPALI_EN: &str = "These variables were not used for balancing.";

/// Birleşik Not cümlesi (§7.5, §10/4): *p* değerlerinin betimleyici olduğu, dengeyi SMD'nin
/// gösterdiği ve Karar sütununun nasıl okunacağı. Not'ta test cümlelerinden sonra gelir.
pub const NOT_P_TR: &str = "Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir.";
/// Birleşik Not cümlesi, İngilizce.
pub const NOT_P_EN: &str = "Because groups were formed by rerandomization, *p* values are descriptive; balance is shown by the SMD. For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference.";
