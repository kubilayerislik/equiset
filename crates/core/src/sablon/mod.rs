//! Ayar şablonu: bir atama çalışmasının yeniden kullanılabilir ayarları
//! (sütun rolleri, birleştirmeler, grup etiketleri…); veri, tohum ve zaman içermez.

mod eslestir;
mod oku;

use serde::{Deserialize, Serialize};

use crate::{
    AcceptanceProb, AllocationConfig, CoreError, LevelMerge, MissingMethod, OndalikAyirici, Role,
};

pub use eslestir::{
    BulunamayanDuzey, EslesenSutun, EslesmeDurumu, KimlikCakismasi, SablonEslesmesi,
    sablon_eslestir,
};
pub use oku::sablon_oku;

/// Şablon biçim sürümü.
pub const SABLON_SURUMU: u32 = 1;

/// Ayar şablonu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct Sablon {
    pub sablon_surumu: u32,
    pub sutunlar: Vec<SablonSutunu>,
    pub p_a: AcceptanceProb,
    pub eksik: MissingMethod,
    pub grup_etiketleri: (String, String),
}

/// Şablondaki bir sütun; başlıkla eşleşir (dosya sırası ya da dizini taşımaz).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct SablonSutunu {
    pub baslik: String,
    pub rol: Role,
    pub birlestirmeler: Vec<LevelMerge>,
    pub ondalik_ayirici: OndalikAyirici,
}

impl Sablon {
    /// Yapılandırmadan şablon çıkarır: bütün sütunlar (Unused dahil) dosya sırasıyla.
    /// Tohum, zaman, grup büyüklükleri, girdi adı, sayfa, başlık satırı ve dizinler alınmaz.
    pub fn yapilandirmadan(c: &AllocationConfig) -> Sablon {
        Sablon {
            sablon_surumu: SABLON_SURUMU,
            sutunlar: c
                .columns
                .iter()
                .map(|s| SablonSutunu {
                    baslik: s.header.clone(),
                    rol: c.kodlama_rolu(s),
                    birlestirmeler: s.merges.clone(),
                    ondalik_ayirici: s.ondalik_ayirici,
                })
                .collect(),
            p_a: c.p_a,
            eksik: c.missing,
            grup_etiketleri: c.group_labels.clone(),
        }
    }
}

/// Şablonu okunaklı JSON olarak yazar (sonda `\n`).
pub fn sablon_yaz(s: &Sablon) -> Result<String, CoreError> {
    let mut t = serde_json::to_string_pretty(s).map_err(|e| CoreError::IcHata(e.to_string()))?;
    t.push('\n');
    Ok(t)
}
