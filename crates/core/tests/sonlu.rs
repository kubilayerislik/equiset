//! Sonlu değer kuralı: `sonlu_denetle` ve senaryolarda sonlu çıktı.

mod senaryolar;

use std::collections::BTreeMap;

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{Allocator, analyze_sheet, sonlu_denetle};
use serde::Serialize;

#[test]
fn nan_yakalanir() {
    #[derive(Serialize)]
    struct S {
        a: f64,
    }
    let e = sonlu_denetle(&S { a: f64::NAN }).unwrap_err();
    assert!(e.contains('a'), "{e}");
}

#[test]
fn sonsuz_yakalanir() {
    let v: Vec<Option<f64>> = vec![Some(1.0), Some(f64::INFINITY)];
    let e = sonlu_denetle(&v).unwrap_err();
    assert!(e.contains("[1]"), "{e}");
}

#[test]
fn none_gecer() {
    let v: Vec<Option<f64>> = vec![None, Some(1.5), Some(-0.0)];
    assert!(sonlu_denetle(&v).is_ok());
    assert!(sonlu_denetle(&(1.0f32, "x", 3u8)).is_ok());
}

#[test]
fn ic_ice_enum_ve_map() {
    #[derive(Serialize)]
    enum E {
        Yapi { degerler: Vec<f64> },
        Tek(f64),
    }
    let e = sonlu_denetle(&E::Yapi {
        degerler: vec![0.0, f64::NAN],
    })
    .unwrap_err();
    assert!(e.contains("degerler[1]"), "{e}");
    assert!(sonlu_denetle(&E::Tek(f64::NEG_INFINITY)).is_err());
    assert!(sonlu_denetle(&E::Tek(2.0)).is_ok());
    let mut m = BTreeMap::new();
    m.insert("a".to_string(), 1.0);
    assert!(sonlu_denetle(&m).is_ok());
    m.insert("b".to_string(), f64::NAN);
    assert!(sonlu_denetle(&m).is_err());
}

#[test]
fn senaryolar_sonlu() {
    use senaryolar::{TOHUM, testdata, yapilandirma};
    let kucuk = testdata("ornek-kucuk.xlsx");
    let eksik = testdata("eksik-veri.xlsx");
    let tabakali = testdata("tabakali-600.xlsx");
    let buyuk = testdata("buyuk-1000.xlsx");
    let mut isler = vec![
        (
            "ornek_kucuk",
            kucuk.clone(),
            yapilandirma(
                &kucuk,
                "Katılımcılar",
                &[Id, Numeric, Categorical, Unused, Unused, Unused],
                10,
                10,
                1,
            ),
        ),
        (
            "eksik_veri",
            eksik.clone(),
            yapilandirma(
                &eksik,
                "Sheet1",
                &[Id, Numeric, Numeric, Categorical, Unused, Unused, Unused],
                8,
                8,
                7,
            ),
        ),
        (
            "tabakali_600",
            tabakali.clone(),
            yapilandirma(
                &tabakali,
                "Sheet1",
                &[
                    Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
                ],
                50,
                50,
                20_261_211,
            ),
        ),
        (
            "tabakasiz_1000",
            buyuk.clone(),
            yapilandirma(
                &buyuk,
                "Sheet1",
                &[
                    Id,
                    Unused,
                    Numeric,
                    Numeric,
                    Numeric,
                    Numeric,
                    Numeric,
                    Numeric,
                    Unused,
                    Unused,
                    Unused,
                    Categorical,
                    Categorical,
                    Unused,
                    Unused,
                ],
                300,
                300,
                TOHUM,
            ),
        ),
    ];
    let mut c = isler[1].2.clone();
    c.missing = equiset_core::MissingMethod::ExcludeRows;
    isler.push(("eksik_veri_disarida", eksik.clone(), c));
    let kotu = senaryolar::kotu_kosullu_xlsx();
    isler.push((
        "kotu_kosullu",
        kotu.clone(),
        yapilandirma(
            &kotu,
            "Sheet1",
            &[Id, Numeric, Numeric, Numeric, Numeric, Numeric],
            50,
            50,
            TOHUM,
        ),
    ));
    for (ad, bayt, c) in isler {
        let sayfa = c.sheet.clone();
        let mut a = Allocator::new(&bayt, c).unwrap_or_else(|e| panic!("{ad}: {e:?}"));
        loop {
            let p = a.step(50).unwrap_or_else(|e| panic!("{ad}: {e:?}"));
            sonlu_denetle(&p).unwrap_or_else(|e| panic!("{ad}: ilerleme: {e}"));
            if p.accepted {
                break;
            }
        }
        let r = a.finish().unwrap_or_else(|e| panic!("{ad}: finish: {e:?}"));
        sonlu_denetle(&r.rapor).unwrap_or_else(|e| panic!("{ad}: rapor: {e}"));
        sonlu_denetle(&r.kriter).unwrap_or_else(|e| panic!("{ad}: kriter: {e}"));
        sonlu_denetle(&r.atama).unwrap_or_else(|e| panic!("{ad}: atama: {e}"));
        sonlu_denetle(&r.uyarilar).unwrap_or_else(|e| panic!("{ad}: uyarılar: {e}"));
        assert!(
            r.uyarilar
                .iter()
                .all(|u| u.kod() != "SONLU_OLMAYAN_ISTATISTIK"),
            "{ad}: beklenmedik SONLU_OLMAYAN_ISTATISTIK"
        );
        let sema = analyze_sheet(&bayt, &sayfa, 1).unwrap();
        sonlu_denetle(&sema).unwrap_or_else(|e| panic!("{ad}: şema: {e}"));
    }
    // Sabit tohumlu doğrulama senaryoları (denge raporu yeniden hesaplanmış olanlar dahil).
    for s in senaryolar::tumu() {
        sonlu_denetle(&s.sonuc.rapor).unwrap_or_else(|e| panic!("{}: rapor: {e}", s.ad));
        sonlu_denetle(&s.sonuc.kriter).unwrap_or_else(|e| panic!("{}: kriter: {e}", s.ad));
        sonlu_denetle(&s.sonuc.atama).unwrap_or_else(|e| panic!("{}: atama: {e}", s.ad));
        assert!(
            s.sonuc
                .uyarilar
                .iter()
                .all(|u| u.kod() != "SONLU_OLMAYAN_ISTATISTIK"),
            "{}: beklenmedik SONLU_OLMAYAN_ISTATISTIK",
            s.ad
        );
    }
}
