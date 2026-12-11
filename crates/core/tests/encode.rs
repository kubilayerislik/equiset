//! `encode` testleri (sentetik veri).

use equiset_core::MissingMethod::{ExcludeRows, MeanIndicator};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Cell, ColumnSpec, CoreError, EncodedColumn, LevelMerge,
    MissingMethod, ParsedSheet, Role, Uyari, Value, encode, interpret, parse_sheet,
};
use std::path::PathBuf;

fn testdata_dizini() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn oku(ad: &str) -> Vec<u8> {
    std::fs::read(testdata_dizini().join(ad)).expect("testdata dosyası okunamadı")
}

fn yapilandirma(
    p: &ParsedSheet,
    roller: &[Role],
    missing: MissingMethod,
    n_t: u32,
    n_c: u32,
) -> AllocationConfig {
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
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        missing,
        seed: 1,
        created_at_unix_ms: 0,
    }
}

fn sayi(p: &ParsedSheet, satir: usize, sutun: usize) -> Option<f64> {
    match interpret(&p.rows[satir].cells[sutun]) {
        Value::Number { value, .. } => Some(value),
        _ => None,
    }
}

fn yas_k001(p: &ParsedSheet) -> f64 {
    sayi(p, 0, 1).unwrap()
}

fn gozlenen_yas_toplami(p: &ParsedSheet) -> f64 {
    let mut t = 0.0;
    for i in 0..p.rows.len() {
        if let Some(x) = sayi(p, i, 1) {
            t += x;
        }
    }
    t
}

#[test]
fn ornek_kucuk_kodlama() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Numeric, Categorical, Categorical, Categorical, Stratum],
        MeanIndicator,
        10,
        10,
    );
    let (m, uyarilar) = encode(&p, &c).unwrap();
    assert_eq!(m.persons.len(), 25);
    assert_eq!(m.k, 1 + 1 + 3 + 5 + 2);
    assert!(matches!(m.columns[0], EncodedColumn::Numeric { source: 1 }));
    assert_eq!(m.data[0], 0.0 + yas_k001(&p));
    assert_eq!(m.strata_columns, [5]);
    assert_eq!(m.strata_keys.len(), 25);
    assert!(uyarilar.is_empty());
}

#[test]
fn kukla_satir_toplami_birden_kucuk_esit() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Numeric, Categorical, Categorical, Categorical, Stratum],
        MeanIndicator,
        10,
        10,
    );
    let (m, _) = encode(&p, &c).unwrap();
    for v in m.variables.iter().filter(|v| v.role != Numeric) {
        let sutunlar: Vec<usize> = m
            .columns
            .iter()
            .enumerate()
            .filter(
                |(_, c)| matches!(c, EncodedColumn::Dummy { source, .. } if *source == v.source),
            )
            .map(|(j, _)| j)
            .collect();
        assert_eq!(sutunlar.len(), v.levels.len() - 1);
        let ref_dugumu = &v.levels[0];
        let mut referans_sayisi = 0;
        for (i, &satir) in m.persons.iter().enumerate() {
            let toplam: f64 = sutunlar.iter().map(|&j| m.data[i * m.k as usize + j]).sum();
            assert!(toplam == 0.0 || toplam == 1.0);
            let hucre = interpret(&p.rows[satir as usize].cells[v.source as usize]);
            let anahtar = equiset_core::level_key(&hucre).unwrap();
            assert_eq!(toplam == 0.0, &anahtar == ref_dugumu);
            if toplam == 0.0 {
                referans_sayisi += 1;
            }
        }
        assert!(referans_sayisi > 0);
    }
}

#[test]
fn ortalama_ve_gosterge() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[
            Id,
            Numeric,
            Numeric,
            Categorical,
            Categorical,
            Unused,
            Unused,
        ],
        MeanIndicator,
        10,
        10,
    );
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.persons.len(), 40);
    let yas = &m.variables[0];
    assert_eq!(yas.missing, 4);
    let ort = yas.imputed_mean.unwrap();
    assert_eq!(ort, gozlenen_yas_toplami(&p) / 36.0);
    assert!(matches!(
        m.columns[1],
        EncodedColumn::MissingIndicator { source: 1 }
    ));
    assert_eq!(m.data[4 * m.k as usize], ort);
    assert_eq!(m.data[4 * m.k as usize + 1], 1.0);
    let cins = m.variables.iter().find(|v| v.header == "Cinsiyet").unwrap();
    assert_eq!(cins.levels.last().unwrap(), "Eksik");
}

#[test]
fn eksik_satirlari_disarida_birak() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[
            Id,
            Numeric,
            Numeric,
            Categorical,
            Categorical,
            Unused,
            Unused,
        ],
        ExcludeRows,
        10,
        10,
    );
    let (m, uyarilar) = encode(&p, &c).unwrap();
    let cikan: Vec<u32> = m
        .excluded
        .iter()
        .map(|&i| p.rows[i as usize].excel_row - 1)
        .collect();
    assert_eq!(cikan, [5, 7, 13, 14, 15, 21, 25, 26, 28, 35, 39]);
    assert_eq!(m.persons.len(), 29);
    assert!(
        m.columns
            .iter()
            .all(|c| !matches!(c, EncodedColumn::MissingIndicator { .. }))
    );
    assert!(uyarilar.contains(&Uyari::EksikNedeniyleDisarida { sayi: 11 }));
}

#[test]
fn grup_buyuklugu_denetimi() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let r = [
        Id,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Unused,
        Unused,
    ];
    let e = encode(&p, &yapilandirma(&p, &r, ExcludeRows, 15, 15)).unwrap_err();
    assert!(matches!(e, CoreError::GrupBuyukluguAsimi { n: 29, .. }));
    assert_eq!(
        encode(&p, &yapilandirma(&p, &r, MeanIndicator, 1, 10))
            .unwrap_err()
            .kod(),
        "GRUP_COK_KUCUK"
    );
    // Her iki denetim de başarısız: GrupCokKucuk önce gelir.
    assert_eq!(
        encode(&p, &yapilandirma(&p, &r, MeanIndicator, 1, 100))
            .unwrap_err()
            .kod(),
        "GRUP_COK_KUCUK"
    );
}

#[test]
fn yapilandirma_uyumsuz() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let mut c = yapilandirma(
        &p,
        &[
            Id,
            Numeric,
            Categorical,
            Categorical,
            Categorical,
            Categorical,
        ],
        MeanIndicator,
        5,
        5,
    );
    c.columns[2].header = "Cinsiyet (eski)".into();
    assert_eq!(
        encode(&p, &c).unwrap_err().kod(),
        "SUTUN_YAPILANDIRMASI_UYUMSUZ"
    );
    c.columns.pop();
    assert_eq!(
        encode(&p, &c).unwrap_err().kod(),
        "SUTUN_YAPILANDIRMASI_UYUMSUZ"
    );
}

#[test]
fn birden_fazla_kimlik() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Id, Categorical, Categorical, Categorical, Categorical],
        MeanIndicator,
        5,
        5,
    );
    assert_eq!(encode(&p, &c).unwrap_err().kod(), "BIRDEN_FAZLA_KIMLIK");
}

#[test]
fn grup_etiketleri_denetimi() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let r = [
        Id,
        Numeric,
        Categorical,
        Categorical,
        Categorical,
        Categorical,
    ];
    let mut c = yapilandirma(&p, &r, MeanIndicator, 5, 5);
    c.group_labels = ("A".into(), "A".into());
    assert_eq!(encode(&p, &c).unwrap_err().kod(), "GECERSIZ_YAPILANDIRMA");
    c.group_labels = ("".into(), "B".into());
    assert_eq!(encode(&p, &c).unwrap_err().kod(), "GECERSIZ_YAPILANDIRMA");
}

#[test]
fn sayi_olmayan_metin_eksik_ve_uyari() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Numeric, Numeric, Categorical, Categorical, Categorical],
        MeanIndicator,
        5,
        5,
    );
    let (m, uyarilar) = encode(&p, &c).unwrap();
    assert!(uyarilar.iter().any(|u| matches!(u, Uyari::SayiOlmayanDeger { sutun, satirlar } if sutun == "Cinsiyet" && satirlar.len() == 25)));
    assert_eq!(m.variables[1].missing, 25);
    assert_eq!(m.variables[1].imputed_mean, Some(0.0));
    assert!(m.data.iter().all(|x| x.is_finite()));
}

#[test]
fn birlestirme_uygulanir() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let mut c = yapilandirma(
        &p,
        &[Id, Unused, Unused, Unused, Categorical, Unused, Unused],
        MeanIndicator,
        10,
        10,
    );
    c.columns[4].merges = vec![LevelMerge {
        from: vec!["Merkez".into(), "Ada".into()],
        to: "Diğer".into(),
    }];
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.variables[0].levels.last().unwrap(), "Diğer");
    assert_eq!(m.k, 4);
}

fn anahtarlari_dogrula(p: &ParsedSheet, m: &equiset_core::EncodedMatrix, kaynak: u32) {
    let v = m.variables.iter().find(|v| v.source == kaynak).unwrap();
    let pos = m.strata_columns.iter().position(|&c| c == kaynak).unwrap();
    assert_eq!(m.strata_keys.len(), m.persons.len());
    for (i, &satir) in m.persons.iter().enumerate() {
        let hucre = interpret(&p.rows[satir as usize].cells[kaynak as usize]);
        let anahtar = equiset_core::level_key(&hucre).unwrap();
        let beklenen = v.levels.iter().position(|l| *l == anahtar).unwrap() as u32;
        assert_eq!(m.strata_keys[i][pos], beklenen);
    }
}

#[test]
fn tabaka_anahtarlari_dizin_ve_sira() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Numeric, Categorical, Categorical, Categorical, Stratum],
        MeanIndicator,
        10,
        10,
    );
    let (m, _) = encode(&p, &c).unwrap();
    anahtarlari_dogrula(&p, &m, 5);

    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Numeric, Unused, Unused, Stratum, Unused, Unused],
        ExcludeRows,
        10,
        10,
    );
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.persons.len(), 36);
    assert!(m.persons.windows(2).all(|w| w[0] < w[1]));
    anahtarlari_dogrula(&p, &m, 4);
}

#[test]
fn duzeyler_yalniz_uygun_kisilerden() {
    use equiset_core::ParsedRow;
    let satir = |n: u32, x: Option<f64>, g: &str| ParsedRow {
        excel_row: n,
        cells: vec![
            Cell::String(format!("K{n}")),
            x.map_or(Cell::Empty, Cell::Float),
            Cell::String(g.into()),
        ],
    };
    let p = ParsedSheet {
        headers: vec!["Kimlik".into(), "X".into(), "G".into()],
        rows: vec![
            satir(2, None, "Z"),
            satir(3, Some(1.0), "a"),
            satir(4, Some(2.0), "a"),
            satir(5, Some(3.0), "b"),
            satir(6, Some(4.0), "b"),
            satir(7, Some(5.0), "a"),
        ],
        warnings: vec![],
    };
    let c = yapilandirma(&p, &[Id, Numeric, Categorical], ExcludeRows, 2, 2);
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.excluded, [0]);
    let g = m.variables.iter().find(|v| v.header == "G").unwrap();
    assert!(!g.levels.iter().any(|l| l == "Z"));
    assert_eq!(g.levels, ["a", "b"]);
    assert!(
        m.columns
            .iter()
            .all(|c| !matches!(c, EncodedColumn::Dummy { level, .. } if level == "Z"))
    );
    assert_eq!(m.k, 2);
}

fn kategorik_sayfa(satirlar: &[(Option<f64>, &str)]) -> ParsedSheet {
    use equiset_core::ParsedRow;
    ParsedSheet {
        headers: vec!["Kimlik".into(), "X".into(), "G".into()],
        rows: satirlar
            .iter()
            .enumerate()
            .map(|(i, (x, g))| ParsedRow {
                excel_row: i as u32 + 2,
                cells: vec![
                    Cell::String(format!("K{i}")),
                    x.map_or(Cell::Empty, Cell::Float),
                    Cell::String((*g).into()),
                ],
            })
            .collect(),
        warnings: vec![],
    }
}

#[test]
fn birlestirme_dislanan_satirdaki_nadir_duzey() {
    let p = kategorik_sayfa(&[
        (None, "Ada"),
        (Some(1.0), "Merkez"),
        (Some(2.0), "Merkez"),
        (Some(3.0), "Kuzey"),
        (Some(4.0), "Kuzey"),
        (Some(5.0), "Kuzey"),
    ]);
    let mut c = yapilandirma(&p, &[Id, Numeric, Categorical], ExcludeRows, 2, 2);
    c.columns[2].merges = vec![LevelMerge {
        from: vec!["Ada".into(), "Merkez".into()],
        to: "Diğer".into(),
    }];
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.excluded, [0]);
    let g = m.variables.iter().find(|v| v.header == "G").unwrap();
    assert_eq!(g.levels, ["Kuzey", "Diğer"]);
    assert!(!g.levels.iter().any(|l| l == "Ada"));

    // Hiçbir satırda olmayan değer yine hatadır.
    c.columns[2].merges = vec![LevelMerge {
        from: vec!["Yok".into()],
        to: "Diğer".into(),
    }];
    assert!(matches!(
        encode(&p, &c),
        Err(CoreError::GecersizYapilandirma(_))
    ));
}

#[test]
fn eksik_tabaka_degeri_eksik_duzeyine_gider() {
    let p = kategorik_sayfa(&[
        (Some(1.0), "a"),
        (Some(2.0), "b"),
        (Some(3.0), ""),
        (Some(4.0), "a"),
        (Some(5.0), "b"),
    ]);
    let c = yapilandirma(&p, &[Id, Numeric, Stratum], MeanIndicator, 2, 2);
    let (m, _) = encode(&p, &c).unwrap();
    let v = m.variables.iter().find(|v| v.header == "G").unwrap();
    let eksik = v.levels.iter().position(|l| l == "Eksik").unwrap() as u32;
    assert_eq!(m.strata_keys[2], [eksik]);
}

// ---- Sütun başına ondalık ayırıcı ----

mod ondalik {
    use super::*;
    use equiset_core::{OndalikAyirici, ParsedRow};

    fn s(t: &str) -> Cell {
        Cell::String(t.into())
    }

    /// Kimlik + tek denge sütunu ("Maaş") içeren sentetik sayfa.
    fn sayfa(hucreler: Vec<Cell>) -> ParsedSheet {
        ParsedSheet {
            headers: vec!["Kimlik".into(), "Maaş".into()],
            rows: hucreler
                .into_iter()
                .enumerate()
                .map(|(i, c)| ParsedRow {
                    excel_row: i as u32 + 2,
                    cells: vec![Cell::String(format!("P{i:03}")), c],
                })
                .collect(),
            warnings: vec![],
        }
    }

    fn yap(
        p: &ParsedSheet,
        rol: Role,
        ayirici: OndalikAyirici,
        missing: MissingMethod,
    ) -> AllocationConfig {
        let mut c = yapilandirma(p, &[Id, rol], missing, 2, 2);
        c.columns[1].ondalik_ayirici = ayirici;
        c
    }

    fn sayisal_sutun(m: &equiset_core::EncodedMatrix) -> Vec<f64> {
        (0..m.persons.len())
            .map(|i| m.data[i * m.k as usize])
            .collect()
    }

    fn maas_sayfasi() -> ParsedSheet {
        sayfa(vec![
            Cell::Float(12500.0),
            s("12.500"),
            s("15.750,50"),
            s("9.800"),
            Cell::Empty,
            s("bilinmiyor"),
        ])
    }

    #[test]
    fn maas_senaryosu_otomatik() {
        let p = maas_sayfasi();
        let c = yap(&p, Numeric, OndalikAyirici::Otomatik, MeanIndicator);
        let (m, w) = encode(&p, &c).unwrap();
        let v = sayisal_sutun(&m);
        assert_eq!(&v[..4], &[12500.0, 12500.0, 15750.5, 9800.0]);
        // Boş ve "bilinmiyor" eksik: ortalama ile doldurulur, gösterge 1.
        let ort = (12500.0 + 12500.0 + 15750.5 + 9800.0) / 4.0;
        assert_eq!(v[4], ort);
        assert_eq!(v[5], ort);
        assert_eq!(m.variables[0].missing, 2);
        assert!(w.iter().any(|u| matches!(
            u,
            Uyari::SayiOlmayanDeger { satirlar, .. } if satirlar == &vec![7]
        )));
    }

    #[test]
    fn yalniz_belirsiz_maaslar() {
        let p = sayfa(vec![
            s("12.500"),
            s("9.800"),
            Cell::Float(11000.0),
            Cell::Float(10000.0),
        ]);
        let c = yap(&p, Numeric, OndalikAyirici::Otomatik, MeanIndicator);
        match encode(&p, &c) {
            Err(e @ CoreError::OndalikAyiriciBelirsiz { .. }) => {
                assert_eq!(e.kod(), "ONDALIK_AYIRICI_BELIRSIZ");
                assert_eq!(e.ayrinti(), "sütun: Maaş; örnekler: 12.500, 9.800");
            }
            diger => panic!("{diger:?}"),
        }
        let c = yap(&p, Numeric, OndalikAyirici::Virgul, MeanIndicator);
        let (m, _) = encode(&p, &c).unwrap();
        assert_eq!(sayisal_sutun(&m), [12500.0, 9800.0, 11000.0, 10000.0]);
        let c = yap(&p, Numeric, OndalikAyirici::Nokta, MeanIndicator);
        let (m, _) = encode(&p, &c).unwrap();
        assert_eq!(sayisal_sutun(&m), [12.5, 9.8, 11000.0, 10000.0]);
    }

    #[test]
    fn celiski_ve_nokta_secimi() {
        let p = sayfa(vec![
            s("12.5"),
            s("3,5"),
            Cell::Float(1.0),
            Cell::Float(2.0),
        ]);
        let c = yap(&p, Numeric, OndalikAyirici::Otomatik, MeanIndicator);
        match encode(&p, &c) {
            Err(e @ CoreError::OndalikAyiriciCeliski { .. }) => {
                assert_eq!(e.kod(), "ONDALIK_AYIRICI_CELISKI");
            }
            diger => panic!("{diger:?}"),
        }
        let c = yap(&p, Numeric, OndalikAyirici::Nokta, MeanIndicator);
        let (m, w) = encode(&p, &c).unwrap();
        assert_eq!(m.variables[0].missing, 1);
        let v = sayisal_sutun(&m);
        assert_eq!(&v[..1], &[12.5]);
        assert!(w.iter().any(|u| matches!(
            u,
            Uyari::SayiOlmayanDeger { satirlar, .. } if satirlar == &vec![3]
        )));
    }

    #[test]
    fn kategorik_ve_tabaka_belirsizde_hata_vermez() {
        let p = sayfa(vec![s("1.100"), s("1.100"), s("2.200"), s("2.200")]);
        for rol in [Categorical, Stratum] {
            let c = yap(&p, rol, OndalikAyirici::Otomatik, MeanIndicator);
            let (m, _) = encode(&p, &c).unwrap();
            assert_eq!(m.variables[0].levels, ["1.100", "2.200"], "{rol:?}");
        }
        // Çelişki de kategorikte hata vermez.
        let p = sayfa(vec![s("12.5"), s("3,5"), s("12.5"), s("3,5")]);
        let c = yap(&p, Categorical, OndalikAyirici::Otomatik, MeanIndicator);
        assert!(encode(&p, &c).is_ok());
    }

    #[test]
    fn ayirici_dogrulamasi_grup_etiketlerinden_sonra() {
        let p = sayfa(vec![s("12.500"), s("9.800"), s("1.000"), s("2.000")]);
        let mut c = yap(&p, Numeric, OndalikAyirici::Otomatik, MeanIndicator);
        c.group_labels = ("A".into(), "A".into());
        assert!(matches!(
            encode(&p, &c),
            Err(CoreError::GecersizYapilandirma(_))
        ));
    }

    #[test]
    fn ayirici_dogrulamasi_disarida_birakmadan_once() {
        // Belirsiz metin yalnızca dışarıda bırakılacak satırda olsa da hata verir.
        let p = ParsedSheet {
            headers: vec!["Kimlik".into(), "A".into(), "B".into()],
            rows: (0..5)
                .map(|i| ParsedRow {
                    excel_row: i + 2,
                    cells: vec![
                        s(&format!("P{i}")),
                        if i == 0 {
                            Cell::Empty
                        } else {
                            Cell::Float(i as f64)
                        },
                        if i == 0 {
                            s("1.100")
                        } else {
                            Cell::Float(i as f64)
                        },
                    ],
                })
                .collect(),
            warnings: vec![],
        };
        let c = yapilandirma(&p, &[Id, Numeric, Numeric], ExcludeRows, 2, 2);
        assert!(matches!(
            encode(&p, &c),
            Err(CoreError::OndalikAyiriciBelirsiz { ref sutun, .. }) if sutun == "B"
        ));
    }
}

#[test]
fn satir_numaralari_eksik_veri() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[
            Id,
            Numeric,
            Numeric,
            Categorical,
            Categorical,
            Unused,
            Unused,
        ],
        ExcludeRows,
        10,
        10,
    );
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.excluded_rows, [6, 8, 14, 15, 16, 22, 26, 27, 29, 36, 40]);
    assert_eq!(m.person_rows.len(), 29);
    assert!(m.person_rows.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn satir_numaralari_ornek_kucuk() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(
        &p,
        &[Id, Numeric, Categorical, Categorical, Categorical, Stratum],
        MeanIndicator,
        10,
        10,
    );
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.person_rows, (2..=26).collect::<Vec<u32>>());
    assert!(m.excluded_rows.is_empty());
}

#[test]
fn esit_sikliktaki_duzeyler_ilk_gorunus_sirasiyla() {
    let sayfa = |gs: &[&str]| {
        let satirlar: Vec<(Option<f64>, &str)> = gs
            .iter()
            .enumerate()
            .map(|(i, g)| (Some(i as f64), *g))
            .collect();
        kategorik_sayfa(&satirlar)
    };
    let roller = [Id, Numeric, Stratum];
    let ileri = [
        "ırmak", "Işık", "İzmir", "ılık", "Işık", "ırmak", "İzmir", "ılık",
    ];
    let p = sayfa(&ileri);
    let c = yapilandirma(&p, &roller, MeanIndicator, 2, 2);
    let (m, _) = encode(&p, &c).unwrap();
    let tabaka = m.variables.iter().find(|v| v.role == Stratum).unwrap();
    assert_eq!(tabaka.levels, ["ırmak", "Işık", "İzmir", "ılık"]);
    let anahtarlar: Vec<u32> = m.strata_keys.iter().map(|k| k[0]).collect();
    assert_eq!(anahtarlar, [0, 1, 2, 3, 1, 0, 2, 3]);

    let mut ters = ileri;
    ters.reverse();
    let p = sayfa(&ters);
    let c = yapilandirma(&p, &roller, MeanIndicator, 2, 2);
    let (m, _) = encode(&p, &c).unwrap();
    let tabaka = m.variables.iter().find(|v| v.role == Stratum).unwrap();
    assert_eq!(tabaka.levels, ["ılık", "İzmir", "ırmak", "Işık"]);
}

/// Kimlik + tek kategorik sütun; `duzey` farklı düzey, `n` satır.
fn cok_duzeyli(duzey: usize, n: usize) -> (ParsedSheet, AllocationConfig) {
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "Sınıf").unwrap();
    for i in 0..n {
        ws.write_string(i as u32 + 1, 0, format!("K{i}")).unwrap();
        ws.write_string(i as u32 + 1, 1, format!("D{}", i % duzey))
            .unwrap();
    }
    let bayt = wb.save_to_buffer().unwrap();
    let p = parse_sheet(&bayt, "Sheet1", 1).unwrap();
    let c = yapilandirma(&p, &[Id, Categorical], MeanIndicator, 5, 5);
    (p, c)
}

#[test]
fn k_siniri_encode_icinde_denetlenir() {
    let (p, c) = cok_duzeyli(300, 600);
    let e = encode(&p, &c).unwrap_err();
    assert_eq!(e.kod(), "DEGISKEN_SAYISI_COK_FAZLA");
    assert!(matches!(
        e,
        CoreError::DegiskenSayisiCokFazla { k: 299, sinir: 200 }
    ));
    // K = 200 sınırda geçer.
    let (p, c) = cok_duzeyli(201, 402);
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.k, 200);
}

#[test]
fn hucre_siniri_encode_icinde_denetlenir() {
    // K = 200, N·K > 10 milyon için N > 50 000 gerekir; 50 001 satır.
    let (p, c) = cok_duzeyli(201, 50_001);
    let e = encode(&p, &c).unwrap_err();
    assert_eq!(e.kod(), "MATRIS_COK_BUYUK");
}

#[test]
fn uyumsuz_sutun_ayrintisi_bir_tabanli() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let mut c = yapilandirma(
        &p,
        &[
            Id,
            Numeric,
            Categorical,
            Categorical,
            Categorical,
            Categorical,
        ],
        MeanIndicator,
        5,
        5,
    );
    c.columns[2].header = "Cinsiyet (eski)".into();
    match encode(&p, &c).unwrap_err() {
        CoreError::SutunYapilandirmasiUyumsuz { ayrinti } => assert_eq!(
            ayrinti,
            "3. sütun: yapılandırmada \"Cinsiyet (eski)\", dosyada \"Cinsiyet\""
        ),
        e => panic!("beklenmeyen hata: {e:?}"),
    }
}
