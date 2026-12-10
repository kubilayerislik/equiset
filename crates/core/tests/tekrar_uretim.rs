//! Yerel = wasm32: aynı girdi + tohum + sürüm bit düzeyinde aynı sonucu verir.
//! Girdiler ve altın dosya derleme zamanında gömülür (wasm'da dosya sistemi gerekmez).
//! Yerelde `EQUISET_ALTIN_GUNCELLE=1` altın dosyayı yeniden yazar.

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Allocator, ColumnSpec, Grup, MissingMethod, Role, parse_sheet,
};
use serde_json::{Value, json};

const TABAKALI: &[u8] = include_bytes!("../../../testdata/tabakali-600.xlsx");
const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
const ALTIN: &str = include_str!("../../../testdata/altin/1b-tekrar.json");

fn calistir(
    bayt: &[u8],
    sayfa: &str,
    roller: &[Role],
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    tohum: u64,
) -> Value {
    let p = parse_sheet(bayt, sayfa, 1).unwrap();
    assert_eq!(p.headers.len(), roller.len());
    let c = AllocationConfig {
        input_name: "tekrar.xlsx".into(),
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
        p_a,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
    };
    let mut a = Allocator::new(bayt, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let s = a.finish().unwrap();
    let gruplar: String = s
        .atama
        .gruplar
        .iter()
        .map(|g| match g {
            Grup::Deney => 'D',
            Grup::Kontrol => 'K',
            Grup::Atanmadi => 'A',
        })
        .collect();
    json!({
        "gruplar": gruplar,
        "cekim": s.atama.cekim,
        "m_bits": format!("{:016x}", s.atama.m.to_bits()),
        "a_bits": format!("{:016x}", s.kriter.a.unwrap().to_bits()),
        "r": s.kriter.r,
    })
}

fn uret() -> Value {
    let r = [
        Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
    ];
    let t = calistir(
        TABAKALI,
        "Sheet1",
        &r,
        100,
        100,
        AcceptanceProb::P01,
        20_261_211,
    );
    let r = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let k = calistir(KUCUK, "Katılımcılar", &r, 10, 10, AcceptanceProb::P05, 1);
    json!({ "tabakali-600": t, "ornek-kucuk": k })
}

#[cfg(not(target_family = "wasm"))]
fn guncelle(v: &Value) {
    let yol = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/altin/1b-tekrar.json");
    let mut s = serde_json::to_string_pretty(v).unwrap();
    s.push('\n');
    std::fs::write(yol, s).unwrap();
}

#[test]
fn tekrar_uretim_altin_dosyayla_ayni() {
    let v = uret();
    #[cfg(not(target_family = "wasm"))]
    if std::env::var("EQUISET_ALTIN_GUNCELLE").as_deref() == Ok("1") {
        guncelle(&v);
        return;
    }
    let beklenen: Value = serde_json::from_str(ALTIN).unwrap();
    assert_eq!(v, beklenen);
}
