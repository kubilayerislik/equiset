//! Ayar şablonu: bir atama çalışmasının yeniden kullanılabilir ayarları
//! (sütun türleri ve dengeleme seçimleri, birleştirmeler, grup etiketleri…); veri, tohum ve
//! zaman içermez.

mod eslestir;
mod oku;

use serde::{Deserialize, Serialize};

use crate::{
    AcceptanceProb, Alfa, AllocationConfig, CoreError, LevelMerge, MissingMethod, OndalikAyirici,
    Tur,
};

pub use eslestir::{
    BulunamayanDuzey, EslesenSutun, EslesmeDurumu, KimlikCakismasi, SablonEslesmesi,
    sablon_eslestir,
};
pub use oku::sablon_oku;

/// Şablon biçim sürümü. Sürüm 1 (v0.2.0–v0.3.0, `rol` alanlı) `io::eski` çevirisiyle okunur;
/// sürüm 1–2'nin metin düzeyleri (`Diğer`, `DOĞRU` …) işaretli düzeye çevrilir. 3 (v0.4.0):
/// birleştirmelerde işaretli düzeyler (`Duzey`).
pub const SABLON_SURUMU: u32 = 3;

/// Ayar şablonu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct Sablon {
    pub sablon_surumu: u32,
    /// Kişileri tanıtan sütunun başlığı ya da yok; sütun `sutunlar` içinde de bulunur.
    pub kimlik_sutunu: Option<String>,
    pub sutunlar: Vec<SablonSutunu>,
    pub p_a: AcceptanceProb,
    /// Son kullanılan α (Sonuç ekranında seçili olan).
    pub alfa: Alfa,
    pub eksik: MissingMethod,
    pub grup_etiketleri: (String, String),
}

/// Şablondaki bir sütun; başlıkla eşleşir (dosya sırası ya da dizini taşımaz).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct SablonSutunu {
    pub baslik: String,
    /// `None` ("bilinmiyor"): yalnızca eski şablon çevirisinden çıkar; eşleştirmede tür
    /// dosyadan önerilir.
    pub tur: Option<Tur>,
    pub dengelensin: bool,
    pub esit_dagit: bool,
    pub birlestirmeler: Vec<LevelMerge>,
    pub ondalik_ayirici: OndalikAyirici,
    /// "APA tablosunda göster" (`ColumnSpec::apa_goster`); alanı olmayan şablonda `true`.
    #[serde(default = "crate::config::dogru")]
    pub apa_goster: bool,
}

impl Sablon {
    /// Yapılandırmadan şablon çıkarır: bütün sütunlar (kapalılar dahil) dosya sırasıyla, türleri
    /// olduğu gibi. `alfa`: Sonuç ekranında seçili α (yoksa yapılandırmanınki).
    /// Tohum, zaman, grup büyüklükleri, girdi adı, sayfa, başlık satırı ve dizinler alınmaz.
    pub fn yapilandirmadan(c: &AllocationConfig, alfa: Alfa) -> Sablon {
        Sablon {
            sablon_surumu: SABLON_SURUMU,
            kimlik_sutunu: c
                .kimlik_sutunu
                .and_then(|k| c.columns.iter().find(|s| s.index == k))
                .map(|s| s.header.clone()),
            sutunlar: c
                .columns
                .iter()
                .map(|s| SablonSutunu {
                    baslik: s.header.clone(),
                    tur: Some(s.tur),
                    dengelensin: s.dengelensin,
                    esit_dagit: s.esit_dagit,
                    birlestirmeler: s.merges.clone(),
                    ondalik_ayirici: s.ondalik_ayirici,
                    apa_goster: s.apa_goster,
                })
                .collect(),
            p_a: c.p_a,
            alfa,
            eksik: c.missing,
            grup_etiketleri: c.group_labels.clone(),
        }
    }
}

/// Şablonu okunaklı JSON olarak yazar (sonda `\n`).
pub fn sablon_yaz(s: &Sablon) -> Result<String, CoreError> {
    let mut t = serde_json::to_string_pretty(s)
        .map_err(|e| CoreError::IcHata(crate::error::Ayrinti::ham(e)))?;
    t.push('\n');
    Ok(t)
}
