//! Atama sayfası ve gidiş-dönüş testleri (sentetik veri).

mod ortak;

use calamine::{Xlsx, open_workbook_from_rs};
use equiset_core::MissingMethod::{ExcludeRows, MeanIndicator};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::io::ParsedSheet;
use equiset_core::io::sayfa::{SayfaGorevi, sayfa_bul};
use equiset_core::io::sonuc::{
    GRUP_ATANMADI, NEDEN_EKSIK, NEDEN_SECILMEDI, SUTUN_GRUP, SUTUN_NEDEN, SUTUN_SATIR_NO,
    SUTUN_TABAKA, atama_sayfasi_bayt,
};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, Cell, ColumnSpec,
    MissingMethod, OndalikAyirici, Role, Tur, encode, interpret_with, parse_sheet, tabakalari_kur,
};
use ortak::{kimlik, sutun};
use rust_xlsxwriter::Workbook;
use std::path::PathBuf;

fn oku(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

#[allow(clippy::too_many_arguments)]
fn yapilandirma(
    bayt: &[u8],
    sayfa: &str,
    baslik_satiri: u32,
    roller: &[Role],
    ondalik: OndalikAyirici,
    missing: MissingMethod,
    n_t: u32,
    n_c: u32,
) -> AllocationConfig {
    let p = parse_sheet(bayt, sayfa, baslik_satiri).unwrap();
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: sayfa.into(),
        header_row: baslik_satiri,
        kimlik_sutunu: kimlik(roller),
        columns: p
            .headers
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                ondalik_ayirici: if *r == Numeric {
                    ondalik
                } else {
                    OndalikAyirici::Otomatik
                },
                ..sutun(i as u32, h.clone(), *r)
            })
            .collect(),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing,
        seed: 7,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

fn calistir(bayt: &[u8], c: AllocationConfig) -> AllocationResult {
    let mut a = Allocator::new(bayt, c).unwrap();
    let p = a.step(u32::MAX).unwrap();
    assert!(p.accepted);
    a.finish().unwrap()
}

/// Atama sayfasını okur; sayfa ürünün bulma işleviyle bulunur (spec §4.2).
fn atama_oku(bayt: &[u8]) -> ParsedSheet {
    let wb: Xlsx<_> = open_workbook_from_rs(std::io::Cursor::new(bayt.to_vec())).unwrap();
    let ad = sayfa_bul(&wb, SayfaGorevi::Atama, None).unwrap();
    parse_sheet(bayt, &ad, 1).unwrap()
}

/// Gidiş-dönüş sözünün her parçasını denetler; ham tür farklarını döner.
fn gidis_donus(ad: &str, r: &AllocationResult) -> Vec<(String, String)> {
    let bayt = atama_sayfasi_bayt(r).unwrap();
    let p2 = atama_oku(&bayt);
    let n = r.sayfa.headers.len();
    assert_eq!(&p2.headers[..n], &r.sayfa.headers[..], "{ad}: başlıklar");
    assert_eq!(p2.rows.len(), r.sayfa.rows.len(), "{ad}: satır sayısı");

    let mut c2 = r.config.clone();
    c2.header_row = 1;
    for (i, h) in p2.headers.iter().enumerate().skip(n) {
        c2.columns.push(sutun(i as u32, h.clone(), Unused));
    }
    let (m2, _) = encode(&p2, &c2).unwrap();
    let m1 = &r.kodlama;
    assert_eq!(m1.data.len(), m2.data.len(), "{ad}: data uzunluğu");
    for (a, b) in m1.data.iter().zip(&m2.data) {
        assert_eq!(a.to_bits(), b.to_bits(), "{ad}: data");
    }
    assert_eq!(m1.k, m2.k);
    assert_eq!(m1.columns, m2.columns, "{ad}: columns");
    assert_eq!(m1.variables, m2.variables, "{ad}: variables");
    assert_eq!(m1.strata_keys, m2.strata_keys, "{ad}: strata_keys");
    assert_eq!(m1.persons.len(), m2.persons.len(), "{ad}: persons");
    assert_eq!(m1.excluded.len(), m2.excluded.len(), "{ad}: excluded");

    // Satır no sütunu özgün person_rows / excluded_rows ile eşleşir.
    let satir_no = |idx: u32| match &p2.rows[idx as usize].cells[n] {
        Cell::Float(f) => *f as u32,
        Cell::Int(i) => *i as u32,
        x => panic!("Satır no sayı değil: {x:?}"),
    };
    let s1: Vec<u32> = m2.persons.iter().map(|&i| satir_no(i)).collect();
    assert_eq!(s1, m1.person_rows, "{ad}: person_rows");
    let s2: Vec<u32> = m2.excluded.iter().map(|&i| satir_no(i)).collect();
    assert_eq!(s2, m1.excluded_rows, "{ad}: excluded_rows");

    let (plan2, _) = tabakalari_kur(&m2, r.config.n_t, r.config.n_c, r.config.seed).unwrap();
    assert_eq!(plan2, r.plan, "{ad}: StrataPlan");

    // Ayrıştırılmış değerler her hücrede aynı; ham tür farkları raporlanır.
    let mut farklar = Vec::new();
    for (s1, s2) in r.sayfa.rows.iter().zip(&p2.rows) {
        for (a, b) in s1.cells.iter().zip(&s2.cells) {
            assert_eq!(
                interpret_with(a, None),
                interpret_with(b, None),
                "{ad}: hücre {a:?} / {b:?}"
            );
            if std::mem::discriminant(a) != std::mem::discriminant(b) {
                let f = (format!("{a:?}"), format!("{b:?}"));
                let tur = |s: &str| s.split('(').next().unwrap().to_string();
                let t = (tur(&f.0), tur(&f.1));
                if !farklar.contains(&t) {
                    farklar.push(t);
                }
            }
        }
    }
    println!("{ad}: ham tür farkları (özgün -> okunan): {farklar:?}");
    farklar
}

#[test]
fn gidis_donus_testdata() {
    let mut tum = Vec::new();

    let b = oku("ornek-kucuk.xlsx");
    let c = yapilandirma(
        &b,
        "Katılımcılar",
        1,
        &[Id, Numeric, Categorical, Unused, Stratum, Unused],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        12,
        13,
    );
    tum.push(gidis_donus("ornek-kucuk", &calistir(&b, c)));

    let b = oku("eksik-veri.xlsx");
    let roller = [Id, Numeric, Numeric, Categorical, Unused, Unused, Unused];
    for (ad, m) in [
        ("eksik-veri/MeanIndicator", MeanIndicator),
        ("eksik-veri/ExcludeRows", ExcludeRows),
    ] {
        let c = yapilandirma(
            &b,
            "Sheet1",
            1,
            &roller,
            OndalikAyirici::Otomatik,
            m,
            10,
            10,
        );
        let r = calistir(&b, c);
        if m == ExcludeRows {
            assert!(!r.kodlama.excluded.is_empty());
        }
        tum.push(gidis_donus(ad, &r));
    }

    let b = oku("tabakali-600.xlsx");
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[
            Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
        ],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        100,
        100,
    );
    tum.push(gidis_donus("tabakali-600", &calistir(&b, c)));

    let b = oku("ondalik-virgul.xlsx");
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[Id, Numeric, Numeric],
        OndalikAyirici::Nokta,
        MeanIndicator,
        5,
        5,
    );
    let c = AllocationConfig {
        columns: c
            .columns
            .into_iter()
            .map(|mut s| {
                if s.dengelensin && s.tur == Tur::Sayi {
                    s.ondalik_ayirici = OndalikAyirici::Virgul;
                }
                s
            })
            .collect(),
        ..c
    };
    tum.push(gidis_donus("ondalik-virgul", &calistir(&b, c)));

    let b = oku("metin-sayilar.xlsx");
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[Id, Categorical, Numeric, Numeric],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        5,
        5,
    );
    tum.push(gidis_donus("metin-sayilar", &calistir(&b, c)));

    let b = oku("birlesik-hucreler.xlsx");
    let c = yapilandirma(
        &b,
        "Sheet1",
        2,
        &[Id, Numeric, Numeric, Categorical],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        5,
        5,
    );
    tum.push(gidis_donus("birlesik-hucreler", &calistir(&b, c)));

    // Beklenen izin verilen fark: yalnızca Int -> Float.
    for f in tum.iter().flatten() {
        assert_eq!(f, &("Int".to_string(), "Float".to_string()));
    }
}

/// Tek sayfalı, başlık + (metin, sayı) satırlı girdi.
fn kucuk_kitap(basliklar: &[&str], satirlar: &[(&str, f64)]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in basliklar.iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for (i, (m, x)) in satirlar.iter().enumerate() {
        ws.write_string(i as u32 + 1, 0, *m).unwrap();
        ws.write_number(i as u32 + 1, 1, *x).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

fn kucuk_sonuc(basliklar: &[&str], satirlar: &[(&str, f64)]) -> AllocationResult {
    let b = kucuk_kitap(basliklar, satirlar);
    let roller = [Id, Numeric];
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &roller,
        OndalikAyirici::Otomatik,
        MeanIndicator,
        2,
        2,
    );
    calistir(&b, c)
}

#[test]
fn esittir_ile_baslayan_metin_metin_kalir() {
    let metinler = ["=1+1", "=HYPERLINK(\"x\")", "+5", "-3", "normal"];
    let satirlar: Vec<(&str, f64)> = metinler
        .iter()
        .enumerate()
        .map(|(i, m)| (*m, i as f64))
        .collect();
    let r = kucuk_sonuc(&["Ad", "X"], &satirlar);
    let p = atama_oku(&atama_sayfasi_bayt(&r).unwrap());
    for (i, m) in metinler.iter().enumerate() {
        assert_eq!(p.rows[i].cells[0], Cell::String((*m).to_string()));
    }
}

#[test]
fn tarih_hucreleri_tarih_kalir() {
    let b = oku("eksik-veri.xlsx");
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[Id, Numeric, Numeric, Categorical, Unused, Unused, Unused],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        10,
        10,
    );
    let r = calistir(&b, c);
    let p = atama_oku(&atama_sayfasi_bayt(&r).unwrap());
    let j = 5;
    let mut sayac = 0;
    for (a, b) in r.sayfa.rows.iter().zip(&p.rows) {
        if let Cell::DateTime(s) = a.cells[j] {
            assert_eq!(b.cells[j], Cell::DateTime(s));
            sayac += 1;
        }
    }
    assert!(sayac > 0);
}

#[test]
fn hata_hucresi_eksik_kalir() {
    let mut r = kucuk_sonuc(
        &["Ad", "X"],
        &[("a", 1.0), ("b", 2.0), ("c", 3.0), ("d", 4.0)],
    );
    r.sayfa.rows[1].cells[1] = Cell::Error("#DIV/0!".into());
    let p = atama_oku(&atama_sayfasi_bayt(&r).unwrap());
    assert_eq!(p.rows[1].cells[1], Cell::Empty);
}

#[test]
fn yinelenen_ve_bos_basliklar_gidis_donus() {
    // Başlıklar: "Yaş", "Yaş" (-> "Yaş (2)"), boş (-> "Sütun C").
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    ws.write_string(0, 0, "Yaş").unwrap();
    ws.write_string(0, 1, "Yaş").unwrap();
    for i in 0..12u32 {
        ws.write_number(i + 1, 0, f64::from(i * 5 % 7)).unwrap();
        ws.write_number(i + 1, 1, f64::from(i * 3 % 5)).unwrap();
        ws.write_string(i + 1, 2, format!("v{}", i % 2)).unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[Numeric, Numeric, Categorical],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        5,
        5,
    );
    let r = calistir(&b, c);
    assert_eq!(r.sayfa.headers, ["Yaş", "Yaş (2)", "Sütun C"]);
    gidis_donus("yinelenen-bos", &r);
}

#[test]
fn grup_tabaka_neden_sutunlari() {
    // 12 kişi, 4 + 4 atanır (4 kişi seçilmez); bir kişinin X'i boş ve ExcludeRows.
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    ws.write_string(0, 0, "Ad").unwrap();
    ws.write_string(0, 1, "X").unwrap();
    ws.write_string(0, 2, "Kat").unwrap();
    for i in 0..13u32 {
        ws.write_string(i + 1, 0, format!("k{i}")).unwrap();
        if i != 3 {
            ws.write_number(i + 1, 1, f64::from(i * 7 % 11)).unwrap();
        }
        ws.write_string(i + 1, 2, if i % 2 == 0 { "A" } else { "B" })
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[Id, Numeric, Stratum],
        OndalikAyirici::Otomatik,
        ExcludeRows,
        4,
        4,
    );
    let r = calistir(&b, c);
    let p = atama_oku(&atama_sayfasi_bayt(&r).unwrap());
    assert_eq!(
        p.headers[3..],
        [SUTUN_SATIR_NO, SUTUN_GRUP, SUTUN_TABAKA, SUTUN_NEDEN]
    );
    let metin = |c: &Cell| match c {
        Cell::String(s) => s.clone(),
        Cell::Empty => String::new(),
        x => panic!("{x:?}"),
    };
    let (mut d, mut k, mut at, mut eksik, mut secilmedi) = (0, 0, 0, 0, 0);
    for (i, s) in p.rows.iter().enumerate() {
        let no = match s.cells[3] {
            Cell::Float(f) => f as u32,
            Cell::Int(x) => x as u32,
            ref x => panic!("{x:?}"),
        };
        assert_eq!(no, r.sayfa.rows[i].excel_row);
        let (g, t, n) = (metin(&s.cells[4]), metin(&s.cells[5]), metin(&s.cells[6]));
        match (g.as_str(), n.as_str()) {
            ("Deney", "") => d += 1,
            ("Kontrol", "") => k += 1,
            (x, NEDEN_EKSIK) => {
                assert_eq!(x, GRUP_ATANMADI);
                assert_eq!(t, "");
                eksik += 1;
            }
            (x, NEDEN_SECILMEDI) => {
                assert_eq!(x, GRUP_ATANMADI);
                assert!(!t.is_empty());
                secilmedi += 1;
            }
            x => panic!("beklenmeyen: {x:?}"),
        }
        if n != NEDEN_EKSIK {
            assert!(!t.is_empty(), "uygun kişinin tabakası dolu olmalı");
        }
        at += usize::from(g == GRUP_ATANMADI);
    }
    assert_eq!((d, k), (4, 4));
    assert_eq!(eksik, 1);
    assert_eq!(secilmedi, 12 - 8);
    assert_eq!(at, eksik + secilmedi);
}

#[test]
fn ek_sutun_ad_cakismasi_sonek_alir() {
    // Girdide "Grup" ve "Satır no" başlıkları.
    let r = kucuk_sonuc(
        &["Grup", "Satır no"],
        &[("a", 1.0), ("b", 2.0), ("c", 3.0), ("d", 4.0)],
    );
    let p = atama_oku(&atama_sayfasi_bayt(&r).unwrap());
    assert_eq!(
        p.headers,
        [
            "Grup",
            "Satır no",
            "Satır no (atama)",
            "Grup (atama)",
            SUTUN_TABAKA,
            SUTUN_NEDEN
        ]
    );
    gidis_donus("cakisma", &r);

    // "Grup (atama)" de varsa "Grup (atama 2)".
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Grup", "Grup (atama)", "X"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..4u32 {
        ws.write_string(i + 1, 0, format!("g{i}")).unwrap();
        ws.write_string(i + 1, 1, format!("h{i}")).unwrap();
        ws.write_number(i + 1, 2, f64::from(i)).unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = yapilandirma(
        &b,
        "Sheet1",
        1,
        &[Id, Unused, Numeric],
        OndalikAyirici::Otomatik,
        MeanIndicator,
        2,
        2,
    );
    let r = calistir(&b, c);
    let p = atama_oku(&atama_sayfasi_bayt(&r).unwrap());
    assert_eq!(
        p.headers[3..],
        [SUTUN_SATIR_NO, "Grup (atama 2)", SUTUN_TABAKA, SUTUN_NEDEN]
    );
    gidis_donus("cakisma2", &r);
}
