//! `parse_sheet` testleri (sentetik veri).

use equiset_core::io::parse::hucre_temizle;
use equiset_core::{Cell, Uyari, parse_sheet, sutun_harfi};
use rust_xlsxwriter::{Formula, Workbook};
use std::path::PathBuf;

fn testdata_dizini() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn oku(ad: &str) -> Vec<u8> {
    std::fs::read(testdata_dizini().join(ad)).expect("testdata dosyası okunamadı")
}

fn bosluklu_xlsx() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "A").unwrap();
    ws.write_string(0, 1, "B").unwrap();
    for (r, (x, y)) in [("a", "b"), ("   ", "   "), ("c", "d")].iter().enumerate() {
        ws.write_string(r as u32 + 1, 0, *x).unwrap();
        ws.write_string(r as u32 + 1, 1, *y).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

fn hata_xlsx() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "A").unwrap();
    ws.write_string(0, 1, "B").unwrap();
    ws.write_number(1, 0, 1.0).unwrap();
    ws.write_number(1, 1, 2.0).unwrap();
    ws.write_number(2, 0, 3.0).unwrap();
    ws.write_formula(2, 1, Formula::new("=1/0").set_result("#DIV/0!"))
        .unwrap();
    wb.save_to_buffer().unwrap()
}

#[test]
fn ornek_kucuk_ayristirilir() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    assert_eq!(
        p.headers,
        ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]
    );
    assert_eq!(p.rows.len(), 25);
    assert_eq!(p.rows[0].excel_row, 2);
    assert_eq!(p.rows[0].cells[0], Cell::String("K001".into()));
    assert!(p.warnings.is_empty());
}

#[test]
fn bos_satirlar_atlanir() {
    let p = parse_sheet(&oku("bos-satirlar.xlsx"), "Sheet1", 1).unwrap();
    let satirlar: Vec<u32> = p.rows.iter().map(|r| r.excel_row).collect();
    assert_eq!(satirlar, [2, 3, 4, 6, 7, 8, 9, 10, 12, 13, 14, 15]);
    assert!(p.warnings.contains(&Uyari::BosSatir { sayi: 2 }));
}

#[test]
fn birlesik_hucreler_kopyalanir() {
    let p = parse_sheet(&oku("birlesik-hucreler.xlsx"), "Sheet1", 2).unwrap();
    assert_eq!(p.headers, ["Sütun A", "Ön test", "Son test", "Sütun D"]);
    assert_eq!(p.rows.len(), 15);
    let sube: Vec<&Cell> = p.rows.iter().map(|r| &r.cells[3]).collect();
    assert!(sube[..5].iter().all(|c| **c == Cell::String("A".into())));
    assert!(sube[10..].iter().all(|c| **c == Cell::String("C".into())));
    assert!(
        p.warnings
            .contains(&Uyari::BirlesikHucre { bolge_sayisi: 3 })
    );
}

#[test]
fn baslikta_birlesik_bolge_yinelenen_ad_olur() {
    let p = parse_sheet(&oku("birlesik-hucreler.xlsx"), "Sheet1", 1).unwrap();
    assert_eq!(p.headers, ["Kimlik", "Ölçümler", "Ölçümler (2)", "Şube"]);
    assert!(
        p.warnings.iter().any(
            |u| matches!(u, Uyari::YinelenenBaslik { yeni_ad, .. } if yeni_ad == "Ölçümler (2)")
        )
    );
}

#[test]
fn sayfa_yok() {
    assert_eq!(
        parse_sheet(&oku("cok-sayfali.xlsx"), "Yok", 1)
            .unwrap_err()
            .kod(),
        "SAYFA_YOK"
    );
}

#[test]
fn baslik_satiri_gecersiz() {
    for (dosya, sayfa, satir) in [
        ("cok-sayfali.xlsx", "Boş", 1),
        ("ornek-kucuk.xlsx", "Katılımcılar", 0),
        ("ornek-kucuk.xlsx", "Katılımcılar", 27),
    ] {
        assert_eq!(
            parse_sheet(&oku(dosya), sayfa, satir).unwrap_err().kod(),
            "BASLIK_SATIRI_GECERSIZ",
            "{dosya} {satir}"
        );
    }
}

#[test]
fn son_satir_baslik_olunca_veri_yok() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 26).unwrap();
    assert!(p.rows.is_empty());
}

#[test]
fn sutun_harfleri() {
    assert_eq!(
        [
            sutun_harfi(0),
            sutun_harfi(25),
            sutun_harfi(26),
            sutun_harfi(701),
            sutun_harfi(702)
        ],
        ["A", "Z", "AA", "ZZ", "AAA"]
    );
}

#[test]
fn yalnizca_bosluklu_satir_bos_sayilir() {
    let p = parse_sheet(&bosluklu_xlsx(), "Sheet1", 1).unwrap();
    assert_eq!(p.rows.len(), 2);
    assert!(p.warnings.contains(&Uyari::BosSatir { sayi: 1 }));
}

#[test]
fn hata_hucresi_bos_ve_uyari() {
    let p = parse_sheet(&hata_xlsx(), "Sheet1", 1).unwrap();
    assert_eq!(p.rows.len(), 2);
    // Formülün önbellek sonucu "#DIV/0!" olarak yazılır; calamine bunu hata hücresi okur.
    assert_eq!(p.rows[1].cells[1], Cell::Empty);
    assert!(p.warnings.contains(&Uyari::HataliHucre {
        sutun: "B".into(),
        satirlar: vec![3]
    }));
}

#[test]
fn hucre_temizle_hatayi_bosa_cevirir() {
    assert_eq!(
        hucre_temizle(Cell::Error("#DIV/0!".into())),
        (Cell::Empty, true)
    );
    assert_eq!(
        hucre_temizle(Cell::String(" x ".into())),
        (Cell::String(" x ".into()), false)
    );
    assert_eq!(hucre_temizle(Cell::Int(1)), (Cell::Int(1), false));
}

#[test]
fn aralik_a1de_baslamiyorsa_ofsetler_dogru() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(2, 2, "P").unwrap(); // C3
    ws.write_string(2, 3, "Q").unwrap(); // D3
    // E3 boş başlık
    ws.write_string(3, 2, "a").unwrap();
    ws.write_string(3, 3, "b").unwrap();
    ws.write_string(3, 4, "c").unwrap();
    ws.write_string(4, 2, "d").unwrap();
    ws.write_string(4, 3, "e").unwrap();
    ws.write_string(4, 4, "f").unwrap();
    let bayt = wb.save_to_buffer().unwrap();
    let p = parse_sheet(&bayt, "Sheet1", 3).unwrap();
    assert_eq!(p.headers, ["P", "Q", "Sütun E"]);
    let satirlar: Vec<u32> = p.rows.iter().map(|r| r.excel_row).collect();
    assert_eq!(satirlar, [4, 5]);
    for satir in [1, 2] {
        assert_eq!(
            parse_sheet(&bayt, "Sheet1", satir).unwrap_err().kod(),
            "BASLIK_SATIRI_GECERSIZ"
        );
    }
}

#[test]
fn hatali_hucre_atlanan_satiri_saymaz() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "A").unwrap();
    ws.write_string(0, 1, "B").unwrap();
    ws.write_string(1, 0, "x").unwrap();
    ws.write_string(1, 1, "y").unwrap();
    // 3. satır: yalnızca B3 hata, aksi boş -> boş satır olarak atlanır.
    ws.write_formula(2, 1, Formula::new("=NA()").set_result("#N/A"))
        .unwrap();
    ws.write_string(3, 0, "z").unwrap();
    ws.write_string(3, 1, "w").unwrap();
    let p = parse_sheet(&wb.save_to_buffer().unwrap(), "Sheet1", 1).unwrap();
    let satirlar: Vec<u32> = p.rows.iter().map(|r| r.excel_row).collect();
    assert_eq!(satirlar, [2, 4]);
    assert!(p.warnings.contains(&Uyari::BosSatir { sayi: 1 }));
    assert!(
        !p.warnings
            .iter()
            .any(|u| matches!(u, Uyari::HataliHucre { .. })),
        "{:?}",
        p.warnings
    );
}

#[test]
fn baslikta_hata_hucresi_uyarir() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "A").unwrap();
    ws.write_formula(0, 1, Formula::new("=NA()").set_result("#N/A"))
        .unwrap();
    ws.write_string(1, 0, "x").unwrap();
    ws.write_string(1, 1, "y").unwrap();
    let p = parse_sheet(&wb.save_to_buffer().unwrap(), "Sheet1", 1).unwrap();
    assert_eq!(p.headers, ["A", "Sütun B"]);
    assert!(
        p.warnings.contains(&Uyari::HataliBaslik {
            sutun: 2,
            yeni_ad: "Sütun B".into()
        }),
        "{:?}",
        p.warnings
    );
}

#[test]
fn birlesik_hucre_aralik_disi_sayilmaz() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    // Başlık 3. satırda; 1-2. satırlardaki birleştirme okunan aralığın dışında.
    ws.merge_range(0, 0, 0, 1, "Üst", &rust_xlsxwriter::Format::new())
        .unwrap();
    ws.write_string(2, 0, "A").unwrap();
    ws.write_string(2, 1, "B").unwrap();
    ws.write_string(3, 0, "x").unwrap();
    ws.write_string(3, 1, "y").unwrap();
    ws.write_string(4, 0, "z").unwrap();
    ws.write_string(4, 1, "w").unwrap();
    // Aralık içinde bir birleştirme.
    ws.merge_range(3, 1, 4, 1, "m", &rust_xlsxwriter::Format::new())
        .unwrap();
    // Başlık altında ama kullanılan sütunların sağında (hücre verisi yok): aralık dışı.
    ws.merge_range(3, 10, 4, 11, "", &rust_xlsxwriter::Format::new())
        .unwrap();
    let p = parse_sheet(&wb.save_to_buffer().unwrap(), "Sheet1", 3).unwrap();
    assert!(
        p.warnings
            .contains(&Uyari::BirlesikHucre { bolge_sayisi: 1 }),
        "{:?}",
        p.warnings
    );
}
