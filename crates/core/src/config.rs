//! Paylaşılan yapılandırma tipleri.

use serde::{Deserialize, Serialize};

/// Varsayılan grup etiketleri (deney, kontrol).
pub const VARSAYILAN_ETIKETLER: (&str, &str) = ("Deney", "Kontrol");

/// Bir atama çalışmasının tüm yapılandırması.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllocationConfig {
    pub input_name: String,
    pub sheet: String,
    pub header_row: u32,
    pub columns: Vec<ColumnSpec>,
    pub n_t: u32,
    pub n_c: u32,
    pub group_labels: (String, String),
    pub p_a: AcceptanceProb,
    pub missing: MissingMethod,
    /// Tohum; JSON'da ondalık metin (bkz. `tohum`).
    #[serde(with = "crate::tohum::seed_serde")]
    pub seed: u64,
    pub created_at_unix_ms: i64,
}

/// Bir sütunun rolü ve düzey birleştirmeleri.
/// `index`: `ParsedSheet::headers` içindeki 0 tabanlı sıra (Excel sütunu değil).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnSpec {
    pub index: u32,
    pub header: String,
    pub role: Role,
    pub merges: Vec<LevelMerge>,
    /// Sayı metinlerinin ondalık ayırıcısı; yoksa `otomatik` okunur.
    #[serde(default)]
    pub ondalik_ayirici: OndalikAyirici,
}

/// Sütun başına ondalık ayırıcı seçimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OndalikAyirici {
    /// Sütundaki metinlerden çıkarılır.
    #[default]
    Otomatik,
    Nokta,
    Virgul,
}

/// Sütun rolü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Id,
    Numeric,
    Categorical,
    Stratum,
    Unused,
}

/// Birden çok düzeyin tek düzeye birleştirilmesi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelMerge {
    pub from: Vec<String>,
    pub to: String,
}

/// Kabul olasılığı eşiği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcceptanceProb {
    #[serde(rename = "0.05")]
    P05,
    #[serde(rename = "0.01")]
    P01,
    #[serde(rename = "0.001")]
    P001,
}

impl AcceptanceProb {
    /// Sayısal değer.
    pub fn value(self) -> f64 {
        match self {
            AcceptanceProb::P05 => 0.05,
            AcceptanceProb::P01 => 0.01,
            AcceptanceProb::P001 => 0.001,
        }
    }
}

/// Eksik değer yöntemi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissingMethod {
    #[default]
    MeanIndicator,
    ExcludeRows,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p_a_serde_metin() {
        assert_eq!(
            serde_json::to_string(&AcceptanceProb::P01).unwrap(),
            "\"0.01\""
        );
        assert_eq!(
            serde_json::from_str::<AcceptanceProb>("\"0.001\"").unwrap(),
            AcceptanceProb::P001
        );
        assert_eq!(AcceptanceProb::P05.value(), 0.05);
    }

    #[test]
    fn yapilandirma_gidis_donus() {
        let c = AllocationConfig {
            input_name: "ornek.xlsx".into(),
            sheet: "Veri".into(),
            header_row: 1,
            columns: vec![
                ColumnSpec {
                    index: 0,
                    header: "Kimlik".into(),
                    role: Role::Id,
                    merges: vec![],
                    ondalik_ayirici: OndalikAyirici::Otomatik,
                },
                ColumnSpec {
                    index: 1,
                    header: "Cinsiyet".into(),
                    role: Role::Categorical,
                    merges: vec![LevelMerge {
                        from: vec!["K".into(), "Kadın".into()],
                        to: "K".into(),
                    }],
                    ondalik_ayirici: OndalikAyirici::Virgul,
                },
            ],
            n_t: 10,
            n_c: 12,
            group_labels: ("Deney".into(), "Kontrol".into()),
            p_a: AcceptanceProb::P001,
            missing: MissingMethod::MeanIndicator,
            seed: u64::MAX,
            created_at_unix_ms: 1_700_000_000_000,
        };
        let j = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<AllocationConfig>(&j).unwrap(), c);
        assert!(j.contains("\"seed\":\"18446744073709551615\""));
        assert!(j.contains("\"mean_indicator\"") && j.contains("\"categorical\""));
    }

    #[test]
    fn eksik_yontemi_varsayilan() {
        assert_eq!(MissingMethod::default(), MissingMethod::MeanIndicator);
    }

    #[test]
    fn ondalik_ayirici_eski_json_otomatik() {
        let j = r#"{"index":0,"header":"A","role":"numeric","merges":[]}"#;
        let c: ColumnSpec = serde_json::from_str(j).unwrap();
        assert_eq!(c.ondalik_ayirici, OndalikAyirici::Otomatik);
    }

    #[test]
    fn ondalik_ayirici_serde_gidis_donus() {
        for (a, m) in [
            (OndalikAyirici::Otomatik, "\"otomatik\""),
            (OndalikAyirici::Nokta, "\"nokta\""),
            (OndalikAyirici::Virgul, "\"virgul\""),
        ] {
            assert_eq!(serde_json::to_string(&a).unwrap(), m);
            assert_eq!(serde_json::from_str::<OndalikAyirici>(m).unwrap(), a);
        }
        let c = ColumnSpec {
            index: 0,
            header: "A".into(),
            role: Role::Numeric,
            merges: vec![],
            ondalik_ayirici: OndalikAyirici::Virgul,
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains("\"ondalik_ayirici\":\"virgul\""));
        assert_eq!(serde_json::from_str::<ColumnSpec>(&j).unwrap(), c);
    }
}
