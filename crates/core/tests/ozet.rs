//! Girdi ve veri özetleri (sentetik veri).

use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Allocator, Cell, ColumnSpec, MissingMethod, ParsedRow,
    ParsedSheet, Role, girdi_ozeti, parse_sheet, veri_ozetleri,
};
use sha2::{Digest, Sha256};

fn sha(metin: &str) -> String {
    Sha256::digest(metin.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sayfa(basliklar: &[&str], sutunlar: Vec<Vec<Cell>>) -> ParsedSheet {
    let n = sutunlar[0].len();
    ParsedSheet {
        headers: basliklar.iter().map(|s| s.to_string()).collect(),
        rows: (0..n)
            .map(|i| ParsedRow {
                excel_row: i as u32 + 2,
                cells: sutunlar.iter().map(|c| c[i].clone()).collect(),
            })
            .collect(),
        warnings: vec![],
    }
}

fn cfg(basliklar: &[&str], roller: &[Role]) -> AllocationConfig {
    AllocationConfig {
        input_name: "t.xlsx".into(),
        sheet: "S".into(),
        header_row: 1,
        columns: basliklar
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                index: i as u32,
                header: h.to_string(),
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

fn iki_satir() -> Vec<Vec<Cell>> {
    vec![
        vec![Cell::Float(1.5), Cell::Empty],
        vec![Cell::String("a".into()), Cell::String("012".into())],
    ]
}

#[test]
fn girdi_ozeti_bilinen() {
    assert_eq!(
        girdi_ozeti(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn veri_ozeti_kurali_metin() {
    let b = ["Sayi", "Kat"];
    let o = veri_ozetleri(&sayfa(&b, iki_satir()), &cfg(&b, &[Numeric, Categorical])).unwrap();
    let h1 = sha("N:3ff8000000000000:0\nM");
    let h2 = sha("T:1:a\nN:4028000000000000:1");
    assert_eq!(o.sutunlar.len(), 2);
    assert_eq!(o.sutunlar[0].sha256, h1);
    assert_eq!(o.sutunlar[0].index, 0);
    assert_eq!(o.sutunlar[0].baslik, "Sayi");
    assert_eq!(o.sutunlar[1].sha256, h2);
    assert_eq!(o.toplam, sha(&format!("{h1}\n{h2}")));
}

#[test]
fn ozet_degismez_ve_sutun_sirasina_duyarli() {
    let b = ["Sayi", "Kat"];
    let c = cfg(&b, &[Categorical, Categorical]);
    let s = sayfa(&b, iki_satir());
    assert_eq!(
        veri_ozetleri(&s, &c).unwrap(),
        veri_ozetleri(&s, &c).unwrap()
    );
    let b2 = ["Kat", "Sayi"];
    let mut ters = iki_satir();
    ters.reverse();
    let c2 = cfg(&b2, &[Categorical, Categorical]);
    let o1 = veri_ozetleri(&s, &c).unwrap();
    let o2 = veri_ozetleri(&sayfa(&b2, ters), &c2).unwrap();
    assert_eq!(o1.sutunlar[0].sha256, o2.sutunlar[1].sha256);
    assert_eq!(o1.sutunlar[1].sha256, o2.sutunlar[0].sha256);
    assert_ne!(o1.toplam, o2.toplam);
}

#[test]
fn kullanilmayan_sutun_ozete_girmez() {
    let b = ["Sayi", "Kat"];
    let o = veri_ozetleri(&sayfa(&b, iki_satir()), &cfg(&b, &[Numeric, Unused])).unwrap();
    assert_eq!(o.sutunlar.len(), 1);
    assert_eq!(o.sutunlar[0].baslik, "Sayi");
    assert_eq!(o.toplam, sha(&o.sutunlar[0].sha256));
}

#[test]
fn allocation_result_alanlari() {
    let bayt = std::fs::read(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/ornek-kucuk.xlsx"),
    )
    .unwrap();
    let p = parse_sheet(&bayt, "Katılımcılar", 1).unwrap();
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = cfg(&[], &[]);
    c.sheet = "Katılımcılar".into();
    c.columns = p
        .headers
        .iter()
        .zip(roller)
        .enumerate()
        .map(|(i, (h, r))| ColumnSpec {
            index: i as u32,
            header: h.clone(),
            role: r,
            merges: vec![],
            ondalik_ayirici: Default::default(),
        })
        .collect();
    c.n_t = 10;
    c.n_c = 10;
    let mut a = Allocator::new(&bayt, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let s = a.finish().unwrap();
    assert_eq!(s.girdi_sha256, girdi_ozeti(&bayt));
    assert_eq!(s.sayfa.rows.len(), 25);
    assert_eq!(s.veri_ozetleri.sutunlar.len(), 3);
}

fn tek_sutun(hucreler: Vec<Cell>) -> String {
    let b = ["X"];
    veri_ozetleri(&sayfa(&b, vec![hucreler]), &cfg(&b, &[Categorical]))
        .unwrap()
        .sutunlar[0]
        .sha256
        .clone()
}

#[test]
fn metin_icinde_satir_sonu_carpismaz() {
    let a = tek_sutun(vec![Cell::String("a\nT:b".into())]);
    let b = tek_sutun(vec![Cell::String("a".into()), Cell::String("b".into())]);
    assert_ne!(a, b);
    assert_eq!(a, sha("T:5:a\nT:b"));
}

#[test]
fn bool_tarih_ve_float_satirlari_sabit() {
    assert_eq!(tek_sutun(vec![Cell::Bool(true)]), sha("B:1"));
    assert_eq!(tek_sutun(vec![Cell::Bool(false)]), sha("B:0"));
    assert_eq!(
        tek_sutun(vec![Cell::DateTime(44197.0)]),
        sha("D:40e594a000000000")
    );
    assert_eq!(
        tek_sutun(vec![Cell::Float(1.5)]),
        sha("N:3ff8000000000000:0")
    );
}
