//! `kalan_kisi`: canlı kişi sayısı, `encode` ile aynı kural (sentetik veri).

mod senaryolar;

use equiset_core::MissingMethod::{ExcludeRows, MeanIndicator};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::{
    Cell, ColumnSpec, CoreError, OndalikAyirici, ParsedRow, ParsedSheet, Role, encode, kalan_kisi,
    parse_sheet,
};

fn sutunlar(basliklar: &[String], roller: &[Role]) -> Vec<ColumnSpec> {
    basliklar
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
        .collect()
}

fn metin(s: &str) -> Cell {
    Cell::String(s.into())
}

/// Kimlik + tek veri sütunu.
fn sayfa(degerler: Vec<Cell>) -> ParsedSheet {
    ParsedSheet {
        headers: vec!["Kimlik".into(), "Değer".into()],
        rows: degerler
            .into_iter()
            .enumerate()
            .map(|(i, c)| ParsedRow {
                excel_row: i as u32 + 2,
                cells: vec![Cell::Float(i as f64), c],
            })
            .collect(),
        warnings: vec![],
    }
}

fn eksik_veri() -> (ParsedSheet, Vec<Role>) {
    let bayt = senaryolar::testdata("eksik-veri.xlsx");
    let p = parse_sheet(&bayt, "Sheet1", 1).unwrap();
    (
        p,
        vec![Id, Numeric, Numeric, Categorical, Unused, Unused, Unused],
    )
}

#[test]
fn ortalama_yonteminde_herkes() {
    let (p, roller) = eksik_veri();
    let k = kalan_kisi(&p, &sutunlar(&p.headers, &roller), MeanIndicator).unwrap();
    assert_eq!(k.kalan as usize, p.rows.len());
    assert_eq!(k.eksik_nedeniyle, 0);
}

#[test]
fn disarida_encode_ile_ayni() {
    let mut toplam_disarida = 0;
    let mut sayfalar: Vec<(String, ParsedSheet, equiset_core::AllocationConfig)> = Vec::new();
    for s in senaryolar::tumu() {
        let mut c = s.sonuc.config.clone();
        c.missing = ExcludeRows;
        // Grup büyüklüğü kişi seçimini etkilemez; dışarıda kalanlardan sonra da sığsın.
        (c.n_t, c.n_c) = (2, 2);
        sayfalar.push((s.ad.to_string(), s.sonuc.sayfa.clone(), c));
    }
    let (p, roller) = eksik_veri();
    let mut c = senaryolar::yapilandirma(
        &senaryolar::testdata("eksik-veri.xlsx"),
        "Sheet1",
        &roller,
        8,
        8,
        1,
    );
    c.missing = ExcludeRows;
    sayfalar.push(("eksik_veri".into(), p, c));

    for (ad, sayfa, c) in &sayfalar {
        let (m, uyarilar) = encode(sayfa, c).unwrap_or_else(|e| panic!("{ad}: {e:?}"));
        let beklenen_disarida = uyarilar
            .iter()
            .find_map(|u| match u {
                equiset_core::Uyari::EksikNedeniyleDisarida { sayi } => Some(*sayi),
                _ => None,
            })
            .unwrap_or(0);
        let k = kalan_kisi(sayfa, &c.columns, ExcludeRows).unwrap();
        assert_eq!(k.kalan as usize, m.persons.len(), "{ad}");
        assert_eq!(k.eksik_nedeniyle, beklenen_disarida, "{ad}");
        toplam_disarida += k.eksik_nedeniyle;
    }
    assert!(toplam_disarida > 0, "hiçbir senaryoda dışarıda kalan yok");
}

#[test]
fn kapali_sutun_sayilmaz() {
    let p = sayfa(vec![
        Cell::Float(1.0),
        Cell::Empty,
        Cell::Float(3.0),
        Cell::Float(4.0),
    ]);
    let mut kol = sutunlar(&p.headers, &[Id, Numeric]);
    let k = kalan_kisi(&p, &kol, ExcludeRows).unwrap();
    assert_eq!((k.kalan, k.eksik_nedeniyle), (3, 1));
    kol[1].role = Unused;
    let k = kalan_kisi(&p, &kol, ExcludeRows).unwrap();
    assert_eq!((k.kalan, k.eksik_nedeniyle), (4, 0));
}

#[test]
fn rol_yorumu_degistirir() {
    let p = sayfa(vec![
        Cell::Float(1.0),
        metin("bilinmiyor"),
        Cell::Float(3.0),
        Cell::Float(4.0),
    ]);
    let mut kol = sutunlar(&p.headers, &[Id, Numeric]);
    let k = kalan_kisi(&p, &kol, ExcludeRows).unwrap();
    assert_eq!((k.kalan, k.eksik_nedeniyle), (3, 1));
    kol[1].role = Categorical;
    let k = kalan_kisi(&p, &kol, ExcludeRows).unwrap();
    assert_eq!((k.kalan, k.eksik_nedeniyle), (4, 0));
}

#[test]
fn belirsiz_ayirici_hatasi() {
    let p = sayfa(vec![
        metin("12.500"),
        metin("9.800"),
        Cell::Float(11000.0),
        Cell::Float(10000.0),
    ]);
    let mut kol = sutunlar(&p.headers, &[Id, Numeric]);
    match kalan_kisi(&p, &kol, ExcludeRows) {
        Err(e @ CoreError::OndalikAyiriciBelirsiz { .. }) => {
            assert_eq!(e.kod(), "ONDALIK_AYIRICI_BELIRSIZ")
        }
        diger => panic!("{diger:?}"),
    }
    kol[1].ondalik_ayirici = OndalikAyirici::Nokta;
    assert_eq!(kalan_kisi(&p, &kol, ExcludeRows).unwrap().kalan, 4);
}

#[test]
fn secilen_ayirici_ile_sayar() {
    let p = sayfa(vec![
        metin("12.500"),
        metin("9.800"),
        Cell::Empty,
        Cell::Float(10000.0),
    ]);
    let mut kol = sutunlar(&p.headers, &[Id, Numeric]);
    kol[1].ondalik_ayirici = OndalikAyirici::Nokta;
    let k = kalan_kisi(&p, &kol, ExcludeRows).unwrap();
    assert_eq!((k.kalan, k.eksik_nedeniyle), (3, 1));
}

#[test]
fn baslik_uyusmazligi_ve_birden_fazla_kimlik() {
    let p = sayfa(vec![Cell::Float(1.0), Cell::Float(2.0)]);
    let mut kol = sutunlar(&p.headers, &[Id, Numeric]);
    kol[1].header = "Başka".into();
    assert!(matches!(
        kalan_kisi(&p, &kol, ExcludeRows),
        Err(CoreError::SutunYapilandirmasiUyumsuz { .. })
    ));
    kol[1].header = "Değer".into();
    kol.pop();
    assert!(matches!(
        kalan_kisi(&p, &kol, ExcludeRows),
        Err(CoreError::SutunYapilandirmasiUyumsuz { .. })
    ));
    let kol = sutunlar(&p.headers, &[Id, Id]);
    assert!(matches!(
        kalan_kisi(&p, &kol, ExcludeRows),
        Err(CoreError::BirdenFazlaKimlik { .. })
    ));
}
