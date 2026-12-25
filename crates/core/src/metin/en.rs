//! İngilizce metinler.

use super::{ApaMetinleri, AyrintiMetinleri, DegerMetinleri, HataMetinleri, Metinler, SayfaAdlari};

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
    // Ayrıntılar taslaktır (plan Görev 12).
    ayrinti: AyrintiMetinleri {
        sayfa: ayrinti::sayfa,
        baslik_satiri: ayrinti::baslik_satiri,
        sutunlar: ayrinti::sutunlar,
        surum: ayrinti::surum,
        azami_cekim: ayrinti::azami_cekim,
        ondalik_celiski: ayrinti::ondalik_celiski,
        ondalik_belirsiz: ayrinti::ondalik_belirsiz,
        degisken_sayisi: ayrinti::degisken_sayisi,
        matris: ayrinti::matris,
        hucre: ayrinti::hucre,
        olusturma_zamani: "Creation time is outside the valid range (1900–9999)",
        kimlik_listede_yok: ayrinti::kimlik_listede_yok,
        kimlik_dengelenemez: ayrinti::kimlik_dengelenemez,
        kimlik_orantili_dagitilamaz: ayrinti::kimlik_orantili_dagitilamaz,
        orantili_secenekli_olmali: ayrinti::orantili_secenekli_olmali,
        orantili_dengelenmeli: ayrinti::orantili_dengelenmeli,
        kullanilamaz_dengelenemez: ayrinti::kullanilamaz_dengelenemez,
        turu_bilinmeyen_dengelenemez: ayrinti::turu_bilinmeyen_dengelenemez,
        etiket_bos: "Group label cannot be empty",
        etiketler_ayni: "Group labels cannot be the same",
        etiket_cok_uzun: ayrinti::etiket_cok_uzun,
        etiket_ayrilmis: ayrinti::etiket_ayrilmis,
        duzey_cok_birlestirmede: ayrinti::duzey_cok_birlestirmede,
        zincirleme_birlestirme: ayrinti::zincirleme_birlestirme,
        duzey_veride_yok: ayrinti::duzey_veride_yok,
        tohum_gecersiz: ayrinti::tohum_gecersiz,
        baslik_yinelenmis: ayrinti::baslik_yinelenmis,
        birden_fazla_kimlik: ayrinti::birden_fazla_kimlik,
        sablonda_birden_fazla_kimlik: ayrinti::sablonda_birden_fazla_kimlik,
        config_yok: "config is missing",
        sablon_surumu_yok: "sablon_surumu is missing or not a number",
        gecersiz_sablon_surumu: ayrinti::gecersiz_sablon_surumu,
        gecersiz_bicim_surumu: ayrinti::gecersiz_bicim_surumu,
        gecersiz_durum: "assignment finished; create a new Atayici for a new assignment",
        esik_ulasilamaz: ayrinti::esik_ulasilamaz,
    },
    // Değerler taslaktır (spec §4.3 "EN taslak" sütunu; kesin metinleri proje sahibi verir,
    // plan Görev 12).
    deger: DegerMetinleri {
        atanmadi: "Not assigned",
        eksik_veri: "Missing data",
        secilmedi: "Not randomly selected",
        tum_katilimcilar: "All participants",
        az_kisili: "Small categories",
        az_kisili_arti: deger::az_kisili_arti,
        diger: "Other",
        eksik: "Missing",
        dogru: "TRUE",
        yanlis: "FALSE",
        gosterge: deger::gosterge,
    },
    // Taslak / draft (Görev 6; kesin metinleri proje sahibi verir, plan Görev 12).
    hata: HataMetinleri {
        esik_ulasilamaz: hata::esik_ulasilamaz,
    },
};

/// Hata ve yönlendirme iletisi kalıpları. Taslak.
mod hata {
    pub fn esik_ulasilamaz(sutun: &str) -> String {
        format!(
            "No assignment can reach the required balance because of “{sutun}”: a value that only a few people have (for example empty cells) cannot be split evenly between the two groups. Fill in the empty cells, choose «Do not assign» for «People with missing information», or turn this variable off."
        )
    }
}

/// Değer kalıpları.
mod deger {
    pub fn az_kisili_arti(etiket: &str) -> String {
        format!("Small categories + {etiket}")
    }

    pub fn gosterge(baslik: &str) -> String {
        format!("Missing: {baslik}")
    }
}

/// Ayrıntı kalıpları.
mod ayrinti {
    pub fn sayfa(s: &str) -> String {
        format!("sheet: {s}")
    }

    pub fn baslik_satiri(satir: u32, son_satir: u32) -> String {
        format!("row: {satir}, last row: {son_satir}")
    }

    pub fn sutunlar(adlar: &str) -> String {
        format!("columns: {adlar}")
    }

    pub fn surum(surum: u32, desteklenen: u32) -> String {
        format!("version: {surum}, supported: {desteklenen}")
    }

    pub fn azami_cekim(cekim: u64, r: u32, k: u32, n: u32) -> String {
        format!("draws: {cekim}, r: {r}, K: {k}, N: {n}")
    }

    pub fn ondalik_celiski(sutun: &str, nokta: &str, virgul: &str) -> String {
        format!("column: {sutun}; examples with a point: {nokta}; examples with a comma: {virgul}")
    }

    pub fn ondalik_belirsiz(sutun: &str, ornekler: &str) -> String {
        format!("column: {sutun}; examples: {ornekler}")
    }

    pub fn degisken_sayisi(k: u32, sinir: u32) -> String {
        format!(
            "encoded variables: {k}, limit: {sinir}; merge rare levels in categorical columns with many levels"
        )
    }

    pub fn matris(n: u32, k: u32) -> String {
        format!("participants: {n}, variables: {k}; the number of cells can be at most 10,000,000")
    }

    pub fn hucre(satir: u32, sutun: &str, uzunluk: u32) -> String {
        format!("row: {satir}, column: {sutun}, length: {uzunluk}")
    }

    pub fn kimlik_listede_yok(k: &str) -> String {
        format!("The column identifying participants ({k}) is not in the column list")
    }

    pub fn kimlik_dengelenemez(sutun: &str) -> String {
        format!("{sutun}: the column identifying participants cannot be balanced")
    }

    pub fn kimlik_orantili_dagitilamaz(sutun: &str) -> String {
        format!("{sutun}: the column identifying participants cannot be distributed proportionally")
    }

    pub fn orantili_secenekli_olmali(sutun: &str) -> String {
        format!("{sutun}: a proportionally distributed variable must be categorical")
    }

    pub fn orantili_dengelenmeli(sutun: &str) -> String {
        format!("{sutun}: a proportionally distributed variable must be balanced")
    }

    pub fn kullanilamaz_dengelenemez(sutun: &str) -> String {
        format!("{sutun}: an unusable variable cannot be balanced")
    }

    pub fn turu_bilinmeyen_dengelenemez(sutun: &str) -> String {
        format!("{sutun}: a variable of unknown type or an unusable variable cannot be balanced")
    }

    pub fn etiket_cok_uzun(deney: bool, birim: usize, sinir: usize) -> String {
        let ad = if deney { "Treatment" } else { "Control" };
        format!(
            "{ad} group label is too long ({birim} characters); it can be at most {sinir} characters"
        )
    }

    pub fn etiket_ayrilmis(deger: &str) -> String {
        format!("Group label cannot be \"{deger}\" (reserved for unassigned participants)")
    }

    pub fn duzey_cok_birlestirmede(sutun: &str, duzey: &str, onceki: &str, hedef: &str) -> String {
        format!("{sutun}: level \"{duzey}\" is in more than one merge ({onceki}, {hedef})")
    }

    pub fn zincirleme_birlestirme(sutun: &str, duzey: &str) -> String {
        format!("{sutun}: chained merge; \"{duzey}\" is both a target and a source")
    }

    pub fn duzey_veride_yok(duzey: &str) -> String {
        format!("Level to merge is not in the data: {duzey}")
    }

    pub fn tohum_gecersiz(s: &str) -> String {
        format!("invalid seed: {s}")
    }

    pub fn baslik_yinelenmis(baslik: &str) -> String {
        format!("duplicate header: {baslik}")
    }

    pub fn birden_fazla_kimlik(adlar: &str) -> String {
        format!("more than one ID column: {adlar}")
    }

    pub fn sablonda_birden_fazla_kimlik(adlar: &str) -> String {
        format!("The template has more than one ID column: {adlar}")
    }

    pub fn gecersiz_sablon_surumu(surum: u64) -> String {
        format!("invalid sablon_surumu: {surum}")
    }

    pub fn gecersiz_bicim_surumu(surum: i64) -> String {
        format!("invalid bicim_surumu: {surum}")
    }

    pub fn esik_ulasilamaz(sutun: &str, secenek: Option<&str>, sinir: f64, a: f64) -> String {
        match secenek {
            Some(s) => format!("column: {sutun}; option: {s}; bound: {sinir:.4}; a: {a:.4}"),
            None => format!("column: {sutun}; missing indicator; bound: {sinir:.4}; a: {a:.4}"),
        }
    }
}
