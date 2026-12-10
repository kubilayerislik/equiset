//! `testdata/*.xlsx` dosyalarıyla okuma testleri (sentetik veri).

use equiset_core::{Cell, ExportMeta, WorkbookInfo, export, inspect};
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

#[test]
fn ornek_kucuk_basliklar() {
    let w = inspect(&oku("ornek-kucuk.xlsx")).unwrap();
    let s = &w.sheets[0];
    assert_eq!(s.name, "Katılımcılar");
    assert_eq!((s.rows, s.cols), (26, 6));
    assert_eq!(s.preview.len(), 20);
    let b: Vec<_> = s.preview[0]
        .iter()
        .map(|c| match c {
            Cell::String(t) => t.as_str(),
            _ => panic!("başlık metin değil"),
        })
        .collect();
    assert_eq!(
        b,
        ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]
    );
}

#[test]
fn tum_testdata_okunur() {
    let dosyalar = xlsx_dosyalari();
    assert_eq!(dosyalar.len(), 13);
    for f in dosyalar {
        inspect(&std::fs::read(&f).unwrap()).unwrap();
    }
}

#[test]
fn ilk_sayfa_bos() {
    let w = inspect(&oku("cok-sayfali.xlsx")).unwrap();
    assert_eq!(w.sheets.len(), 2);
    assert_eq!(
        (
            w.sheets[0].rows,
            w.sheets[0].cols,
            w.sheets[0].preview.len()
        ),
        (0, 0, 0)
    );
}

#[test]
fn bos_bayt_bos_dosya() {
    assert_eq!(inspect(&[]).unwrap_err().kod(), "BOS_DOSYA");
}

#[test]
fn metin_okunamadi() {
    assert_eq!(
        inspect("bu bir excel dosyası değil".as_bytes())
            .unwrap_err()
            .kod(),
        "OKUNAMADI"
    );
}

#[test]
fn metin_sayi_ham_kalir() {
    let w = inspect(&oku("metin-sayilar.xlsx")).unwrap();
    assert_eq!(w.sheets[0].preview[1][1], Cell::String("012".into()));
}

#[test]
fn ondalik_virgul_karisik() {
    let w = inspect(&oku("ondalik-virgul.xlsx")).unwrap();
    let hucreler: Vec<&Cell> = w.sheets[0].preview.iter().flatten().collect();
    assert!(
        hucreler
            .iter()
            .any(|c| matches!(c, Cell::String(t) if t.contains(',')))
    );
    assert!(
        hucreler
            .iter()
            .any(|c| matches!(c, Cell::Float(_) | Cell::Int(_)))
    );
}

#[test]
fn ilk_satir_beklenen_basliklarla_eslesir() {
    for (dosya, beklenen) in equiset_testdata_gen::beklenen_basliklar() {
        let w = inspect(&oku(dosya)).unwrap();
        let s = &w.sheets[0];
        if beklenen.is_empty() {
            assert!(s.preview.is_empty(), "{dosya}: önizleme boş olmalı");
            continue;
        }
        let mut gercek: Vec<String> = s.preview[0]
            .iter()
            .map(|c| match c {
                Cell::Empty => String::new(),
                Cell::String(t) => t.clone(),
                diger => panic!("{dosya}: başlık hücresi metin değil: {diger:?}"),
            })
            .collect();
        // Sondaki boş hücreler karşılaştırmadan önce kırpılır: kullanılan aralık
        // başka satırlar yüzünden daha geniş olabilir.
        let mut bekl: Vec<String> = beklenen.iter().map(|t| t.to_string()).collect();
        while gercek.last().is_some_and(String::is_empty) {
            gercek.pop();
        }
        while bekl.last().is_some_and(String::is_empty) {
            bekl.pop();
        }
        assert_eq!(gercek, bekl, "{dosya}");
    }
}

#[test]
fn yarim_xlsx_okunamadi_panik_yok() {
    let b = oku("ornek-kucuk.xlsx");
    let hata = inspect(&b[..b.len() / 2]).unwrap_err();
    assert_eq!(hata.kod(), "OKUNAMADI");
}

fn meta() -> ExportMeta {
    ExportMeta {
        input_name: "ornek-kucuk.xlsx".into(),
        created_at_unix_ms: 1_767_225_600_000,
    }
}

/// `Int(n)` rust_xlsxwriter ile sayı olarak yazılır ve calamine'den `Float`
/// dönebilir; bu yüzden `Int(n)` ile `Float(n as f64)` eşdeğer sayılır.
fn esdeger(a: &Cell, b: &Cell) -> bool {
    match (a, b) {
        (Cell::Int(i), Cell::Float(f)) | (Cell::Float(f), Cell::Int(i)) => *i as f64 == *f,
        _ => a == b,
    }
}

fn onizleme_esdeger(a: &[Vec<Cell>], b: &[Vec<Cell>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| esdeger(p, q)))
}

#[test]
fn gidis_donus() {
    let w = inspect(&oku("ornek-kucuk.xlsx")).unwrap();
    let out = inspect(&export(&w, &meta()).unwrap()).unwrap();
    assert_eq!(
        out.sheets
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        ["Önizleme", "Parametreler"]
    );
    assert!(onizleme_esdeger(
        &out.sheets[0].preview,
        &w.sheets[0].preview
    ));
    assert_eq!(out.sheets[1].preview[1][1], Cell::String("0.0.1".into()));
    assert_eq!(
        out.sheets[1].preview[2][1],
        Cell::String("ornek-kucuk.xlsx".into())
    );
}

#[test]
fn ayni_girdi_ayni_bayt() {
    let w = inspect(&oku("ornek-kucuk.xlsx")).unwrap();
    assert_eq!(export(&w, &meta()).unwrap(), export(&w, &meta()).unwrap());
}

#[test]
fn ilk_sayfa_bos_disa_aktarilir() {
    let w = inspect(&oku("cok-sayfali.xlsx")).unwrap();
    let out = inspect(&export(&w, &meta()).unwrap()).unwrap();
    assert!(out.sheets[0].preview.is_empty());
    assert_eq!(out.sheets[1].preview[3][1], Cell::Float(2.0));
}

#[test]
fn aralik_disi_tarih_hata() {
    let w = WorkbookInfo { sheets: vec![] };
    let m = ExportMeta {
        input_name: "x".into(),
        created_at_unix_ms: i64::MIN,
    };
    let e = export(&w, &m).unwrap_err();
    assert_eq!(e.kod(), "YAZILAMADI");
}

#[test]
fn eksik_veri_ham_hucreler() {
    let w = inspect(&oku("eksik-veri.xlsx")).unwrap();
    let s = &w.sheets[0];
    assert_eq!((s.rows, s.cols), (41, 7));
    assert_eq!(s.preview[5][1], Cell::Empty); // i = 5, Yaş boş
    assert!(matches!(s.preview[1][5], Cell::DateTime(_))); // tarih
    assert!(matches!(s.preview[1][6], Cell::Bool(_))); // mantıksal
    assert_eq!(s.preview[1][4], Cell::String("Merkez".into()));
}
