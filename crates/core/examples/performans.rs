//! 1.000 kişi × 15 sütunluk girdide atama süresi ölçümü:
//! `cargo run --release -p equiset-core --example performans`.
//!
//! Girdi `include_bytes!` ile gömülür; aynı program wasm32-wasip1 altında wasmtime ile de koşar.
//! Saat yalnızca bu ölçüm programında okunur; çekirdek kitaplık saati okumaz.

use std::time::Instant;

use equiset_core::{AcceptanceProb, AllocationConfig, Allocator, ColumnSpec, MissingMethod, Role};

const GIRDI: &[u8] = include_bytes!("../../../testdata/buyuk-1000.xlsx");

/// Başlık sırası: Kimlik, Ad, Yaş, Boy, Kilo, Puan 1..6, Cinsiyet, Öğrenim düzeyi, İl, Şube.
fn yapilandirma(tabakali: bool, p_a: AcceptanceProb, tohum: u64) -> AllocationConfig {
    use Role::{Categorical, Id, Numeric, Stratum, Unused};
    let il = if tabakali { Stratum } else { Categorical };
    let roller = [
        Id,
        Unused,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        il,
        Categorical,
    ];
    let basliklar = [
        "Kimlik",
        "Ad",
        "Yaş",
        "Boy (cm)",
        "Kilo (kg)",
        "Puan 1",
        "Puan 2",
        "Puan 3",
        "Puan 4",
        "Puan 5",
        "Puan 6",
        "Cinsiyet",
        "Öğrenim düzeyi",
        "İl",
        "Şube",
    ];
    AllocationConfig {
        input_name: "buyuk-1000.xlsx".into(),
        sheet: "Sheet1".into(),
        header_row: 1,
        columns: basliklar
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                index: i as u32,
                header: (*h).into(),
                role: r,
                merges: vec![],
                ondalik_ayirici: Default::default(),
            })
            .collect(),
        n_t: 300,
        n_c: 300,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
    }
}

#[derive(Clone, Copy)]
struct Kosu {
    yeni: f64,
    cekim_sure: f64,
    cekim: u64,
    bitir: f64,
    yaz: f64,
    toplam: f64,
}

fn saniye(t: Instant) -> f64 {
    t.elapsed().as_secs_f64()
}

fn kos(tabakali: bool, p_a: AcceptanceProb, tohum: u64) -> Kosu {
    let c = yapilandirma(tabakali, p_a, tohum);
    let bas = Instant::now();
    let t = Instant::now();
    let mut a = Allocator::new(GIRDI, c).expect("new");
    let yeni = saniye(t);
    let t = Instant::now();
    let ilerleme = a.step(u32::MAX).expect("step");
    let cekim_sure = saniye(t);
    assert!(ilerleme.accepted, "kabul edilmedi");
    let t = Instant::now();
    let s = a.finish().expect("finish");
    let bitir = saniye(t);
    let t = Instant::now();
    let bayt = std::hint::black_box(equiset_core::io::sonuc::sonuc_yaz(&s).expect("sonuc_yaz"));
    let yaz = saniye(t);
    assert!(!bayt.is_empty());
    Kosu {
        yeni,
        cekim_sure,
        cekim: ilerleme.draws,
        bitir,
        yaz,
        toplam: saniye(bas),
    }
}

/// Sıralayarak medyan ve en büyük değer.
fn medyan_en_kotu(mut v: Vec<f64>) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    let med = if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    };
    (med, v[n - 1])
}

fn main() {
    let yapilar = [("tabakasiz", false), ("il_tabakali", true)];
    let pler = [
        ("0.05", AcceptanceProb::P05),
        ("0.01", AcceptanceProb::P01),
        ("0.001", AcceptanceProb::P001),
    ];
    println!("# her koşu: yapi,p_a,tohum,new_s,cekim_s,cekim_sayisi,finish_s,sonuc_yaz_s,toplam_s");
    let mut ozet = Vec::new();
    for (yad, tab) in yapilar {
        for (pad, p) in pler {
            let mut k = Vec::new();
            for tohum in 1..=5u64 {
                let r = kos(tab, p, tohum);
                println!(
                    "{yad},{pad},{tohum},{:.4},{:.4},{},{:.4},{:.4},{:.4}",
                    r.yeni, r.cekim_sure, r.cekim, r.bitir, r.yaz, r.toplam
                );
                k.push(r);
            }
            ozet.push((yad, pad, k));
        }
    }
    println!("# özet: yapi,p_a,alan,medyan,en_kotu");
    for (yad, pad, k) in &ozet {
        let alanlar: [(&str, Vec<f64>); 6] = [
            ("new_s", k.iter().map(|r| r.yeni).collect()),
            ("cekim_s", k.iter().map(|r| r.cekim_sure).collect()),
            ("cekim_sayisi", k.iter().map(|r| r.cekim as f64).collect()),
            ("finish_s", k.iter().map(|r| r.bitir).collect()),
            ("sonuc_yaz_s", k.iter().map(|r| r.yaz).collect()),
            ("toplam_s", k.iter().map(|r| r.toplam).collect()),
        ];
        for (ad, v) in alanlar {
            let (m, w) = medyan_en_kotu(v);
            println!("{yad},{pad},{ad},{m:.4},{w:.4}");
        }
    }
}
