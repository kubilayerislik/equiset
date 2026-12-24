//! İngilizce metinler.

use super::{ApaMetinleri, Metinler, SayfaAdlari};

/// İngilizce metin kümesi.
pub const EN: Metinler = Metinler {
    apa: ApaMetinleri {
        karar_baslik: "Decision",
        karar_anlamli: "Significant",
        karar_anlamsiz: "Not significant",
        sayi_satiri: ", *M* (*SD*)",
        not_eksik: "Summaries were computed from participants with available data.",
        dipnot_kapali: "These variables were not used for balancing.",
        not_p: "Because groups were formed by rerandomization, *p* values are descriptive; balance is shown by the SMD. For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference.",
    },
    // Sayfa adları taslaktır (kesin metinleri proje sahibi verir; plan Görev 12). APA
    // sayfalarının adları her dilde aynıdır.
    sayfa: SayfaAdlari {
        atama: "Assignment",
        denge: "Balance report",
        parametreler: "Parameters",
        apa_tr: "APA Tablo",
        apa_en: "APA Table",
    },
};
