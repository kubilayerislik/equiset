//! İstatistiksel testler: M'nin χ²(r) uyumu (KS) ve kabul oranı. Sentetik veri, sabit tohum.

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::math::ki_kare_dagilim;
use equiset_core::{
    AcceptanceProb, AllocationConfig, Allocator, Cell, ColumnSpec, MissingMethod, ParsedRow,
    ParsedSheet, Role, kalan_kisi, parse_sheet,
};
use std::path::PathBuf;

const TOHUM: u64 = 20_261_210;
const CEKIM_SAYISI: usize = 2000;
const AZAMI_DENEME: u64 = 5_000_000;

fn oku(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

fn kur(
    dosya: &str,
    roller: &[Role],
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    tohum: u64,
) -> Allocator {
    let bayt = oku(dosya);
    let p = parse_sheet(&bayt, "Sheet1", 1).unwrap();
    assert_eq!(p.headers.len(), roller.len());
    let c = AllocationConfig {
        input_name: "istatistik.xlsx".into(),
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
        p_a,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
    };
    Allocator::new(&bayt, c).unwrap()
}

/// buyuk-1000: Kimlik, Ad, Yaş, Boy, Kilo, Puan 1–6, Cinsiyet, Öğrenim, İl, Şube.
fn tabakasiz(p_a: AcceptanceProb, tohum: u64) -> Allocator {
    let r = [
        Id,
        Unused,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Unused,
        Unused,
        Unused,
        Categorical,
        Categorical,
        Unused,
        Unused,
    ];
    kur("buyuk-1000.xlsx", &r, 300, 300, p_a, tohum)
}

/// tabakali-600: Kimlik, Yaş, Puan, Gelir, Cinsiyet, Öğrenim, İl, Şube.
fn tabakali(p_a: AcceptanceProb, tohum: u64) -> Allocator {
    tabakali_grup(p_a, tohum, 100)
}

/// n 50/50: küçük tabakalar (Trabzon) birleşir; planın birleşme içerdiği doğrulanır.
fn tabakali_birlesik(p_a: AcceptanceProb, tohum: u64) -> Allocator {
    let a = tabakali_grup(p_a, tohum, 50);
    assert!(
        a.uyarilar()
            .iter()
            .any(|u| u.kod() == "TABAKA_BIRLESTIRILDI"),
        "tabakali_birlesik: birleşme beklenir"
    );
    a
}

fn tabakali_grup(p_a: AcceptanceProb, tohum: u64, n: u32) -> Allocator {
    let r = [
        Id,
        Numeric,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Stratum,
        Unused,
    ];
    kur("tabakali-600.xlsx", &r, n, n, p_a, tohum)
}

/// KS istatistiği: sıralı M değerlerinin ampirik dağılımı ile χ²(r) arasındaki en büyük fark.
fn ks(mut m: Vec<f64>, r: f64) -> f64 {
    m.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = m.len() as f64;
    let mut d: f64 = 0.0;
    for (i, &x) in m.iter().enumerate() {
        let f = ki_kare_dagilim(x, r);
        let ust = ((i + 1) as f64 / n - f).abs();
        let alt = (i as f64 / n - f).abs();
        d = d.max(ust).max(alt);
    }
    d
}

fn uyum(mut a: Allocator, ad: &str) {
    let r = a.kriter().r as f64;
    let m: Vec<f64> = (0..CEKIM_SAYISI).map(|_| a.cekim_m()).collect();
    let d = ks(m, r);
    let kritik = 1.628 / (CEKIM_SAYISI as f64).sqrt();
    println!("{ad}: r = {r}, D = {d:.5}, kritik = {kritik:.5}");
    assert!(d < kritik, "{ad}: D = {d} >= {kritik}");
}

#[test]
fn ki_kare_uyumu_tabakasiz() {
    uyum(tabakasiz(AcceptanceProb::P05, TOHUM), "tabakasiz");
}

#[test]
fn ki_kare_uyumu_tabakali() {
    uyum(tabakali(AcceptanceProb::P05, TOHUM), "tabakali");
}

#[test]
fn ki_kare_uyumu_tabakali_birlesik() {
    uyum(
        tabakali_birlesik(AcceptanceProb::P05, TOHUM),
        "tabakali_birlesik",
    );
}

fn oran(mut a: Allocator, p_a: f64, ad: &str) {
    let esik = a.kriter().a.expect("a tanımlı olmalı");
    assert!((a.kriter().p_a - p_a).abs() < 1e-15);
    let (mut deneme, mut kabul) = (0u64, 0u64);
    while kabul < 200 {
        assert!(
            deneme < AZAMI_DENEME,
            "{ad}: {AZAMI_DENEME} çekimde {kabul} kabul"
        );
        deneme += 1;
        if a.cekim_m() <= esik {
            kabul += 1;
        }
    }
    let o = kabul as f64 / deneme as f64;
    println!("{ad}: p_a = {p_a}, çekim = {deneme}, kabul = {kabul}, oran = {o:.5}");
    assert!((o - p_a).abs() <= 0.2 * p_a, "{ad}: oran {o}, p_a {p_a}");
}

#[test]
fn kabul_orani_p05() {
    oran(tabakasiz(AcceptanceProb::P05, TOHUM), 0.05, "tabakasiz");
    oran(tabakali(AcceptanceProb::P05, TOHUM), 0.05, "tabakali");
    oran(
        tabakali_birlesik(AcceptanceProb::P05, TOHUM),
        0.05,
        "tabakali_birlesik",
    );
}

#[test]
fn kabul_orani_p01() {
    oran(tabakasiz(AcceptanceProb::P01, TOHUM), 0.01, "tabakasiz");
    oran(tabakali(AcceptanceProb::P01, TOHUM), 0.01, "tabakali");
    oran(
        tabakali_birlesik(AcceptanceProb::P01, TOHUM),
        0.01,
        "tabakali_birlesik",
    );
}

#[test]
#[ignore = "yavaş; CI'da ayrı adım: --release -- --ignored"]
fn kabul_orani_p001() {
    oran(tabakasiz(AcceptanceProb::P001, TOHUM), 0.001, "tabakasiz");
    oran(tabakali(AcceptanceProb::P001, TOHUM), 0.001, "tabakali");
}

/// Canlı kişi sayısı ölçümü: 20.000 × 100 sayısal sütun, ~%1 eksik (sürüm derlemesinde çalıştırın).
#[test]
#[ignore]
fn kalan_kisi_suresi() {
    const N: usize = 20_000;
    const K: usize = 100;
    let sayfa = ParsedSheet {
        headers: (0..K).map(|c| format!("S{c}")).collect(),
        rows: (0..N)
            .map(|r| ParsedRow {
                excel_row: r as u32 + 2,
                cells: (0..K)
                    .map(|c| {
                        if ((r * K + c) as u64 * 2_654_435_761 % 4_294_967_296).is_multiple_of(100)
                        {
                            Cell::Empty
                        } else {
                            Cell::Float(((r * 7 + c * 13) % 1000) as f64 / 10.0)
                        }
                    })
                    .collect(),
            })
            .collect(),
        warnings: vec![],
    };
    let sutunlar: Vec<ColumnSpec> = sayfa
        .headers
        .iter()
        .enumerate()
        .map(|(i, h)| ColumnSpec {
            index: i as u32,
            header: h.clone(),
            role: Numeric,
            merges: vec![],
            ondalik_ayirici: Default::default(),
        })
        .collect();
    let baslangic = std::time::Instant::now();
    let k = kalan_kisi(&sayfa, &sutunlar, MissingMethod::ExcludeRows).unwrap();
    let sure = baslangic.elapsed();
    println!(
        "kalan_kisi 20000x100: {sure:?} (kalan {}, eksik {})",
        k.kalan, k.eksik_nedeniyle
    );
    assert!(k.eksik_nedeniyle > 0 && k.kalan > 0);
    assert!(sure < std::time::Duration::from_millis(250), "{sure:?}");
}
