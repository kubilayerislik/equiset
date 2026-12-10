//! R doğrulama girdilerini üretir: `cargo run -p equiset-core --example dogrulama_girdileri`.
//!
//! Her senaryo için `validation/girdiler/` altına dört dosya yazılır:
//! `<ad>-matris.csv` (kodlanmış N×K matris, `{:.17e}`), `<ad>-tabaka.csv` (kişi başına tabaka sırası),
//! `<ad>-atama.csv` (kişi başına T/C/U), `<ad>-ozet.csv` (p_a değerleri, tabaka sütunu maskesi).
//! Atama burada `Allocator` ile sabit tohumdan üretilir ve dosyaya yazılır; R betikleri ve Rust
//! testi bu dosyayı okur, yeniden üretmez.

use std::fmt::Write as _;
use std::path::PathBuf;

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, AllocationResult, Allocator, ColumnSpec, EncodedColumn, Grup,
    MissingMethod, Role, parse_sheet,
};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use rust_xlsxwriter::Workbook;

const TOHUM: u64 = 20_261_210;
const GURULTU4: f64 = 1e-3;

fn testdata(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

#[allow(clippy::too_many_arguments)]
fn yapilandirma(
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

fn atayici(bayt: &[u8], c: AllocationConfig) -> (AllocationResult, Vec<bool>) {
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

fn yaz(dizin: &std::path::Path, ad: &str, s: &AllocationResult, maske: &[bool], bosluk: bool) {
    let k = s.kodlama.k as usize;
    let n = s.kodlama.persons.len();
    let mut m = String::new();
    let basliklar: Vec<String> = (1..=k).map(|j| format!("s{j}")).collect();
    m.push_str(&basliklar.join(","));
    m.push('\n');
    for i in 0..n {
        let satir: Vec<String> = (0..k)
            .map(|j| format!("{:.17e}", s.kodlama.data[i * k + j]))
            .collect();
        m.push_str(&satir.join(","));
        m.push('\n');
    }
    std::fs::write(dizin.join(format!("{ad}-matris.csv")), m).unwrap();

    let mut tabaka = vec![usize::MAX; n];
    for (si, t) in s.plan.tabakalar.iter().enumerate() {
        for &p in &t.uyeler {
            tabaka[p as usize] = si;
        }
    }
    assert!(tabaka.iter().all(|&t| t != usize::MAX));
    let mut t = String::from("tabaka\n");
    for x in &tabaka {
        writeln!(t, "{x}").unwrap();
    }
    std::fs::write(dizin.join(format!("{ad}-tabaka.csv")), t).unwrap();

    let mut g = String::from("atama\n");
    for x in &s.atama.gruplar {
        g.push(match x {
            Grup::Deney => 'T',
            Grup::Kontrol => 'C',
            Grup::Atanmadi => 'U',
        });
        g.push('\n');
    }
    std::fs::write(dizin.join(format!("{ad}-atama.csv")), g).unwrap();

    let mut o = String::from("anahtar,deger\np_a,0.05\np_a,0.01\np_a,0.001\n");
    for (j, &b) in maske.iter().enumerate() {
        if b {
            writeln!(o, "tabaka_sutunu,{}", j + 1).unwrap();
        }
    }
    writeln!(o, "bosluk_denetimi,{}", u8::from(bosluk)).unwrap();
    std::fs::write(dizin.join(format!("{ad}-ozet.csv")), o).unwrap();
    println!(
        "{ad}: N = {n}, K = {k}, tabaka = {}, r = {}",
        s.plan.tabakalar.len(),
        s.kriter.r
    );
}

fn tekduze(r: &mut ChaCha20Rng) -> f64 {
    (r.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0
}

/// 200 kişi, 5 sütun. X4 = X1 + X2 + gürültü (ölçeklenmiş V'de özdeğer oranı ≈ 3e-9: eşiğin hemen
/// üstünde, sayılır); X5 = X1 − X3 + 1e-9 ölçekli gürültü (oran ≪ 1e-12: sıfır sayılır).
fn kotu_kosullu_xlsx() -> Vec<u8> {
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

fn main() {
    let dizin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation/girdiler");
    std::fs::create_dir_all(&dizin).unwrap();

    // buyuk-1000: Kimlik, Ad, Yaş, Boy, Kilo, Puan 1–6, Cinsiyet, Öğrenim, İl, Şube.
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
    let (s, maske) = atayici(&b, yapilandirma(&b, "Sheet1", &roller, 300, 300, TOHUM));
    yaz(&dizin, "tabakasiz", &s, &maske, true);

    // tabakali-600: Kimlik, Yaş, Puan, Gelir, Cinsiyet, Öğrenim, İl, Şube.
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
    let (s, maske) = atayici(&b, yapilandirma(&b, "Sheet1", &roller, 100, 100, TOHUM));
    yaz(&dizin, "tabakali", &s, &maske, true);

    // tabakali_birlesik: aynı veri, n_t = n_c = 50; küçük tabakalar (Trabzon) birleşir.
    let (s, maske) = atayici(&b, yapilandirma(&b, "Sheet1", &roller, 50, 50, TOHUM));
    assert!(
        !s.plan.birlesmeler.is_empty(),
        "tabakali_birlesik: birleşme beklenir"
    );
    for m in &s.plan.birlesmeler {
        println!("birleşme: {:?} -> {}", m.kaynak_etiketler, m.hedef_etiket);
    }
    yaz(&dizin, "tabakali_birlesik", &s, &maske, true);

    let b = kotu_kosullu_xlsx();
    let roller = [Id, Numeric, Numeric, Numeric, Numeric, Numeric];
    let (s, maske) = atayici(&b, yapilandirma(&b, "Sheet1", &roller, 50, 50, TOHUM));
    yaz(&dizin, "kotu_kosullu", &s, &maske, false);
}
