//! Sonuç çalışma kitabı altın senaryolarının girdileri ve yapılandırmaları (Türkçe arayüzün
//! yapılandırması). `tests/altin.rs` (Türkçe ve İngilizce altın dosyalar), `tests/dil_bagimsiz.rs`
//! ve `tests/capraz_sablon.rs` ortak kullanır. Tümü sentetik.
#![allow(dead_code)]

#[path = "../ortak/mod.rs"]
mod ortak;

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, ColumnSpec, Dil,
    MissingMethod, Role, analyze_sheet, dile_uyan_etiketler, parse_sheet,
};
use ortak::{kimlik, sutunlar};

pub const TABAKALI: &[u8] = include_bytes!("../../../../testdata/tabakali-600.xlsx");
pub const KUCUK: &[u8] = include_bytes!("../../../../testdata/ornek-kucuk.xlsx");
pub const EKSIK: &[u8] = include_bytes!("../../../../testdata/eksik-veri.xlsx");
pub const COKME: &[u8] = include_bytes!("../../../../testdata/altin/cokme-girdi.xlsx");
pub const KAPALI: &[u8] = include_bytes!("../../../../testdata/altin/kapali-girdi.xlsx");
pub const KAPALI_SAYFA: &str = "Katılımcılar";
pub const KAPALI_TOHUM: u64 = 20_261_218;

/// Bir altın senaryosu: adı (altın dosyanın adındaki), girdi baytları ve Türkçe arayüzün
/// yapılandırması.
pub struct AltinSenaryo {
    pub ad: &'static str,
    pub bayt: &'static [u8],
    pub config: AllocationConfig,
}

struct Roller {
    sayfa: &'static str,
    roller: Vec<Role>,
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    eksik: MissingMethod,
    tohum: u64,
}

/// Rol listesiyle kurulan yapılandırma (α = 0,05).
fn rollerle(bayt: &[u8], r: Roller) -> AllocationConfig {
    let p = parse_sheet(bayt, r.sayfa, 1).unwrap();
    assert_eq!(p.headers.len(), r.roller.len());
    AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: r.sayfa.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&r.roller),
        columns: sutunlar(&p.headers, &r.roller),
        n_t: r.n_t,
        n_c: r.n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: r.p_a,
        alfa: Alfa::A05,
        missing: r.eksik,
        seed: r.tohum,
        created_at_unix_ms: 1_700_000_000_000,
        dil: Dil::Tr,
    }
}

pub fn ornek_kucuk() -> AltinSenaryo {
    AltinSenaryo {
        ad: "ornek_kucuk",
        bayt: KUCUK,
        config: rollerle(
            KUCUK,
            Roller {
                sayfa: "Katılımcılar",
                roller: vec![Id, Numeric, Categorical, Unused, Unused, Unused],
                n_t: 10,
                n_c: 10,
                p_a: AcceptanceProb::P05,
                eksik: MissingMethod::MeanIndicator,
                tohum: 1,
            },
        ),
    }
}

fn eksik_senaryo(ad: &'static str, eksik: MissingMethod) -> AltinSenaryo {
    AltinSenaryo {
        ad,
        bayt: EKSIK,
        config: rollerle(
            EKSIK,
            Roller {
                sayfa: "Sheet1",
                roller: vec![Id, Numeric, Numeric, Categorical, Unused, Unused, Unused],
                n_t: 8,
                n_c: 8,
                p_a: AcceptanceProb::P01,
                eksik,
                tohum: 7,
            },
        ),
    }
}

pub fn eksik_veri_ortalama() -> AltinSenaryo {
    eksik_senaryo("eksik_veri_ortalama", MissingMethod::MeanIndicator)
}

pub fn eksik_veri_disarida() -> AltinSenaryo {
    eksik_senaryo("eksik_veri_disarida", MissingMethod::ExcludeRows)
}

pub fn tabakali_600() -> AltinSenaryo {
    AltinSenaryo {
        ad: "tabakali_600",
        bayt: TABAKALI,
        config: rollerle(
            TABAKALI,
            Roller {
                sayfa: "Sheet1",
                roller: vec![
                    Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
                ],
                n_t: 50,
                n_c: 50,
                p_a: AcceptanceProb::P01,
                eksik: MissingMethod::MeanIndicator,
                tohum: 20_261_211,
            },
        ),
    }
}

pub fn cokme() -> AltinSenaryo {
    AltinSenaryo {
        ad: "cokme",
        bayt: COKME,
        config: rollerle(
            COKME,
            Roller {
                sayfa: "Sheet1",
                roller: vec![Id, Numeric, Stratum],
                n_t: 5,
                n_c: 5,
                p_a: AcceptanceProb::P05,
                eksik: MissingMethod::MeanIndicator,
                tohum: 3,
            },
        ),
    }
}

/// Yapılandırma, arayüzün izlediği yoldan: türler ve kimlik dosyanın önerisinden
/// (`analyze_sheet`), birleştirme yok; yalnızca Yaş ve Cinsiyet dengelenir. α = 0,01.
pub fn kapali_yapilandirma(bayt: &[u8]) -> AllocationConfig {
    let sema = analyze_sheet(bayt, KAPALI_SAYFA, 1).unwrap();
    let columns = sema
        .columns
        .iter()
        .map(|c| ColumnSpec {
            index: c.index,
            header: c.header.clone(),
            tur: c.tur,
            dengelensin: matches!(c.header.as_str(), "Yaş" | "Cinsiyet"),
            esit_dagit: false,
            merges: vec![],
            ondalik_ayirici: Default::default(),
            apa_goster: true,
        })
        .collect();
    AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: KAPALI_SAYFA.into(),
        header_row: 1,
        kimlik_sutunu: sema.kimlik_onerisi,
        columns,
        n_t: 20,
        n_c: 20,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A01,
        missing: MissingMethod::ExcludeRows,
        seed: KAPALI_TOHUM,
        created_at_unix_ms: 1_700_000_000_000,
        dil: Dil::Tr,
    }
}

pub fn kapali_bilgiler() -> AltinSenaryo {
    AltinSenaryo {
        ad: "kapali_bilgiler",
        bayt: KAPALI,
        config: kapali_yapilandirma(KAPALI),
    }
}

/// Altı sonuç çalışma kitabı senaryosu (`testdata/altin/1c-<ad>.json`).
pub fn hepsi() -> Vec<AltinSenaryo> {
    vec![
        ornek_kucuk(),
        eksik_veri_ortalama(),
        eksik_veri_disarida(),
        tabakali_600(),
        cokme(),
        kapali_bilgiler(),
    ]
}

/// Yapılandırmanın verilen arayüz dilindeki hâli: `dil` değişir; grup adları bir dilin varsayılan
/// çiftiyse o dilin çiftine döner, değilse olduğu gibi kalır (spec §12/4; `finish`in iki dildeki
/// dosyası da böyle yazılır).
pub fn dilde(c: &AllocationConfig, dil: Dil) -> AllocationConfig {
    let mut c = c.clone();
    c.dil = dil;
    c.group_labels = dile_uyan_etiketler(&c.group_labels, dil);
    c
}

/// Atamayı sonuna kadar koşturur.
pub fn ata(ad: &str, bayt: &[u8], c: AllocationConfig) -> AllocationResult {
    let mut a = Allocator::new(bayt, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted, "{ad}");
    a.finish().unwrap()
}
