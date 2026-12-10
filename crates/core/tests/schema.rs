//! `analyze_sheet` testleri (sentetik veri).

use equiset_core::{Role, Uyari, YinelenenDeger, analyze_sheet, inspect};
use std::path::PathBuf;

fn testdata_dizini() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn oku(ad: &str) -> Vec<u8> {
    std::fs::read(testdata_dizini().join(ad)).expect("testdata dosyası okunamadı")
}

fn xlsx_dosyalari() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(testdata_dizini())
        .expect("testdata dizini yok")
        .map(|e| e.expect("dizin girdisi").path())
        .filter(|p| p.extension().is_some_and(|x| x == "xlsx"))
        .collect();
    v.sort();
    v
}

fn ilk_sayfa(dosya: &PathBuf) -> String {
    let w = inspect(&std::fs::read(dosya).unwrap()).unwrap();
    w.sheets[0].name.clone()
}

fn roller(dosya: &str, sayfa: &str, satir: u32) -> Vec<Role> {
    analyze_sheet(&oku(dosya), sayfa, satir)
        .unwrap()
        .columns
        .iter()
        .map(|c| c.suggested)
        .collect()
}
use Role::*;

#[test]
fn oneriler_testdata() {
    assert_eq!(
        roller("ornek-kucuk.xlsx", "Katılımcılar", 1),
        [
            Id,
            Numeric,
            Categorical,
            Categorical,
            Categorical,
            Categorical
        ]
    );
    assert_eq!(
        roller("turkce-basliklar.xlsx", "Sheet1", 1),
        [Id, Numeric, Categorical, Categorical, Categorical, Numeric]
    );
    assert_eq!(
        roller("metin-sayilar.xlsx", "Sheet1", 1),
        [Id, Categorical, Numeric, Numeric]
    );
    assert_eq!(
        roller("ondalik-virgul.xlsx", "Sheet1", 1),
        [Id, Numeric, Numeric]
    );
    assert_eq!(
        roller("sabit-ve-bos-sutun.xlsx", "Sheet1", 1),
        [Id, Numeric, Unused, Unused, Unused]
    );
    assert_eq!(
        roller("yinelenen-kimlik.xlsx", "Sheet1", 1),
        [Id, Numeric, Categorical]
    );
    assert_eq!(
        roller("cok-duzeyli.xlsx", "Sheet1", 1),
        [Id, Numeric, Unused]
    );
    assert_eq!(
        roller("eksik-veri.xlsx", "Sheet1", 1),
        [
            Id,
            Numeric,
            Numeric,
            Categorical,
            Categorical,
            Unused,
            Categorical
        ]
    );
    let b = roller("buyuk-1000.xlsx", "Sheet1", 1);
    assert_eq!(b[..2], [Id, Unused]);
    assert_eq!(b[2..11], [Numeric; 9]);
    assert_eq!(b[11..], [Categorical; 4]);
}

#[test]
fn tabaka_hic_onerilmez() {
    for dosya in xlsx_dosyalari() {
        if let Ok(s) = analyze_sheet(&std::fs::read(&dosya).unwrap(), &ilk_sayfa(&dosya), 1) {
            assert!(
                s.columns.iter().all(|c| c.suggested != Stratum),
                "{dosya:?}"
            );
        }
    }
}

#[test]
fn uyarilar_testdata() {
    let s = analyze_sheet(&oku("sabit-ve-bos-sutun.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::SabitSutun {
        sutun: "Sabit değer".into()
    }));
    assert!(s.warnings.contains(&Uyari::BosSutun {
        sutun: "Boş sütun".into()
    }));
    assert!(s.warnings.contains(&Uyari::SabitSutun {
        sutun: "Tek düzeyli kategori".into()
    }));

    let s = analyze_sheet(&oku("yinelenen-kimlik.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::YinelenenKimlik {
        sutun: "Kimlik".into(),
        degerler: vec![YinelenenDeger {
            deger: "K007".into(),
            satirlar: vec![8, 15]
        }],
    }));

    let s = analyze_sheet(&oku("cok-duzeyli.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::CokDuzeyli {
        sutun: "Meslek".into(),
        duzey_sayisi: 40
    }));
    let s = analyze_sheet(&oku("buyuk-1000.xlsx"), "Sheet1", 1).unwrap();
    assert!(
        !s.warnings
            .iter()
            .any(|u| matches!(u, Uyari::CokDuzeyli { .. }))
    );
}

#[test]
fn eksik_ve_nadir_duzey_bilgisi() {
    let s = analyze_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = |ad: &str| s.columns.iter().find(|c| c.header == ad).unwrap();
    assert_eq!(
        (c("Yaş").missing, c("Gelir").missing, c("Cinsiyet").missing),
        (4, 5, 3)
    );
    let bolge = c("Bölge");
    assert_eq!(bolge.rare_merge.as_ref().unwrap().to, "Diğer");
    let mut from = bolge.rare_merge.as_ref().unwrap().from.clone();
    from.sort();
    assert_eq!(from, ["Ada", "Merkez"]);
    assert!(
        s.warnings
            .iter()
            .any(|u| matches!(u, Uyari::NadirDuzey { sutun, .. } if sutun == "Bölge"))
    );
}

#[test]
fn buyuk_harf_turkce_kimlik_basliklari() {
    use equiset_core::{Cell, ParsedRow, ParsedSheet, suggest};
    for (baslik, id_olmali) in [
        ("KİMLİK", true),
        ("SİCİL", true),
        ("TC KİMLİK NO", true),
        ("ID", true),
        ("YAŞ", false),
    ] {
        let p = ParsedSheet {
            headers: vec!["Yaş".into(), baslik.into()],
            rows: (0..4u32)
                .map(|i| ParsedRow {
                    excel_row: i + 2,
                    cells: vec![
                        Cell::Float(20.5 + f64::from(i % 2)),
                        Cell::String(format!("K{i}")),
                    ],
                })
                .collect(),
            warnings: vec![],
        };
        let s = suggest(&p);
        assert_eq!(s.columns[1].suggested == Role::Id, id_olmali, "{baslik}");
    }
}
