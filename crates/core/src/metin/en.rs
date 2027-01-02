//! İngilizce metinler.

use super::{
    ApaMetinleri, AyrintiMetinleri, DegerMetinleri, ExcelMetinleri, GrupMetinleri, HataMetinleri,
    Metinler, SayfaAdlari,
};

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
        // v0.3.1'deki İngilizce APA metinleri (apa/tablo.rs'ten taşındı; taslak değil).
        numara: "Table 1",
        baslik: apa::baslik,
        degisken: "Variable",
        eksik: "Missing",
        fisher: "Fisher's exact test",
        permutasyon: "permutation",
        not_etiketi: "Note.",
        not_smd: "SMD = standardized mean difference (",
        not_smd_yonu: apa::not_smd_yonu,
        not_testler: " Continuous variables were compared with Welch's *t* test and categorical variables with the chi-square test.",
        not_fisher: " Fisher's exact test was used for 2 × 2 tables with expected cell frequencies below 5.",
        not_permutasyon: apa::not_permutasyon,
        not_orantili_yapilamadi: " Stratified allocation was not possible.",
        not_atanmayan: apa::not_atanmayan,
        dipnot_tabaka: "These variables were used for stratification; within each stratum, participants were allocated in proportion to group sizes (allowing a difference of at most one participant due to rounding).",
    },
    // Sayfa adları kesin (proje sahibi, 27 Aralık 2026). APA
    // sayfalarının adları her dilde aynıdır.
    sayfa: SayfaAdlari {
        atama: "Assignment",
        denge: "Balance report",
        parametreler: "Parameters",
        apa_tr: "APA Tablo",
        apa_en: "APA Table",
        ozet: "Summary",
        ayrilma: "Attrition",
        analiz_denge: "Balance (analysis sample)",
        tabakalar: "Strata",
        dagilim: "Randomization distribution",
    },
    // Ayrıntılar kesin (proje sahibi, 27 Aralık 2026; K10: "category").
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
        gecersiz_durum: "assignment finished; create a new allocator for a new assignment",
        esik_ulasilamaz: ayrinti::esik_ulasilamaz,
        parametreler_sayfasi_yok: ayrinti::parametreler_sayfasi_yok,
        parametreler_birden_cok: ayrinti::parametreler_birden_cok,
        dosya_acilamadi: ayrinti::dosya_acilamadi,
        sayfa_okunamadi: ayrinti::sayfa_okunamadi,
        gecersiz_parca_adi: ayrinti::gecersiz_parca_adi,
        parca_metin_degil: ayrinti::parca_metin_degil,
        parca_yinelenmis: ayrinti::parca_yinelenmis,
        parca_yok: "no configuration JSON part",
        parca_eksik: ayrinti::parca_eksik,
        bicim_surumu_yok: "bicim_surumu is missing or not a number",
        tohum_serde: ayrinti::tohum_serde,
        duzey_bekleniyor: "a string or {\"ozel\": \"diger\" | \"eksik\" | \"dogru\" | \"yanlis\"}",
        birlestirme: "merge",
        sutun_sayisi_uyusmuyor: ayrinti::sutun_sayisi_uyusmuyor,
        sutun_uyusmuyor: ayrinti::sutun_uyusmuyor,
        sonlu_degil: ayrinti::sonlu_degil,
        sonlu_degil_adli: ayrinti::sonlu_degil_adli,
        sonuc_sonlu_degil: ayrinti::sonuc_sonlu_degil,
        denge_sonlu_degil: ayrinti::denge_sonlu_degil,
        ic_tabaka_kisi_tasti: "stratification: person count overflow",
        ic_tabaka_grup_buyuklugu: "stratification: invalid group sizes",
        ic_tabaka_anahtar_sayisi: "stratification: number of stratum keys does not match number of persons",
        ic_tabaka_sutunu_eksik: "stratification: stratum column missing",
        ic_tabaka_degiskeni_yok: "stratification: stratum variable missing",
        ic_tabaka_duzey_dizini: "stratification: category index out of range",
        ic_tabaka_ozgun_degil: "stratification: joined stratum is not an original stratum",
        ic_tabaka_sayisi_tasti: "stratification: stratum count overflow",
        ic_tabaka_dongu: "stratification: loop makes no progress",
        ic_olcut_veri_boyutu: "criterion: data size does not match the plan",
        ic_olcut_tabaka_maskesi: "criterion: stratum column mask does not match K",
        ic_olcut_yetersiz: "criterion: too few participants",
        ic_olcut_plan: "criterion: invalid stratum plan",
        ic_denge_grup_sayisi: "balance: number of groups is not the number of persons",
        ic_denge_sutun_yok: "balance: variable column not in the configuration",
        ic_kapali_atanmamis: "not balanced: person without a category",
        ic_ozdeger_boyut: "eigendecomposition: size mismatch",
        ic_ozdeger_sonlu: "eigendecomposition: non-finite value",
        ic_ozdeger_yakinsamadi: "eigendecomposition did not converge",
        ic_tabaka_degeri_atanmamis: "Person without a stratum value",
        ic_kodlama_sutun_tasti: "encoding: column count overflow",
        ic_kodlama_satir_tasti: "encoding: row count overflow",
    },
    // Değerler kesin (proje sahibi, 27 Aralık 2026). K7: yayımla donar (`tests/metin.rs`,
    // `donmus_adlar_degismedi`).
    deger: DegerMetinleri {
        atanmadi: "Not assigned",
        eksik_veri: "Missing data",
        secilmedi: "Left out at random",
        tum_katilimcilar: "All participants",
        az_kisili: "Small categories",
        az_kisili_arti: deger::az_kisili_arti,
        diger: "Other",
        eksik: "Missing",
        dogru: "TRUE",
        yanlis: "FALSE",
        gosterge: deger::gosterge,
    },
    // Kesin (proje sahibi, 27 Aralık 2026; K1).
    hata: HataMetinleri {
        esik_genel: "No assignment can reach the required balance because of one variable: some people in it cannot be split evenly enough between the two groups. Try turning off variables that have small categories or empty cells.",
        esik_eksik: hata::esik_eksik,
        esik_eksik_secenek: hata::esik_eksik_secenek,
        esik_secenek_hassasiyet: hata::esik_secenek_hassasiyet,
        esik_secenek: hata::esik_secenek,
        // Görev 12b (proje sahibi, 27 Aralık 2026).
        esik_diger: hata::esik_diger,
        azami_cekim_05: "No sufficiently balanced groups were found. Try turning off variables that have small categories or empty cells.",
    },
    // Kesin (proje sahibi, 27 Aralık 2026). İngilizce sonuç dosyasına yazılır (`io::sonuc`).
    excel: ExcelMetinleri {
        satir_no: "Row number",
        grup: "Group",
        tabaka: "Stratum",
        neden: "Reason not assigned",
        atama_eki: excel::atama_eki,
        anahtar: "Key",
        ayar: "Setting",
        deger: "Value",
        degisken: "Variable",
        duzey: "Category",
        deney: "Treatment",
        kontrol: "Control",
        smd_isareti: "|SMD| ≥ 0.1",
        p_degeri: "p-value",
        eksik_dk: "Missing (T/C)",
        welch_t: "Welch t",
        ki_kare: "Chi-square",
        fisher_kesin: "Fisher exact",
        permutasyon: "Permutation (10,000)",
        kisaltma_soneki: " … (shortened; full value in the configuration JSON)",
        eksik_gostergesi: excel::eksik_gostergesi,
        m: "Imbalance criterion (M)",
        a: "Threshold (a)",
        r: "Criterion rank (r)",
        k: "Number of variable columns (k)",
        p_a: "Acceptance probability (nominal, χ² approximation)",
        cekim: "Number of draws",
        n_t: "Treatment group size",
        n_c: "Control group size",
        bicim_surumu: "Format version",
        arac_surumu: "Tool version",
        dil: "File language",
        sayfalar: "Sheet names (role → name)",
        olusturma_zamani: "Creation time (UTC)",
        girdi_dosyasi: "Input file",
        girdi_sayfasi: "Input sheet",
        baslik_satiri: "Header row",
        girdi_sha256: "Input file SHA-256",
        veri_ozeti_toplam: "Data digest (total) SHA-256",
        tohum: "Seed",
        k_etkin_denge: "Effective number of variable columns (balance)",
        r_denge: "Criterion rank (balance)",
        sabit_sutunlar: "Constant columns",
        eksik_ortalama: "Missing data: mean and missing indicator",
        eksik_disarida: "Missing data: rows with missing values excluded",
        n_toplam: "Total number of rows",
        n_uygun: "Number of eligible participants",
        etiket_deney: "Treatment group label",
        etiket_kontrol: "Control group label",
        tabakalama_istenmedi: "Stratification: not requested",
        tabakalama_devre_disi: "Stratification: requested but could not be applied",
        tabakalama_etkin: "Stratification: active",
        atama_basliklari: "Assignment sheet headers",
        yapilandirma_parcasi: excel::yapilandirma_parcasi,
    },
    // Kesin (proje sahibi, 27 Aralık 2026; K6).
    grup: GrupMetinleri {
        varsayilan_deney: "Treatment",
        varsayilan_kontrol: "Control",
    },
    analiz: super::en_analiz::ANALIZ,
};

/// APA kalıpları (v0.3.1'deki İngilizce APA metinleri; apa/tablo.rs'ten taşındı).
mod apa {
    pub fn baslik(deney: &str, kontrol: &str) -> String {
        format!("Baseline Characteristics of the {deney} and {kontrol} Groups")
    }

    pub fn not_smd_yonu(deney: &str) -> String {
        format!(" SMD > 0 indicates higher values in the {deney} group.")
    }

    pub fn not_permutasyon(sayi: &str) -> String {
        format!(" For larger tables, *p* values were computed with {sayi} permutations.")
    }

    pub fn not_atanmayan(sayi: &str) -> String {
        format!(
            " Participants not assigned to a group (*n* = {sayi}) are not included in the table."
        )
    }
}

/// Sonuç dosyası kalıpları.
mod excel {
    pub fn atama_eki(ad: &str, n: u32) -> String {
        if n == 1 {
            format!("{ad} (assignment)")
        } else {
            format!("{ad} (assignment {n})")
        }
    }

    pub fn eksik_gostergesi(baslik: &str) -> String {
        format!("{baslik} (missing indicator)")
    }

    pub fn yapilandirma_parcasi(sira: usize, sayi: usize) -> String {
        format!("Configuration JSON, part {sira}/{sayi} — concatenate the parts in order")
    }
}

/// Hata ve yönlendirme iletisi kalıpları (K1).
mod hata {
    pub fn esik_eksik(sutun: &str) -> String {
        format!(
            "No assignment can reach the required balance: the people with an empty “{sutun}” value cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off."
        )
    }

    pub fn esik_eksik_secenek(sutun: &str) -> String {
        format!(
            "No assignment can reach the required balance: the people with an empty “{sutun}” value (the “Missing” category) cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off."
        )
    }

    pub fn esik_secenek_hassasiyet(sutun: &str, secenek: &str) -> String {
        format!(
            "No assignment can reach the required balance: the people in the “{secenek}” category of “{sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, set the balance strictness to “0.05”, or turn this variable off."
        )
    }

    pub fn esik_secenek(sutun: &str, secenek: &str) -> String {
        format!(
            "No assignment can reach the required balance: the people in the “{secenek}” category of “{sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, or turn this variable off."
        )
    }

    pub fn esik_diger(liste: &str) -> String {
        format!("The same problem also affects: {liste}.")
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
            "encoded variables: {k}, limit: {sinir}; merge small categories in columns with many categories"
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
        format!("{sutun}: category \"{duzey}\" is in more than one merge ({onceki}, {hedef})")
    }

    pub fn zincirleme_birlestirme(sutun: &str, duzey: &str) -> String {
        format!("{sutun}: chained merge; \"{duzey}\" is both a target and a source")
    }

    pub fn duzey_veride_yok(duzey: &str) -> String {
        format!("Category to merge is not in the data: {duzey}")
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

    pub fn parametreler_sayfasi_yok(adlar: &str, anahtar: &str, onek: &str) -> String {
        format!(
            "No Equiset settings sheet was found: no sheet has both a {anahtar} row and a {onek}… row in column A (default names: {adlar})"
        )
    }

    pub fn parametreler_birden_cok(adlar: &str) -> String {
        format!("more than one Equiset settings sheet: {adlar}")
    }

    pub fn dosya_acilamadi(e: &str) -> String {
        format!("file could not be opened: {e}")
    }

    pub fn sayfa_okunamadi(ad: &str, e: &str) -> String {
        format!("sheet \"{ad}\" could not be read: {e}")
    }

    pub fn gecersiz_parca_adi(a: &str) -> String {
        format!("invalid part name: {a}")
    }

    pub fn parca_metin_degil(a: &str) -> String {
        format!("part {a} is not text")
    }

    pub fn parca_yinelenmis(a: &str) -> String {
        format!("part {a} is duplicated")
    }

    pub fn parca_eksik(ad: &str) -> String {
        format!("part {ad} is missing (numbering has a gap)")
    }

    pub fn tohum_serde(s: &str) -> String {
        format!("invalid configuration: invalid seed: {s}")
    }

    pub fn sutun_sayisi_uyusmuyor(yapilandirma: usize, sayfa: usize) -> String {
        format!(
            "number of columns does not match: {yapilandirma} in the configuration, {sayfa} in the sheet"
        )
    }

    pub fn sutun_uyusmuyor(sira: usize, yapilandirma: &str, dosya: &str) -> String {
        format!("column {sira}: \"{yapilandirma}\" in the configuration, \"{dosya}\" in the file")
    }

    pub fn sonlu_degil(x: f64, yol: &str) -> String {
        let yer = if yol.is_empty() { "(root)" } else { yol };
        format!("non-finite number ({x}) at path: {yer}")
    }

    pub fn sonlu_degil_adli(ad: &str, ileti: &str) -> String {
        format!("{ad}: {ileti}")
    }

    pub fn sonuc_sonlu_degil(ileti: &str) -> String {
        format!("result: {ileti}")
    }

    pub fn denge_sonlu_degil(satir: usize, yol: &str) -> String {
        format!("balance: non-finite value: satirlar[{satir}].{yol}")
    }

    pub fn esik_ulasilamaz(sutun: &str, secenek: Option<&str>, sinir: f64, a: f64) -> String {
        match secenek {
            Some(s) => format!("column: {sutun}; category: {s}; bound: {sinir:.4}; a: {a:.4}"),
            None => format!("column: {sutun}; missing indicator; bound: {sinir:.4}; a: {a:.4}"),
        }
    }
}
