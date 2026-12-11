//! R doğrulama senaryoları: örnek (`dogrulama_girdileri`) ve `dogrulama_denge` testi ortak kullanır.
//! Tümü sentetik; atama sabit tohumdan üretilir.
#![allow(dead_code, clippy::too_many_arguments)]

use std::path::PathBuf;

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, AllocationResult, Allocator, ColumnSpec, EncodedColumn, Grup,
    MissingMethod, Role, denge_raporu, parse_sheet,
};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use rust_xlsxwriter::Workbook;

pub const TOHUM: u64 = 20_261_210;
const GURULTU4: f64 = 1e-3;

pub fn testdata(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

pub fn yapilandirma(
    bayt: &[u8],
    sayfa: &str,
    roller: &[Role],
    n_t: u32,
    n_c: u32,
    tohum: u64,
) -> AllocationConfig {
    let p = parse_sheet(bayt, sayfa, 1).expect("sayfa okunamadı");
    assert_eq!(p.headers.len(), roller.len());
    AllocationConfig {
        input_name: "dogrulama.xlsx".into(),
        sheet: sayfa.into(),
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
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
    }
}

pub fn atayici(bayt: &[u8], c: AllocationConfig) -> (AllocationResult, Vec<bool>) {
    let mut a = Allocator::new(bayt, c).expect("Allocator kurulamadı");
    let p = a.step(u32::MAX).expect("step başarısız");
    assert!(p.accepted, "atama kabul edilmedi");
    let s = a.finish().expect("finish başarısız");
    let maske = s
        .kodlama
        .columns
        .iter()
        .map(|c| {
            let kaynak = match c {
                EncodedColumn::Numeric { source }
                | EncodedColumn::MissingIndicator { source }
                | EncodedColumn::Dummy { source, .. } => *source,
            };
            s.kodlama
                .variables
                .iter()
                .any(|v| v.source == kaynak && v.role == Role::Stratum)
        })
        .collect();
    (s, maske)
}

pub fn tekduze(r: &mut ChaCha20Rng) -> f64 {
    (r.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0
}

/// 200 kişi, 5 sütun. X4 = X1 + X2 + gürültü (ölçeklenmiş V'de özdeğer oranı ≈ 3e-9: eşiğin hemen
/// üstünde, sayılır); X5 = X1 − X3 + 1e-9 ölçekli gürültü (oran ≪ 1e-12: sıfır sayılır).
pub fn kotu_kosullu_xlsx() -> Vec<u8> {
    let mut r = ChaCha20Rng::from_seed([7u8; 32]);
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (j, b) in ["Kimlik", "X1", "X2", "X3", "X4", "X5"].iter().enumerate() {
        ws.write_string(0, j as u16, *b).unwrap();
    }
    for i in 0..200u32 {
        let x1 = 10.0 * tekduze(&mut r);
        let x2 = 5.0 * tekduze(&mut r) + 1.0;
        let x3 = tekduze(&mut r) + tekduze(&mut r) + tekduze(&mut r);
        let x4 = x1 + x2 + GURULTU4 * (tekduze(&mut r) - 0.5);
        let x5 = x1 - x3 + 1e-9 * (tekduze(&mut r) - 0.5);
        ws.write_string(i + 1, 0, format!("K{i:03}")).unwrap();
        for (j, x) in [x1, x2, x3, x4, x5].iter().enumerate() {
            ws.write_number(i + 1, j as u16 + 1, *x).unwrap();
        }
    }
    wb.save_to_buffer().unwrap()
}

/// Bir senaryonun sonucu.
pub struct Sen {
    pub ad: &'static str,
    pub sonuc: AllocationResult,
    pub maske: Vec<bool>,
    /// Kriter için özdeğer boşluğu denetimi yapılır mı.
    pub bosluk: bool,
}

/// `denge_seyrek` / `denge_haric` girdisi: 40 kişi, seyrek kategorikler, eksikler, sabit sütun.
/// Sütunlar: Kimlik, Sayisal, Sabit, Ikili, Uclu, Kayip, Dortlu.
pub fn seyrek_xlsx() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (j, b) in [
        "Kimlik", "Sayisal", "Sabit", "Ikili", "Uclu", "Kayip", "Dortlu",
    ]
    .iter()
    .enumerate()
    {
        ws.write_string(0, j as u16, *b).unwrap();
    }
    for i in 0..40u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{i:02}")).unwrap();
        if ![3, 11, 19, 27, 35].contains(&i) {
            let x = 10.0 + f64::from((i * 17) % 11) * 0.7 + f64::from(i % 3) * 0.25;
            ws.write_number(r, 1, x).unwrap();
        }
        ws.write_number(r, 2, 7.0).unwrap();
        ws.write_string(
            r,
            3,
            if [5, 14, 22, 33].contains(&i) {
                "B"
            } else {
                "A"
            },
        )
        .unwrap();
        let uclu = if [2, 20, 38].contains(&i) {
            "z"
        } else if i % 6 == 1 {
            "y"
        } else {
            "x"
        };
        ws.write_string(r, 4, uclu).unwrap();
        if ![4, 9, 16, 28, 36].contains(&i) {
            ws.write_string(r, 5, if i % 2 == 0 { "m" } else { "n" })
                .unwrap();
        }
        let dortlu = match (i, i % 3) {
            (39, _) => "z",
            (_, 0) => "p",
            (_, 1) => "q",
            _ => "r",
        };
        ws.write_string(r, 6, dortlu).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

/// Dışarıda kalan (Atanmadı) kişiler `seyrek_xlsx` satır dizinleriyle; geri kalan kişiler sırayla
/// Deney/Kontrol dönüşümlü. `z` düzeyli kişi (39) dışarıdadır: Dortlu'da toplamı 0 düzey düşer.
const SEYREK_DISARI: [usize; 8] = [39, 3, 15, 7, 19, 11, 23, 5];

fn seyrek_gruplar(sonuc: &mut AllocationResult) {
    let n = sonuc.kodlama.persons.len();
    let mut k = 0usize;
    for i in 0..n {
        let satir = sonuc.kodlama.persons[i] as usize;
        sonuc.atama.gruplar[i] = if SEYREK_DISARI.contains(&satir) {
            Grup::Atanmadi
        } else {
            k += 1;
            if k % 2 == 1 {
                Grup::Deney
            } else {
                Grup::Kontrol
            }
        };
    }
}

/// Tüm doğrulama senaryoları (kriter + denge). Sonuçtaki `rapor` yeniden hesaplanır.
pub fn tumu() -> Vec<Sen> {
    let mut v = Vec::new();
    let mut ekle = |ad, bayt: &[u8], c: AllocationConfig, bosluk: bool, ozel: bool| {
        let (mut s, maske) = atayici(bayt, c);
        if ozel {
            seyrek_gruplar(&mut s);
            s.rapor = denge_raporu(&s).expect("denge raporu");
        }
        v.push(Sen {
            ad,
            sonuc: s,
            maske,
            bosluk,
        });
    };
    let b = testdata("buyuk-1000.xlsx");
    let roller = [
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
    ekle(
        "tabakasiz",
        &b,
        yapilandirma(&b, "Sheet1", &roller, 300, 300, TOHUM),
        true,
        false,
    );
    let b = testdata("tabakali-600.xlsx");
    let roller = [
        Id,
        Numeric,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Stratum,
        Unused,
    ];
    ekle(
        "tabakali",
        &b,
        yapilandirma(&b, "Sheet1", &roller, 100, 100, TOHUM),
        true,
        false,
    );
    ekle(
        "tabakali_birlesik",
        &b,
        yapilandirma(&b, "Sheet1", &roller, 50, 50, TOHUM),
        true,
        false,
    );
    let b = kotu_kosullu_xlsx();
    let roller = [Id, Numeric, Numeric, Numeric, Numeric, Numeric];
    ekle(
        "kotu_kosullu",
        &b,
        yapilandirma(&b, "Sheet1", &roller, 50, 50, TOHUM),
        false,
        false,
    );
    let b = seyrek_xlsx();
    let roller = [
        Id,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Categorical,
        Categorical,
    ];
    ekle(
        "denge_seyrek",
        &b,
        yapilandirma(&b, "Sheet1", &roller, 16, 16, TOHUM),
        false,
        true,
    );
    let mut c = yapilandirma(&b, "Sheet1", &roller, 14, 14, TOHUM);
    c.missing = MissingMethod::ExcludeRows;
    ekle("denge_haric", &b, c, false, true);
    v
}

/// Altın `cokme` senaryosu (A 29 / B 1: küçük tabaka çöker): donmuş girdi
/// `testdata/altin/cokme-girdi.xlsx`; yapılandırma `tests/altin.rs` ile aynıdır.
pub fn cokme() -> AllocationResult {
    let b = testdata("altin/cokme-girdi.xlsx");
    let c = yapilandirma(&b, "Sheet1", &[Id, Numeric, Stratum], 5, 5, 3);
    atayici(&b, c).0
}
