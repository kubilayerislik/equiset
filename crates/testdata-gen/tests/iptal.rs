//! Uçtan uca iptal testinin girdisi ve tohumu (`T_IPTAL`) yerel çekirdekte sabitlenir.

use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, ColumnSpec, MissingMethod, OndalikAyirici,
    Tur, analyze_sheet,
};
use equiset_testdata_gen::{
    IPTAL_CEKIM, IPTAL_EN_AZ_CEKIM, IPTAL_KISI, IPTAL_SUTUN, T_IPTAL, uret_iptal_girdisi,
};

#[test]
#[ignore = "yavaş: debug'da ~30 sn; --release ile `istatistik` CI işinde ve `pnpm ci:yerel`de çalışır"]
fn iptal_girdisi_belirlenimci() {
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (d.path().join("a.xlsx"), d.path().join("b.xlsx"));
    uret_iptal_girdisi(&a).unwrap();
    uret_iptal_girdisi(&b).unwrap();
    assert_eq!(std::fs::read(a).unwrap(), std::fs::read(b).unwrap());
}

/// `T_IPTAL`, girdiyle p_a 0,001'de en az `IPTAL_EN_AZ_CEKIM` çekim gerektirir ve tam
/// `IPTAL_CEKIM` çekimde kabul edilir (e2e "iptalden sonra aynı sonuç" testi tarayıcıda
/// aynı sayıyı bekler). Yapılandırma, arayüzün `ornekYapilandirma`sının bu dosya için
/// kuracağıyla aynıdır (önerilen roller, n_t = n_c = ⌊N/2⌋, varsayılan eksik veri yöntemi);
/// çekim sayısı yalnızca veriye, role ve tohuma bağlıdır.
#[test]
#[ignore = "yavaş: debug'da ~2,5 dk; --release ile `istatistik` CI işinde ve `pnpm ci:yerel`de çalışır"]
fn t_iptal_en_az_3000_cekim_gerektirir() {
    let d = tempfile::tempdir().unwrap();
    let yol = d.path().join("iptal-uzun.xlsx");
    uret_iptal_girdisi(&yol).unwrap();
    let bayt = std::fs::read(&yol).unwrap();

    let sema = analyze_sheet(&bayt, "Veri", 1).unwrap();
    assert_eq!(sema.n_rows, IPTAL_KISI);
    assert_eq!(sema.columns.len(), usize::from(IPTAL_SUTUN) + 1);
    assert_eq!(sema.kimlik_onerisi, Some(0));
    assert!(sema.columns[1..].iter().all(|c| c.tur == Tur::Sayi));

    let yarim = sema.n_rows / 2;
    let cfg = AllocationConfig {
        input_name: "iptal-uzun.xlsx".into(),
        sheet: "Veri".into(),
        header_row: 1,
        kimlik_sutunu: Some(sema.columns[0].index),
        // Kimlik dışındaki sütunlar sayı ve dengelenir (önerilen roller yukarıda denetlendi).
        columns: sema
            .columns
            .iter()
            .map(|c| {
                let sayi = c.tur == Tur::Sayi && !c.kimlik_adayi;
                ColumnSpec {
                    index: c.index,
                    header: c.header.clone(),
                    tur: if sayi { Tur::Sayi } else { Tur::Kullanilamaz },
                    dengelensin: sayi,
                    esit_dagit: false,
                    merges: vec![],
                    ondalik_ayirici: OndalikAyirici::Otomatik,
                    apa_goster: true,
                }
            })
            .collect(),
        n_t: yarim,
        n_c: yarim,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P001,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: T_IPTAL,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    };
    let mut a = Allocator::new(&bayt, cfg).unwrap();
    let ilk = a.step((IPTAL_EN_AZ_CEKIM - 1) as u32).unwrap();
    assert_eq!(ilk.draws, IPTAL_EN_AZ_CEKIM - 1);
    assert!(
        !ilk.accepted,
        "T_IPTAL={T_IPTAL} {} çekimden önce kabul edildi",
        IPTAL_EN_AZ_CEKIM
    );
    let son = a.step(u32::MAX).unwrap();
    assert!(son.accepted);
    assert_eq!(son.draws, IPTAL_CEKIM, "T_IPTAL={T_IPTAL} kabul çekimi");
    assert_eq!(a.finish().unwrap().atama.cekim, IPTAL_CEKIM);
}
