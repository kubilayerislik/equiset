//! Okuma sırasında sayı olmayan değerler (`ColumnSchema::sayi_olmayan_satirlar`), sentetik veri.

use equiset_core::Role::{Id, Numeric, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Cell, ColumnSpec, MissingMethod, ParsedRow, ParsedSheet,
    Role, Uyari, encode, inspect, parse_sheet, suggest,
};
use std::path::PathBuf;

fn s(t: &str) -> Cell {
    Cell::String(t.into())
}

/// Kimlik + tek veri sütunu ("Gelir"); satırlar Excel 2'den başlar.
fn sayfa(hucreler: Vec<Cell>) -> ParsedSheet {
    ParsedSheet {
        headers: vec!["Kimlik".into(), "Gelir".into()],
        rows: hucreler
            .into_iter()
            .enumerate()
            .map(|(i, c)| ParsedRow {
                excel_row: i as u32 + 2,
                cells: vec![s(&format!("P{i:03}")), c],
            })
            .collect(),
        warnings: vec![],
    }
}

fn yapilandirma(p: &ParsedSheet, roller: &[Role]) -> AllocationConfig {
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: "Sheet1".into(),
        header_row: 1,
        columns: p
            .headers
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                index: i as u32,
                header: h.clone(),
                role: *r,
                merges: vec![],
                ondalik_ayirici: Default::default(),
            })
            .collect(),
        n_t: 2,
        n_c: 2,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 0,
    }
}

#[test]
fn metin_bos_ve_hata_hucreleri() {
    let p = sayfa(vec![
        Cell::Float(10.0),
        s("bilinmiyor"),
        Cell::Empty,
        Cell::Error("#DIV/0!".into()),
        s("   "),
        Cell::Float(12.5),
        s("yok"),
        Cell::Bool(true),
    ]);
    let sema = suggest(&p);
    let g = &sema.columns[1];
    // Boş, hata hücresi ve boşluk metni girmez; metin ve DOĞRU/YANLIŞ girer.
    assert_eq!(g.sayi_olmayan_satirlar, vec![3, 8, 9]);
    assert_eq!(g.sayi_olmayan_ornek.as_deref(), Some("bilinmiyor"));
    // Önerilen rol sayısal değil: şema uyarısı yok.
    assert!(
        !sema
            .warnings
            .iter()
            .any(|u| matches!(u, Uyari::SayiOlmayanDeger { .. }))
    );
    // Sayısal olsaydı encode aynı satırları bildirir.
    let (_, w) = encode(&p, &yapilandirma(&p, &[Id, Numeric])).unwrap();
    assert!(w.iter().any(|u| matches!(
        u, Uyari::SayiOlmayanDeger { satirlar, .. } if satirlar == &g.sayi_olmayan_satirlar
    )));
    // Kimlik sütununda da metinler var, ama kimlik hep metin: sütun 0 listesi bütün satırlar.
    assert_eq!(sema.columns[0].sayi_olmayan_satirlar.len(), 8);
}

#[test]
fn belirsiz_sutunda_ayiricidan_bagimsiz() {
    // "12.500" iki yorumda da sayı; "bilinmiyor" ikisinde de değil.
    let p = sayfa(vec![
        s("12.500"),
        s("9.800"),
        s("bilinmiyor"),
        s("11.250"),
        s("yok"),
    ]);
    let g = &suggest(&p).columns[1];
    assert!(matches!(
        g.ondalik,
        equiset_core::OndalikCikarim::Belirsiz { .. }
    ));
    assert_eq!(g.sayi_olmayan_sayisi, 2);
    assert_eq!(g.sayi_olmayan_satirlar, vec![4, 6]);
    assert_eq!(g.sayi_olmayan_ornek.as_deref(), Some("bilinmiyor"));
    assert!(!g.sayi_olmayan_tek_deger);
}

#[test]
fn ayni_deger_tek_deger_sayilir_ve_satirlar_kesilir() {
    let mut v: Vec<Cell> = (0..15).map(|_| s("bilinmiyor")).collect();
    v.push(Cell::Float(1.0));
    v.push(Cell::Float(2.0));
    let g = &suggest(&sayfa(v)).columns[1];
    assert_eq!(g.sayi_olmayan_sayisi, 15);
    assert_eq!(g.sayi_olmayan_satirlar, (2..12).collect::<Vec<u32>>());
    assert!(g.sayi_olmayan_tek_deger);
}

#[test]
fn uzun_ornek_karakter_sinirinda_kirpilir() {
    let uzun = "ş".repeat(40);
    let g = &suggest(&sayfa(vec![s(&uzun), Cell::Float(1.0), Cell::Float(2.0)])).columns[1];
    assert_eq!(g.sayi_olmayan_ornek, Some(format!("{}…", "ş".repeat(30))));
}

#[test]
fn celiski_sutunda_satir_yok() {
    // Hem "3,5" (virgül) hem "1.5" (nokta): encode bu sütunu reddeder.
    let p = sayfa(vec![s("3,5"), s("1.5"), s("yok"), Cell::Float(2.0)]);
    let g = &suggest(&p).columns[1];
    assert!(matches!(
        g.ondalik,
        equiset_core::OndalikCikarim::Celiski { .. }
    ));
    assert_eq!(g.sayi_olmayan_sayisi, 0);
    assert!(g.sayi_olmayan_satirlar.is_empty());
    assert_eq!(g.sayi_olmayan_ornek, None);
}

#[test]
fn temiz_sutunda_bos() {
    let p = sayfa(vec![Cell::Float(1.0), s("2,5"), Cell::Empty, Cell::Int(4)]);
    let g = &suggest(&p).columns[1];
    assert!(g.sayi_olmayan_satirlar.is_empty());
    assert_eq!(g.sayi_olmayan_ornek, None);
}

#[test]
fn sayisal_onerilen_sutunda_liste_bos_ve_sema_uyarisi_yok() {
    let mut v: Vec<Cell> = (0..30).map(|i| Cell::Float(f64::from(i) * 1.5)).collect();
    v.push(Cell::Empty);
    let sema = suggest(&sayfa(v));
    assert_eq!(sema.columns[1].suggested, Numeric);
    assert_eq!(sema.columns[1].sayi_olmayan_sayisi, 0);
    assert!(
        !sema
            .warnings
            .iter()
            .any(|u| matches!(u, Uyari::SayiOlmayanDeger { .. }))
    );
}

fn testdata_dizini() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// Okuma sırasındaki liste, sütun sayısal olsaydı `encode`un bildirdiğiyle aynıdır
/// (her testdata dosyasının ilk sayfası, her sütun tek tek sayısal yapılır).
#[test]
fn testdata_ile_encode_esit() {
    let mut karsilastirilan = 0;
    let mut bos_olmayan = 0;
    let mut dosyalar: Vec<PathBuf> = std::fs::read_dir(testdata_dizini())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "xlsx"))
        .collect();
    dosyalar.sort();
    for d in dosyalar {
        let bytes = std::fs::read(&d).unwrap();
        let Ok(w) = inspect(&bytes) else { continue };
        let Ok(p) = parse_sheet(&bytes, &w.sheets[0].name, 1) else {
            continue;
        };
        let sema = suggest(&p);
        for (j, g) in sema.columns.iter().enumerate() {
            let mut roller = vec![Unused; p.headers.len()];
            roller[j] = Numeric;
            let mut c = yapilandirma(&p, &roller);
            c.n_t = 2;
            c.n_c = 2;
            let Ok((_, w)) = encode(&p, &c) else { continue };
            let enc: Vec<u32> = w
                .iter()
                .filter_map(|u| match u {
                    Uyari::SayiOlmayanDeger { sutun, satirlar } if sutun == &g.header => {
                        Some(satirlar.clone())
                    }
                    _ => None,
                })
                .flatten()
                .collect();
            let ad = format!("{} / {}", d.display(), g.header);
            assert_eq!(g.sayi_olmayan_sayisi as usize, enc.len(), "{ad}");
            assert_eq!(g.sayi_olmayan_satirlar, enc[..enc.len().min(10)], "{ad}");
            karsilastirilan += 1;
            bos_olmayan += usize::from(!enc.is_empty());
        }
    }
    assert!(
        karsilastirilan > 20,
        "karşılaştırma sayısı: {karsilastirilan}"
    );
    assert!(bos_olmayan > 0, "metin içeren sayısal sütun bulunamadı");
}
