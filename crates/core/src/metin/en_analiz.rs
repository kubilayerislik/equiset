//! Analiz modunun İngilizce metinleri (Görev 20d). Kesin metinler: v050 metin tablosunun
//! "İngilizce" sütunu (`docs/superpowers/specs/2026-12-21-v050-analiz-metinleri.md`).

use super::{
    AnalizExcelMetinleri, AnalizHataMetinleri, AnalizIcMetinleri, AnalizMetinleri,
    AnalizOkunamadiMetinleri,
};

/// İngilizce analiz metinleri.
pub(super) const ANALIZ: AnalizMetinleri = AnalizMetinleri {
    excel: AnalizExcelMetinleri {
        kucuk_ornek_uyarisi: "Because the groups are small, even the summary values in this file may reveal individual people's results or who is missing an outcome. Store and share this file as you would a file containing personal data.",
        kucuk_tabaka_uyarisi: "Because some strata are small, this file may reveal which individuals are missing an outcome. Store and share this file as you would a file containing personal data.",
        histogram_yok: "The histogram of the randomization distribution is not shown because the groups are small; it could reveal individual results.",
        analiz_ornegi_dengesi_yok: "This sheet is not shown: because the groups are small or very few people are missing an outcome, the table could reveal information about individuals.",
        az_kisili_secenek: excel::az_kisili_secenek,
        k3d_tabaka: excel::k3d_tabaka,
        k3d_gizli: "hidden",
        k3e: excel::k3e,
        etiket_listede: "People in list",
        etiket_atanan: "Assigned",
        etiket_sonuclu: "With outcome",
        etiket_analize_giren: "Analyzed",
        etiket_sonuc_sutunu: "Outcome column",
        etiket_sonuc_turu: "Outcome type",
        tur_sayi: "Number",
        tur_evet_hayir: "Yes/no (0/1)",
        etiket_analiz_alfa: "Analysis α",
        etiket_ortalama: "Stratum-weighted mean",
        etiket_oran: "Stratum-weighted proportion",
        etiket_ss: "Standard deviation (unweighted)",
        etiket_g: "Hedges' g",
        neden_kucuk_grup: "Group summaries are not shown because one group has fewer than 3 people in the analysis; they could reveal individual results.",
        neden_sdp_sifir: "Hedges' g cannot be computed because all outcomes are equal within each group (pooled standard deviation is 0).",
        etki: excel::etki,
        oran_farki: excel::oran_farki,
        etiket_p: "p (two-sided)",
        etiket_karar: "Decision",
        karar_anlamli: "Significant (p ≤ α)",
        karar_anlamsiz: "Not significant (p > α)",
        etiket_mc_se: "Monte Carlo standard error of p",
        mc_duyarli: "p is within two Monte Carlo standard errors of α, so the decision may depend on which reference assignments were drawn. Report p together with its standard error.",
        aralik: excel::aralik,
        aralik_sinirsiz: "The confidence interval is unbounded: more than α/2 of the reference assignments give a result at least as extreme as the observed one whatever the effect, so no effect value can be rejected.",
        aralik_ikili_yok: "No confidence interval is given for a yes/no outcome: the interval assumes the same effect for everyone, which cannot hold for a 0/1 outcome.",
        tau_tanimsiz: "All strata dropped out: in every stratum, one of the groups has no one with an outcome. The effect and p cannot be computed; only the attrition report is given.",
        tasarim: excel::tasarim,
        iki_katman_a: "This estimate compares the people with an outcome; strata are weighted by their shares at assignment.",
        iki_katman_b: "If the people with a missing outcome resemble those with an outcome in the same stratum and group, the estimate also applies to everyone assigned.",
        iki_katman_b_dusen: "If the people with a missing outcome resemble those with an outcome in the same stratum and group, the estimate also applies to everyone assigned in the strata that did not drop out.",
        sifir_hipotezi: "The p-value tests the joint null hypothesis that the intervention affected neither the outcome nor attrition.",
        aralik_varsayimi: "The confidence interval rests on two assumptions: the effect is the same for everyone, and the intervention does not affect who drops out.",
        coklu_karsilastirma: "If several outcome columns from the same file are analyzed, each is a separate test, and some may be significant by chance alone. Decide in advance which outcomes you will analyze.",
        atanmayan: excel::atanmayan,
        etiket_genel_ayrilma: "Overall attrition",
        ayrilma_farki: excel::ayrilma_farki,
        etiket_ayrilma_p: "p for differential attrition (two-sided)",
        etiket_wwc_temkinli: "WWC rating, cautious boundary",
        etiket_wwc_iyimser: "WWC rating, optimistic boundary",
        wwc_dusuk: "Low attrition",
        wwc_yuksek: "High attrition",
        etiket_kaynak: "Source",
        wwc_kaynak: "What Works Clearinghouse, Procedures and Standards Handbook, Version 5.0 (December 2022 revision), Table C.1, pp. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea",
        etiket_bilgi: "Variable",
        etiket_secenek: "Category",
        etiket_smd_atama: "SMD (at assignment)",
        etiket_smd_analiz: "SMD (analysis sample)",
        etiket_n_analiz: "Analyzed",
        etiket_tabaka: "Stratum",
        etiket_m_s: "Assigned, total (m_s)",
        etiket_tasarim_agirligi: "Design weight",
        etiket_analiz_agirligi: "Weight used in analysis",
        atanan_grup: excel::atanan_grup,
        sonuclu_grup: excel::sonuclu_grup,
        etiket_durum: "Status",
        dustu: "dropped",
        tire: "—",
        dusen_tabaka: "Strata marked “dropped” have no one with an outcome in one of the groups, so they were left out of the analysis. The weights of the remaining strata were rescaled to sum to 1; the estimate therefore does not represent the dropped strata.",
        etiket_hesap_disi: "Share of assigned people in dropped strata",
        dagilim_aciklama: "Distribution of the statistic over the reference assignments under no effect (τ₀ = 0), in 40 equal-width bins. The p-value reflects where the observed τ̂ falls in this distribution.",
        etiket_sinif_alt: "Bin lower bound",
        etiket_sinif_ust: "Bin upper bound",
        etiket_siklik: "Frequency",
        gozlenen_isareti: "◀ observed τ̂",
        etiket_gozlenen: "Observed τ̂",
        etiket_tanimsiz: "Reference assignments with undefined statistic (not in histogram)",
        dagilim_tau_yok: "The randomization distribution is not shown because all strata dropped out.",
        etiket_anahtar: "Key",
        etiket_aciklama: "Description",
        etiket_deger: "Value",
        p_arac_surumu: "Tool version",
        p_atama_zamani: "Assignment time (from the assignment file)",
        p_analiz_zamani: "Analysis time (UTC; differs between runs)",
        p_dosya_sha256: "SHA-256 of the analyzed file",
        p_parmak_izi: "Assignment fingerprint (computed from the file contents)",
        p_analiz_tohumu: "Analysis seed (derived from the assignment seed)",
        p_b: "Number of reference assignments (B)",
        p_alfa: "Analysis α",
        p_sonuc_sutunu: "Outcome column",
        p_sonuc_turu: "Outcome type",
        p_on_cekim_deneme: "Pre-draw (for the time estimate): number of tries (may differ between runs)",
        p_on_cekim_kabul: "Pre-draw: accepted assignments (may differ between runs)",
        p_on_cekim_kabul_orani: "Pre-draw: acceptance rate (may differ between runs)",
        p_on_cekim_farkli: "Pre-draw: distinct assignments (may differ between runs)",
        p_farkli_atama: "Distinct assignments among the B reference assignments",
        p_en_kucuk_p: "Smallest attainable p",
        p_tanimsiz: "Reference assignments with undefined statistic",
        p_ayni_bolunme: "Reference assignments giving the same split as the observed one",
        p_dusen_cekilis: "Reference assignments with at least one dropped stratum",
        p_sure: "Analysis duration (seconds; differs between runs)",
        p_denetim_kapsami: "Scope of checks",
        denetim_kapsami: "Checked: column order and headers, the group column (row by row, by reproducing the assignment), M (bit for bit), and data summaries of the identifier column, the balanced variables and the variables shown in the APA table (against the record in Parameters). Values in other columns are not checked; they do not affect the analysis.",
        json_parcasi: excel::json_parcasi,
    },
    hata: AnalizHataMetinleri {
        surum_desteklenmiyor: "This file was created with a version of Equiset that the analysis does not support",
        surum_desteklenen: "The analysis works with result files from Equiset v0.2.0 and later.",
        sayfa_yok: hata::sayfa_yok,
        parametreler_yok: hata::parametreler_yok,
        satir_no_gecersiz: hata::satir_no_gecersiz,
        satir_no_yinelenen: "this value also appears in another row",
        satir_no_tam_sayi_degil: "not a positive whole number",
        yeniden_uretilemedi: "The file does not match the recorded design; the assignment cannot be reproduced",
        grup_taninmiyor: hata::grup_taninmiyor,
        sutunlar_uyusmuyor: hata::sutunlar_uyusmuyor,
        sutun_beklenen: "expected",
        sutun_bulunan: "found",
        sutun_yok: "(no column)",
        sonuc_sutunu_en_saga: hata::sonuc_sutunu_en_saga,
        birlesik_hucre: hata::birlesik_hucre,
        birlesik_hucre_kaldir: "Unmerge them so that each person's value is in their own row.",
        grup_farkli: hata::grup_farkli,
        grup_dosyada: "in the file",
        grup_uretilen: "reproduced",
        dosya_degismis: "the file appears to have been changed after Equiset created it. For the analysis, use an unchanged copy of the result file that Equiset produced.",
        satir_silmeyin: "Do not delete the row of a person without an outcome; leave the outcome cell empty.",
        m_tutmadi: "The assignment's M value could not be reproduced; the file does not match the recorded design",
        veri_ozeti_farkli: "The values of a column in the assignment file have changed since the assignment",
        satir: "Row",
        satir_kucuk: "row",
        deger_bosluk: "(spaces only)",
        deger_bos_metin: "(empty text from a formula)",
        deger_tarih: "(date)",
        sayi_degil: "The outcome column contains values that are not numbers. Leave the cell empty for a missing outcome; NA, - or numbers stored as text are not accepted.",
        iki_degerli_kod: "A yes/no outcome may only contain 0 and 1, where 1 means the event occurred. Recode the column as 0/1.",
        ikiden_fazla_secenek: "Outcomes with more than two categories are not supported.",
        ve_kalan: "Cells not listed",
        on_cekim_kabul_yok: "The analysis cannot run: the pre-draw found no reference assignment that meets the balance threshold used at assignment",
        deneme: "tries",
        ic_hata: "Internal error",
    },
    okunamadi: AnalizOkunamadiMetinleri {
        deger_metin_degil: okunamadi::deger_metin_degil,
        satir_yok: okunamadi::satir_yok,
        surum: okunamadi::surum,
        ek_sutunlar: "atama_basliklari does not end with the columns Equiset added",
        kimlik: okunamadi::kimlik,
        kimlik_sira: okunamadi::kimlik_sira,
    },
    ic: AnalizIcMetinleri {
        daralt_satir_sayisi: "daralt: the analysis-sample and assignment reports have different row counts",
        daralt_eslesmiyor: ic::daralt_eslesmiyor,
        daralt_sayisal_ozet: "daralt: numeric summary in a category or indicator row",
        bitir_blok_sayisi: ic::bitir_blok_sayisi,
        bitir_blok_sirasi: ic::bitir_blok_sirasi,
        bitir_kayit_sayisi: ic::bitir_kayit_sayisi,
        bitir_on_cekim_yok: "bitir: no pre-draw was run",
        sure_isci_yok: "time estimate: worker count is 0",
        sure_gecersiz: ic::sure_gecersiz,
        ornek_maskesi: "the analysis-sample mask length is not the number of people",
        aday_degil: ic::aday_degil,
        aday_uzunlugu: "candidate column length",
        parmak_izi: ic::parmak_izi,
        persons_satiri: ic::persons_satiri,
        grup_sayisi: "group count differs from row count",
        wwc_aralik: ic::wwc_aralik,
        tabakalar_m_s: "strata: some strata did not drop out but the m_s total is 0",
        dagilim_tutarsiz: "distribution: bin bound and frequency counts are inconsistent",
        alfa_yazilamadi: "parameters: α could not be written",
        analiz_json: ic::analiz_json,
    },
};

/// Analiz Excel'i kalıpları.
mod excel {
    pub fn az_kisili_secenek(n: u32) -> String {
        format!("Rows hidden to protect categories with few people: {n}.")
    }

    pub fn k3d_tabaka(n: u32) -> String {
        format!("Strata whose outcome counts are hidden to protect small strata: {n}.")
    }

    pub fn k3e(adlar: &str) -> String {
        format!(
            "Variables used for stratification ({adlar}) are not shown on this sheet: because the analysis compares the groups within each stratum and weights strata by their shares at assignment, these variables are already balanced in the estimate."
        )
    }

    pub fn etki(grup1: &str, grup2: &str) -> String {
        format!("Estimated effect, τ̂ ({grup1} − {grup2})")
    }

    pub fn oran_farki(grup1: &str, grup2: &str) -> String {
        format!("Difference in proportions, τ̂ ({grup1} − {grup2})")
    }

    pub fn aralik(duzey: u32) -> String {
        format!("{duzey}% confidence interval (lower, upper)")
    }

    pub fn tasarim(n: u32, m: u32, e: u32, r: u32) -> String {
        let nedenler = match (e, r) {
            (e, 0) => format!("{e} left out because of missing information"),
            (0, r) => format!("{r} left out by random selection"),
            (e, r) => {
                format!("{e} left out because of missing information, {r} by random selection")
            }
        };
        format!(
            "{m} of the {n} people in the list were assigned ({nedenler}). The effect estimate refers to the assigned people, not the whole list."
        )
    }

    pub fn atanmayan(n: u32) -> String {
        format!(
            "Unassigned people with an outcome value: {n}. These values were not used in the analysis. If this is unexpected, check the data entry."
        )
    }

    pub fn ayrilma_farki(grup1: &str, grup2: &str) -> String {
        format!("Differential attrition ({grup1} − {grup2})")
    }

    pub fn atanan_grup(grup: &str) -> String {
        format!("Assigned ({grup})")
    }

    pub fn sonuclu_grup(grup: &str) -> String {
        format!("With outcome ({grup})")
    }

    pub fn json_parcasi(i: usize, n: usize) -> String {
        format!("Analysis JSON, part {i}/{n} — concatenate the parts in order")
    }
}

/// Analiz iletisi kalıpları.
mod hata {
    pub fn sayfa_yok(sayfa: &str) -> String {
        format!(
            "The sheet “{sayfa}” was not found in this file. For the analysis, use an unchanged copy of the result file that Equiset produced: add the outcome column to the “{sayfa}” sheet of that copy and choose the file again."
        )
    }

    pub fn parametreler_yok(adlar: &str) -> String {
        format!(
            "Equiset's Parameters sheet ({adlar}) was not found in this file. For the analysis, use an unchanged copy of the result file that Equiset produced: add the outcome column to that copy and choose the file again."
        )
    }

    pub fn satir_no_gecersiz(atama: &str, satir_no: &str) -> String {
        format!(
            "The “{satir_no}” column on the {atama} sheet has been changed. It holds each person's Excel row number in the original file; every value must be a distinct positive whole number."
        )
    }

    pub fn grup_taninmiyor(grup: &str) -> String {
        format!("The {grup} column contains an unrecognized group name")
    }

    pub fn sutunlar_uyusmuyor(atama: &str) -> String {
        format!("The columns of the {atama} sheet are not in the order Equiset wrote them")
    }

    pub fn sonuc_sutunu_en_saga(satir_no: &str, grup: &str, tabaka: &str, neden: &str) -> String {
        format!(
            "Add the outcome column at the far right, after the four columns Equiset added ({satir_no}, {grup}, {tabaka}, {neden}); do not move or rename the original columns."
        )
    }

    pub fn birlesik_hucre(atama: &str) -> String {
        format!("The {atama} sheet contains merged cells")
    }

    pub fn grup_farkli(grup: &str) -> String {
        format!("The {grup} column differs from the reproduced assignment")
    }
}

/// Parametreler okunamadı ayrıntısı kalıpları.
mod okunamadi {
    pub fn deger_metin_degil(anahtar: &str) -> String {
        format!("the {anahtar} value is not text")
    }

    pub fn satir_yok(anahtar: &str) -> String {
        format!("the {anahtar} row is missing")
    }

    pub fn surum(anahtar: &str, surum: &str) -> String {
        format!("{anahtar} could not be read: {surum}")
    }

    pub fn kimlik(sutun: &str) -> String {
        format!("identifier column “{sutun}” is missing")
    }

    pub fn kimlik_sira(n: u64) -> String {
        format!("identifier column (column {n}) is missing")
    }
}

/// İç hata kalıpları.
mod ic {
    pub fn daralt_eslesmiyor(a: &str, b: &str) -> String {
        format!("daralt: rows do not match ({a} / {b})")
    }

    pub fn bitir_blok_sayisi(n: usize, beklenen: u32) -> String {
        format!("bitir: {n} blocks received, {beklenen} expected")
    }

    pub fn bitir_blok_sirasi(i: usize, blok: u32) -> String {
        format!("bitir: block {blok} at position {i}")
    }

    pub fn bitir_kayit_sayisi(i: usize, n: usize, beklenen: u32) -> String {
        format!("bitir: block {i} has {n} records, {beklenen} expected")
    }

    pub fn sure_gecersiz(gecen_sn: f64) -> String {
        format!("time estimate: invalid elapsed time ({gecen_sn})")
    }

    pub fn aday_degil(sutun: &str) -> String {
        format!("not a candidate column: {sutun}")
    }

    pub fn parmak_izi(e: &str) -> String {
        format!("fingerprint: {e}")
    }

    pub fn persons_satiri(s: u32) -> String {
        format!("persons row {s} does not exist")
    }

    pub fn wwc_aralik(genel: bool, v: f64) -> String {
        let ad = if genel {
            "overall attrition"
        } else {
            "differential attrition"
        };
        format!("wwc: the {ad} value is not in the range 0–100: {v}")
    }

    pub fn analiz_json(e: &str) -> String {
        format!("analysis JSON: {e}")
    }
}
