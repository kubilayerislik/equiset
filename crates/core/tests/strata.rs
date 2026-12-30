//! `tabakalari_kur` testleri (sentetik veri).

mod ortak;

use equiset_core::Role::{Id, Numeric, Stratum, Unused};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Cell, Dil, Duzey, EncodedMatrix, MissingMethod,
    ParsedRow, ParsedSheet, Role, StrataPlan, TabakaEtiketi, Uyari, VariableEncoding, encode,
    parse_sheet, tabakalari_kur,
};
use ortak::{kimlik, sutunlar};
use proptest::prelude::*;
use std::path::PathBuf;

fn oku(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

fn yapilandirma(p: &ParsedSheet, roller: &[Role], n_t: u32, n_c: u32) -> AllocationConfig {
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: "Sheet1".into(),
        header_row: 1,
        kimlik_sutunu: kimlik(roller),
        columns: sutunlar(&p.headers, roller),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

/// tabakali-600: Kimlik, Yaş, Puan, Gelir, Cinsiyet, Öğrenim düzeyi, İl, Şube.
fn il_tabaka_rolleri() -> Vec<Role> {
    vec![
        Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
    ]
}

fn plan(
    dosya: &str,
    roller: Vec<Role>,
    n_t: u32,
    n_c: u32,
    tohum: u64,
) -> (StrataPlan, Vec<Uyari>) {
    let p = parse_sheet(&oku(dosya), "Sheet1", 1).unwrap();
    let c = yapilandirma(&p, &roller, n_t, n_c);
    let (m, _) = encode(&p, &c).unwrap();
    tabakalari_kur(&m, n_t, n_c, tohum).unwrap()
}

/// Her anahtar bir kişidir; `duzeyler[j]` j. tabaka sütununun düzey metinleridir.
fn matris(anahtarlar: &[&[u32]], duzeyler: &[&[&str]]) -> EncodedMatrix {
    let n = anahtarlar.len();
    EncodedMatrix {
        persons: (0..n as u32).collect(),
        excluded: vec![],
        person_rows: (0..n as u32).map(|i| i + 2).collect(),
        excluded_rows: vec![],
        k: 0,
        data: vec![],
        columns: vec![],
        variables: duzeyler
            .iter()
            .enumerate()
            .map(|(j, d)| VariableEncoding {
                source: j as u32,
                header: format!("T{j}"),
                role: Stratum,
                levels: d.iter().map(|s| (*s).into()).collect(),
                imputed_mean: None,
                missing: 0,
            })
            .collect(),
        strata_columns: (0..duzeyler.len() as u32).collect(),
        strata_keys: anahtarlar.iter().map(|a| a.to_vec()).collect(),
    }
}

/// Tek sütunlu tabaka; `boyutlar[s]` kişi s düzeyindedir (düzey sırasıyla, bitişik).
fn matris_boyutlardan(boyutlar: &[u32]) -> EncodedMatrix {
    let mut anahtarlar: Vec<Vec<u32>> = vec![];
    for (s, &b) in boyutlar.iter().enumerate() {
        for _ in 0..b {
            anahtarlar.push(vec![s as u32]);
        }
    }
    let adlar: Vec<Duzey> = (0..boyutlar.len())
        .map(|s| Duzey::Deger(format!("S{s}")))
        .collect();
    let mut m = matris(&[], &[]);
    let n = anahtarlar.len();
    m.persons = (0..n as u32).collect();
    m.person_rows = (0..n as u32).map(|i| i + 2).collect();
    m.variables = vec![VariableEncoding {
        source: 0,
        header: "T0".into(),
        role: Stratum,
        levels: adlar,
        imputed_mean: None,
        missing: 0,
    }];
    m.strata_columns = vec![0];
    m.strata_keys = anahtarlar;
    m
}

fn kur(m: &EncodedMatrix, n_t: u32, n_c: u32, tohum: u64) -> (StrataPlan, Vec<Uyari>) {
    tabakalari_kur(m, n_t, n_c, tohum).unwrap()
}

/// Etiketin Türkçe metni (v0.3.1'de dosyaya yazılan).
fn tr(e: &TabakaEtiketi) -> String {
    e.goster(Dil::Tr)
}

#[test]
fn tabakali_600_il_dagilimi_ve_birlesme() {
    // tabakali-600: İl tabaka; n_t = n_c = 50 (m = 100 < N = 600)
    let (p, u) = plan("tabakali-600.xlsx", il_tabaka_rolleri(), 50, 50, 7);
    let n: Vec<(String, u32)> = p.tabakalar.iter().map(|t| (tr(&t.etiket), t.n_s)).collect();
    // Trabzon (6·50 < 600) küçük; "Az kişili seçenekler" (6) yine küçük → en küçük normal (Bursa, 24) ile birleşir
    assert_eq!(
        n,
        [
            ("Ankara".to_string(), 240),
            ("İstanbul".to_string(), 210),
            ("İzmir".to_string(), 120),
            ("Az kişili seçenekler + Bursa".to_string(), 30)
        ]
    );
    assert!(p.etkin);
    assert_eq!(p.tabakalar.iter().map(|t| t.n_t).sum::<u32>(), 50);
    assert!(
        u.iter()
            .any(|x| matches!(x, Uyari::TabakaBirlestirildi { .. }))
    );
    assert_eq!(p.birlesmeler.len(), u.len());
    let b = &p.birlesmeler[0];
    assert_eq!(tr(&b.hedef_etiket), "Az kişili seçenekler + Bursa");
    assert_eq!(
        b.hedef_etiket,
        TabakaEtiketi::KucukArti(vec!["Bursa".into()])
    );
    assert_eq!(
        b.kaynak_etiketler,
        [
            TabakaEtiketi::Degerler(vec!["Trabzon".into()]),
            TabakaEtiketi::Degerler(vec!["Bursa".into()])
        ]
    );
    // Kimlik etiketten bağımsız: özgün düzey dizini demetleri ve son plandaki sıra.
    assert_eq!(b.kaynak, [vec![4u32], vec![3u32]]);
    assert_eq!(b.hedef, 3);
    assert_eq!(p.tabakalar[b.hedef as usize].etiket, b.hedef_etiket);
}

#[test]
fn n_dort_ornekleri() {
    // A(2), B(2), n_t = n_c = 2: küçük yok, m = N, her tabakada 1+1
    let m = matris(&[&[0], &[0], &[1], &[1]], &[&["A", "B"]]);
    let (p, u) = kur(&m, 2, 2, 1);
    assert!(p.etkin);
    assert!(u.is_empty() && p.birlesmeler.is_empty());
    let d: Vec<(u32, u32, u32, u32)> = p
        .tabakalar
        .iter()
        .map(|t| (t.n_s, t.m_s, t.n_t, t.n_c))
        .collect();
    assert_eq!(d, [(2, 2, 1, 1), (2, 2, 1, 1)]);
    assert_eq!(p.tabakalar[0].uyeler, [0, 1]);
    assert_eq!(p.tabakalar[1].uyeler, [2, 3]);

    // A(3), B(1), n_t = n_c = 2: B küçük → Az kişili seçenekler (1) küçük → A ile birleşir → tek tabaka
    let m = matris(&[&[0], &[0], &[0], &[1]], &[&["A", "B"]]);
    let (p, u) = kur(&m, 2, 2, 1);
    assert!(!p.etkin);
    assert_eq!(p.tabakalar.len(), 1);
    assert!(u.contains(&Uyari::TabakalamaKapali));
}

#[test]
fn herkes_ataniyorsa_ms_ns() {
    // m = N iken her s için m_s == n_s
    let m = matris_boyutlardan(&[5, 3, 4, 6]);
    let (p, _) = kur(&m, 9, 9, 3);
    assert!(p.etkin);
    for t in &p.tabakalar {
        assert_eq!(t.m_s, t.n_s, "{:?}", t.etiket);
    }
}

#[test]
fn esit_olmayan_gruplar_orantili() {
    // n_t = 30, n_c = 70 tabakali-600'de: her s için |n_T,s − 30·m_s/100| < 1
    let (p, _) = plan("tabakali-600.xlsx", il_tabaka_rolleri(), 30, 70, 5);
    assert!(p.etkin);
    for t in &p.tabakalar {
        let sapma = (i64::from(t.n_t) * 100 - 30 * i64::from(t.m_s)).abs();
        assert!(sapma < 100, "{:?}: n_t={} m_s={}", t.etiket, t.n_t, t.m_s);
        assert_eq!(t.n_t + t.n_c, t.m_s);
    }
    assert_eq!(p.tabakalar.iter().map(|t| t.n_t).sum::<u32>(), 30);
    assert_eq!(p.tabakalar.iter().map(|t| t.n_c).sum::<u32>(), 70);
}

#[test]
fn tek_tabaka_kalirsa_kapali() {
    // A(3), B(1)
    let m = matris(&[&[0], &[0], &[0], &[1]], &[&["A", "B"]]);
    let (p, u) = kur(&m, 2, 2, 9);
    assert!(!p.etkin);
    assert_eq!(p.tabakalar.len(), 1);
    let t = &p.tabakalar[0];
    assert_eq!((t.n_s, t.m_s, t.n_t, t.n_c), (4, 4, 2, 2));
    assert_eq!(t.uyeler, [0, 1, 2, 3]);
    assert_eq!(u.last(), Some(&Uyari::TabakalamaKapali));
    assert!(
        u.iter()
            .any(|x| matches!(x, Uyari::TabakaBirlestirildi { .. }))
    );
}

#[test]
fn eksik_tabaka_degeri_ayri_tabaka() {
    // a: 10, b: 10, Eksik: 6 kişi; küçük değil (6·6 ≥ 26) → kendi tabakası
    // Kişi sırası: 10 × a, 10 × b, 6 × boş
    let dizi: Vec<&str> = std::iter::repeat_n("a", 10)
        .chain(std::iter::repeat_n("b", 10))
        .chain(std::iter::repeat_n("", 6))
        .collect();
    let p = ParsedSheet {
        headers: vec!["Kimlik".into(), "X".into(), "G".into()],
        rows: dizi
            .iter()
            .enumerate()
            .map(|(i, g)| ParsedRow {
                excel_row: i as u32 + 2,
                cells: vec![
                    Cell::String(format!("K{i}")),
                    Cell::Float(i as f64),
                    if g.is_empty() {
                        Cell::Empty
                    } else {
                        Cell::String((*g).into())
                    },
                ],
            })
            .collect(),
        warnings: vec![],
    };
    let c = yapilandirma(&p, &[Id, Numeric, Stratum], 6, 6);
    let (m, _) = encode(&p, &c).unwrap();
    let (pl, _) = tabakalari_kur(&m, 6, 6, 4).unwrap();
    assert!(pl.etkin);
    assert_eq!(pl.tabakalar.len(), 3);
    let eksik = pl
        .tabakalar
        .iter()
        .find(|t| t.etiket == TabakaEtiketi::Degerler(vec![Duzey::Eksik]))
        .unwrap();
    assert_eq!(tr(&eksik.etiket), "Eksik");
    assert_eq!(eksik.n_s, 6);
    assert_eq!(eksik.uyeler, [20, 21, 22, 23, 24, 25]);
    let a = pl.tabakalar.iter().find(|t| tr(&t.etiket) == "a").unwrap();
    assert_eq!(a.uyeler, (0..10).collect::<Vec<_>>());
    let mut tum: Vec<u32> = pl.tabakalar.iter().flat_map(|t| t.uyeler.clone()).collect();
    tum.sort_unstable();
    assert_eq!(tum, (0..26).collect::<Vec<_>>());
}

#[test]
fn eksik_veri_dosyasi_tabakasiz() {
    // Tabaka sütunu seçilmezse tek tabaka.
    let (p, u) = plan(
        "eksik-veri.xlsx",
        vec![Id, Numeric, Unused, Unused, Unused, Unused, Unused],
        4,
        4,
        1,
    );
    assert_eq!(p.tabakalar.len(), 1);
    assert!(u.is_empty());
}

#[test]
fn tabaka_sutunu_yoksa_tek_tabaka() {
    let mut m = matris(&[], &[]);
    m.persons = (0..7u32).collect();
    m.person_rows = (2..9).collect();
    m.strata_keys = vec![vec![]; 7];
    let (p, u) = kur(&m, 2, 3, 1);
    assert!(!p.etkin);
    assert!(u.is_empty() && p.birlesmeler.is_empty());
    assert_eq!(p.tabakalar.len(), 1);
    let t = &p.tabakalar[0];
    assert_eq!(t.etiket, TabakaEtiketi::Tum);
    assert_eq!((t.n_s, t.m_s, t.n_t, t.n_c), (7, 5, 2, 3));
    assert_eq!(t.uyeler, (0..7).collect::<Vec<_>>());
}

#[test]
fn esitlik_tohuma_bagli_ve_belirlenimci() {
    // eşit N_s'li 3 tabaka (100'er), n_t = 4, n_c = 5: m_s = 3'er, n_T,s taban 1, kalan 1 kişi
    let m = matris_boyutlardan(&[100, 100, 100]);
    let alan = |tohum: u64| -> usize {
        let (p, _) = kur(&m, 4, 5, tohum);
        assert!(p.etkin);
        assert_eq!(p.tabakalar.iter().map(|t| t.n_t).sum::<u32>(), 4);
        let ikili: Vec<usize> = (0..3).filter(|&i| p.tabakalar[i].n_t == 2).collect();
        assert_eq!(ikili.len(), 1);
        ikili[0]
    };
    for t in 1..=20u64 {
        assert_eq!(alan(t), alan(t), "tohum {t}");
        assert_eq!(kur(&m, 4, 5, t), kur(&m, 4, 5, t));
    }
    let mut farkli: Vec<usize> = (1..=20u64).map(alan).collect();
    farkli.sort_unstable();
    farkli.dedup();
    assert!(farkli.len() >= 2, "{farkli:?}");
}

#[test]
fn gecersiz_buyukluk_ic_hata() {
    let m = matris(&[&[0], &[0], &[1], &[1]], &[&["A", "B"]]);
    assert!(tabakalari_kur(&m, 1, 2, 1).is_err());
    assert!(tabakalari_kur(&m, 3, 3, 1).is_err());
}

#[test]
fn cok_sutunlu_etiket() {
    let m = matris(
        &[
            &[0, 0],
            &[0, 0],
            &[0, 1],
            &[0, 1],
            &[1, 0],
            &[1, 0],
            &[1, 1],
            &[1, 1],
        ],
        &[&["Kadın", "Erkek"], &["Ankara", "İzmir"]],
    );
    let (p, _) = kur(&m, 4, 4, 1);
    let e: Vec<String> = p.tabakalar.iter().map(|t| tr(&t.etiket)).collect();
    assert_eq!(
        e,
        [
            "Kadın × Ankara",
            "Kadın × İzmir",
            "Erkek × Ankara",
            "Erkek × İzmir"
        ]
    );
    assert_eq!(p.tabakalar[1].ozgun, [vec![0, 1]]);
}

proptest! {
    #[test]
    fn paylastirma_garantileri(
        boyutlar in prop::collection::vec(1u32..40, 1..8),
        n_t in 2u32..30,
        n_c in 2u32..30,
        tohum: u64,
    ) {
        let n: u32 = boyutlar.iter().sum();
        prop_assume!(n_t + n_c <= n);
        let m = matris_boyutlardan(&boyutlar);
        let (p, _) = tabakalari_kur(&m, n_t, n_c, tohum).unwrap();
        let mm = u64::from(n_t + n_c);
        let nn = u64::from(n);
        prop_assert_eq!(p.tabakalar.iter().map(|t| t.n_t).sum::<u32>(), n_t);
        prop_assert_eq!(p.tabakalar.iter().map(|t| t.n_c).sum::<u32>(), n_c);
        for t in &p.tabakalar {
            prop_assert_eq!(t.n_t + t.n_c, t.m_s);
            prop_assert!(t.m_s <= t.n_s);
            if p.etkin {
                prop_assert!(t.n_t >= 1 && t.n_c >= 1);
            }
            // |m_s − m·N_s/N| < 1 ve |n_T,s − n_T·m_s/m| < 1, tamsayı aritmetiğiyle
            let a = (u64::from(t.m_s) * nn).abs_diff(mm * u64::from(t.n_s));
            prop_assert!(a < nn);
            let b = (u64::from(t.n_t) * mm).abs_diff(u64::from(n_t) * u64::from(t.m_s));
            prop_assert!(b < mm);
            prop_assert_eq!(t.uyeler.len() as u32, t.n_s);
        }
        let mut tum: Vec<u32> = p.tabakalar.iter().flat_map(|t| t.uyeler.clone()).collect();
        tum.sort_unstable();
        prop_assert_eq!(tum, (0..n).collect::<Vec<_>>());
    }
}

#[test]
fn cokme_etiketi_istendi_ve_birlesmeler() {
    // A(3), B(1), n_t = n_c = 2: tek tabakaya çöker.
    let m = matris(&[&[0], &[0], &[0], &[1]], &[&["A", "B"]]);
    let (p, u) = kur(&m, 2, 2, 1);
    assert!(p.istendi);
    assert!(!p.etkin);
    assert_eq!(p.tabakalar.len(), 1);
    assert_eq!(p.tabakalar[0].etiket, TabakaEtiketi::Tum);
    assert!(!p.birlesmeler.is_empty());
    for b in &p.birlesmeler {
        assert_eq!(b.hedef, 0);
        assert_eq!(b.hedef_etiket, TabakaEtiketi::Tum);
        assert!(!b.kaynak.is_empty());
    }
    assert!(u.contains(&Uyari::TabakalamaKapali));
    assert!(u.iter().any(|x| matches!(
        x,
        Uyari::TabakaBirlestirildi {
            hedef: TabakaEtiketi::Tum,
            ..
        }
    )));
}

#[test]
fn tabaka_sutunu_yoksa_istendi_yanlis() {
    let mut m = matris(&[], &[]);
    m.persons = (0..7u32).collect();
    m.person_rows = (2..9).collect();
    m.strata_keys = vec![vec![]; 7];
    let (p, _) = kur(&m, 2, 3, 1);
    assert!(!p.istendi && !p.etkin);
    let m = matris(&[&[0], &[0], &[1], &[1]], &[&["A", "B"]]);
    let (p, _) = kur(&m, 2, 2, 1);
    assert!(p.istendi && p.etkin);
}

#[test]
fn plan_json_gidis_donus() {
    let (p, _) = plan("tabakali-600.xlsx", il_tabaka_rolleri(), 50, 50, 7);
    let json = serde_json::to_string(&p).unwrap();
    let geri: equiset_core::StrataPlan = serde_json::from_str(&json).unwrap();
    assert_eq!(geri, p);
    // Alanlar u32 ile okunabilmeli (usize kaynaklı alan yok).
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    for t in v["tabakalar"].as_array().unwrap() {
        for x in t["uyeler"].as_array().unwrap() {
            assert!(u32::try_from(x.as_u64().unwrap()).is_ok());
        }
    }
    for b in v["birlesmeler"].as_array().unwrap() {
        assert!(b["hedef"].as_u64().is_some());
        assert!(b["kaynak"][0][0].as_u64().is_some());
        // Etiketler yapıdır (sürüm 3): özgün tabaka `{"degerler": [...]}`.
        assert!(b["kaynak_etiketler"][0]["degerler"].is_array());
    }
    assert!(v["istendi"].is_boolean());
}
