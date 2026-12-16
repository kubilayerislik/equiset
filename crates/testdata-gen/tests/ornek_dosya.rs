//! Dosya adımındaki gömülü örnek dosya (`equiset-ornek.xlsx`, v0.3.0).

use std::collections::BTreeSet;
use std::path::PathBuf;

use equiset_core::{Cell, inspect, parse_sheet};
use equiset_testdata_gen::{ORNEK_ADI, ORNEK_SATIRLAR_ADI, ornek_dosya, ornek_satirlar_json};

const BASLIKLAR: [&str; 5] = ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim", "İl"];

fn testdata(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(ad)
}

fn sayfa() -> equiset_core::ParsedSheet {
    let b = ornek_dosya();
    let w = inspect(&b).unwrap();
    assert_eq!(w.sheets.len(), 1);
    parse_sheet(&b, &w.sheets[0].name, 1).unwrap()
}

fn metin(c: &Cell) -> String {
    match c {
        Cell::Empty => String::new(),
        Cell::String(t) => t.clone(),
        Cell::Float(x) => format!("{x}"),
        Cell::Int(x) => x.to_string(),
        diger => panic!("beklenmeyen hücre: {diger:?}"),
    }
}

fn sutun(s: &equiset_core::ParsedSheet, c: usize) -> Vec<Cell> {
    s.rows
        .iter()
        .map(|r| r.cells.get(c).cloned().unwrap_or(Cell::Empty))
        .collect()
}

fn bos_sayisi(s: &equiset_core::ParsedSheet, c: usize) -> usize {
    sutun(s, c)
        .iter()
        .filter(|h| matches!(h, Cell::Empty))
        .count()
}

fn duzeyler(s: &equiset_core::ParsedSheet, c: usize) -> BTreeSet<String> {
    sutun(s, c)
        .iter()
        .filter(|h| !matches!(h, Cell::Empty))
        .map(metin)
        .collect()
}

#[test]
fn bes_baslik_ve_55_veri_satiri() {
    let s = sayfa();
    assert_eq!(s.headers, BASLIKLAR);
    assert_eq!(s.rows.len(), 55);
    let kimlikler: Vec<String> = sutun(&s, 0).iter().map(metin).collect();
    let beklenen: Vec<String> = (1..=55).map(|i| format!("K{i:03}")).collect();
    assert_eq!(kimlikler, beklenen);
}

#[test]
fn bos_hucre_sayilari_ve_duzeyler() {
    let s = sayfa();
    assert_eq!(bos_sayisi(&s, 0), 0, "Kimlik");
    assert_eq!(bos_sayisi(&s, 1), 3, "Yaş");
    assert_eq!(bos_sayisi(&s, 2), 0, "Cinsiyet");
    assert_eq!(bos_sayisi(&s, 3), 2, "Öğrenim");
    assert_eq!(bos_sayisi(&s, 4), 0, "İl");
    for h in sutun(&s, 1) {
        match h {
            Cell::Empty => {}
            Cell::Float(x) => assert!(x.fract() == 0.0 && (18.0..=65.0).contains(&x), "{x}"),
            Cell::Int(x) => assert!((18..=65).contains(&x), "{x}"),
            diger => panic!("Yaş sayısal değil: {diger:?}"),
        }
    }
    let k = |v: &[&str]| v.iter().map(|t| t.to_string()).collect::<BTreeSet<_>>();
    assert_eq!(duzeyler(&s, 2), k(&["Kadın", "Erkek"]));
    assert_eq!(
        duzeyler(&s, 3),
        k(&["Lise", "Lisans", "Yüksek lisans", "Doktora"])
    );
    assert_eq!(duzeyler(&s, 4).len(), 5, "İl");
}

#[test]
fn iki_calistirmada_ayni_bayt() {
    assert_eq!(ornek_dosya(), ornek_dosya());
    assert_eq!(ornek_satirlar_json(), ornek_satirlar_json());
}

#[test]
fn depodaki_dosya_uretilenle_ayni() {
    assert_eq!(
        std::fs::read(testdata(ORNEK_ADI)).unwrap(),
        ornek_dosya(),
        "testdata yeniden üretilmeli"
    );
    assert_eq!(
        std::fs::read_to_string(testdata(ORNEK_SATIRLAR_ADI)).unwrap(),
        ornek_satirlar_json()
    );
}

/// Arayüzdeki örnek tablo `equiset-ornek-satirlar.json`'dan okunur: başlıklar ve üç satır,
/// dosyanın başlığı ve ilk üç veri satırıyla aynı olmalı (boş hücre yok).
#[test]
fn ornek_tablo_ilk_uc_satirla_ayni() {
    let s = sayfa();
    let mut beklenen = String::from("{\n  \"basliklar\": [");
    beklenen.push_str(
        &BASLIKLAR
            .iter()
            .map(|b| format!("\"{b}\""))
            .collect::<Vec<_>>()
            .join(", "),
    );
    beklenen.push_str("],\n  \"satirlar\": [\n");
    let satirlar: Vec<String> = s.rows[..3]
        .iter()
        .map(|r| {
            let h: Vec<String> = r
                .cells
                .iter()
                .map(|c| {
                    let t = metin(c);
                    assert!(!t.is_empty(), "ilk üç satırda boş hücre olmamalı");
                    format!("\"{t}\"")
                })
                .collect();
            format!("    [{}]", h.join(", "))
        })
        .collect();
    beklenen.push_str(&satirlar.join(",\n"));
    beklenen.push_str("\n  ]\n}\n");
    assert_eq!(ornek_satirlar_json(), beklenen);
}

#[test]
fn uret_ornek_dosyayi_ve_satirlari_yazar() {
    let d = tempfile::tempdir().unwrap();
    let yollar = equiset_testdata_gen::uret(d.path()).unwrap();
    assert!(yollar.contains(&d.path().join(ORNEK_ADI)));
    assert_eq!(
        std::fs::read(d.path().join(ORNEK_ADI)).unwrap(),
        ornek_dosya()
    );
    assert_eq!(
        std::fs::read_to_string(d.path().join(ORNEK_SATIRLAR_ADI)).unwrap(),
        ornek_satirlar_json()
    );
    let readme = std::fs::read_to_string(d.path().join("README.md")).unwrap();
    assert!(readme.contains(ORNEK_ADI) && readme.contains(ORNEK_SATIRLAR_ADI));
}
