//! Türkçe metinler.

use super::{ApaMetinleri, Metinler, SayfaAdlari};

/// Türkçe metin kümesi.
pub const TR: Metinler = Metinler {
    apa: ApaMetinleri {
        karar_baslik: "Karar",
        karar_anlamli: "Fark anlamlı",
        karar_anlamsiz: "Fark anlamlı değil",
        sayi_satiri: ", Ort. (SS)",
        not_eksik: "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır.",
        dipnot_kapali: "Bu değişkenler dengelemede kullanılmamıştır.",
        not_p: "Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir.",
    },
    sayfa: SayfaAdlari {
        atama: "Atama",
        denge: "Denge raporu",
        parametreler: "Parametreler",
        apa_tr: "APA Tablo",
        apa_en: "APA Table",
    },
};
