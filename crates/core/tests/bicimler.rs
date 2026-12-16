//! xls, xlsb ve ods dosyalarının xlsx aslıyla eşdeğerliği.

use equiset_core::{Tur, Value, interpret, parse_sheet, suggest};
use std::path::PathBuf;

fn testdata_dizini() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn oku(ad: &str) -> Vec<u8> {
    std::fs::read(testdata_dizini().join(ad)).expect("testdata dosyası okunamadı")
}

/// Dört kaynak dosya × üç biçim: başlıklar aynı, satır sayısı aynı, her hücrenin
/// interpret() sonucu xlsx aslıyla aynı; şema önerileri aynı.
#[test]
fn bicimler_xlsx_ile_esdeger() {
    for (ad, sayfa) in [
        ("ornek-kucuk", "Katılımcılar"),
        ("turkce-basliklar", "Sheet1"),
        ("metin-sayilar", "Sheet1"),
        ("ondalik-virgul", "Sheet1"),
    ] {
        let asil = parse_sheet(&oku(&format!("{ad}.xlsx")), sayfa, 1).unwrap();
        for uz in ["xls", "xlsb", "ods"] {
            let b = oku(&format!("bicimler/{ad}.{uz}"));
            let p = parse_sheet(&b, sayfa, 1).unwrap();
            assert_eq!(p.headers, asil.headers, "{ad}.{uz}");
            assert_eq!(p.rows.len(), asil.rows.len(), "{ad}.{uz}");
            for (x, y) in p.rows.iter().zip(&asil.rows) {
                let xi: Vec<Value> = x.cells.iter().map(interpret).collect();
                let yi: Vec<Value> = y.cells.iter().map(interpret).collect();
                assert_eq!(xi, yi, "{ad}.{uz} satır {}", y.excel_row);
            }
            let ra: Vec<(Tur, bool)> = suggest(&asil)
                .columns
                .iter()
                .map(|c| (c.tur, c.kimlik_adayi))
                .collect();
            let rb: Vec<(Tur, bool)> = suggest(&p)
                .columns
                .iter()
                .map(|c| (c.tur, c.kimlik_adayi))
                .collect();
            assert_eq!(rb, ra, "{ad}.{uz}");
        }
    }
}
