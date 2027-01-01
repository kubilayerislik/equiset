//! Tohum metin serileştirmesi testleri.

use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Cell, CoreError, MissingMethod, inspect, tohum_coz,
    tohum_metni,
};
use rust_xlsxwriter::Workbook;

fn yapilandirma(seed: u64) -> AllocationConfig {
    AllocationConfig {
        input_name: "a.xlsx".into(),
        sheet: "S".into(),
        header_row: 1,
        kimlik_sutunu: None,
        columns: vec![],
        n_t: 2,
        n_c: 2,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

#[test]
fn json_gidis_donus_metin() {
    for s in [u64::MAX, 0, 1, 9_007_199_254_740_993] {
        let c = yapilandirma(s);
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains(&format!("\"seed\":\"{s}\"")), "{j}");
        let d: AllocationConfig = serde_json::from_str(&j).unwrap();
        assert_eq!(d.seed, s);
        assert_eq!(d, c);
        assert_eq!(serde_json::to_string(&d).unwrap(), j);
    }
}

#[test]
fn gecersiz_tohum_reddedilir() {
    let taban = serde_json::to_string(&yapilandirma(1)).unwrap();
    assert!(taban.contains("\"seed\":\"1\""));
    let sayi = taban.replace("\"seed\":\"1\"", "\"seed\":42");
    assert!(serde_json::from_str::<AllocationConfig>(&sayi).is_err());
    for kotu in [
        "",
        " 42",
        "42 ",
        "042",
        "-1",
        "+1",
        "18446744073709551616",
        "1e3",
        "4.2",
        "٤٢",
    ] {
        let j = taban.replace("\"seed\":\"1\"", &format!("\"seed\":\"{kotu}\""));
        assert!(
            serde_json::from_str::<AllocationConfig>(&j).is_err(),
            "{kotu:?}"
        );
        assert!(tohum_coz(kotu).is_err(), "{kotu:?}");
    }
}

/// JSON'daki geçersiz tohumun serde iletisi iki dilde ayrıntı olur (Görev 7b): Türkçesi
/// v0.3.1'deki metin, İngilizcesinde Türkçe harf yok.
#[test]
fn gecersiz_tohum_iletisi_iki_dilde() {
    let taban = serde_json::to_string(&yapilandirma(1)).unwrap();
    let j = taban.replace("\"seed\":\"1\"", "\"seed\":\"12a\"");
    let e = serde_json::from_str::<AllocationConfig>(&j).unwrap_err();
    let a = equiset_core::Ayrinti::ham(&e);
    assert!(
        a.tr.starts_with("geçersiz yapılandırma: tohum geçersiz: 12a"),
        "{}",
        a.tr
    );
    assert!(
        a.en.starts_with("invalid configuration: invalid seed: 12a"),
        "{}",
        a.en
    );
    assert_eq!(
        a.tr.replace("geçersiz yapılandırma: tohum geçersiz", ""),
        a.en.replace("invalid configuration: invalid seed", "")
    );
}

#[test]
fn tohum_coz_ve_metni() {
    assert_eq!(tohum_metni(0), "0");
    assert_eq!(tohum_metni(u64::MAX), "18446744073709551615");
    assert_eq!(tohum_coz("0").unwrap(), 0);
    assert_eq!(tohum_coz("18446744073709551615").unwrap(), u64::MAX);
    let e = tohum_coz("12a").unwrap_err();
    assert_eq!(e.kod(), "GECERSIZ_YAPILANDIRMA");
    assert!(matches!(&e, CoreError::GecersizYapilandirma(m) if m.tr == "tohum geçersiz: 12a"));
}

#[test]
fn xlsx_gidis_donus() {
    let mut kitap = Workbook::new();
    let sayfa = kitap.add_worksheet();
    sayfa.write_string(0, 0, tohum_metni(u64::MAX)).unwrap();
    let bayt = kitap.save_to_buffer().unwrap();
    let bilgi = inspect(&bayt).unwrap();
    let hucre = &bilgi.sheets[0].preview[0][0];
    let Cell::String(s) = hucre else {
        panic!("metin hücresi bekleniyordu: {hucre:?}");
    };
    assert_eq!(tohum_coz(s).unwrap(), u64::MAX);
}
