//! Kategorik düzeylerin anahtarı, sırası, birleştirmeleri ve nadir düzey önerisi.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::config::LevelMerge;
use crate::error::CoreError;
use crate::schema::Value;

/// Birleştirilmiş nadir düzeylerin adı.
pub const DUZEY_DIGER: &str = "Diğer";
/// Eksik değerlerin düzey adı.
pub const DUZEY_EKSIK: &str = "Eksik";

/// Yorumlanmış değerin düzey anahtarı; eksik değer için `None`.
pub fn level_key(v: &Value) -> Option<String> {
    match v {
        Value::Missing => None,
        Value::Text(t) => Some(t.clone()),
        // `+ 0.0`: -0.0 → 0.0, böylece "0" ve "-0" tek düzey olur.
        Value::Number { value, .. } => Some(format!("{}", value + 0.0)),
        Value::Bool(true) => Some("DOĞRU".to_string()),
        Value::Bool(false) => Some("YANLIŞ".to_string()),
        Value::Date(s) => Some(format!("{}", s + 0.0)),
    }
}

/// Düzey tablosu: sıra, sıklıklar ve kişi başına atama.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelTable {
    /// Düzey adları; `order[0]` referans düzeydir.
    pub order: Vec<String>,
    /// `counts[j]` = `order[j]` sıklığı.
    pub counts: Vec<u32>,
    /// Kişinin `order` dizini; atanmamışsa `None`.
    pub assignment: Vec<Option<u32>>,
}

/// Düzeyleri kurar: birleştirmeler, sıklığa göre sıra (eşitlikte ilk görülme),
/// "Diğer" ve "Eksik" en sonda.
pub fn build_levels(
    keys: &[Option<String>],
    merges: &[LevelMerge],
    missing_as_level: bool,
) -> Result<LevelTable, CoreError> {
    crate::config::birlestirmeleri_dogrula("birleştirme", merges)?;
    let mut map: HashMap<&str, &str> = HashMap::new();
    for m in merges {
        for f in &m.from {
            if !keys.iter().any(|k| k.as_deref() == Some(f.as_str())) {
                return Err(CoreError::GecersizYapilandirma(format!(
                    "Birleştirilecek düzey veride yok: {f}"
                )));
            }
            map.insert(f.as_str(), m.to.as_str());
        }
    }

    // (ad, sayaç, ilk görülme dizini); yineleme sırası yalnızca Vec'e bağlıdır.
    let mut entries: Vec<(String, u32, usize)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut raw: Vec<Option<usize>> = Vec::with_capacity(keys.len());
    for (i, k) in keys.iter().enumerate() {
        let name = match k {
            Some(s) => Some(map.get(s.as_str()).copied().unwrap_or(s.as_str())),
            None if missing_as_level => Some(DUZEY_EKSIK),
            None => None,
        };
        raw.push(name.map(|n| match index.get(n) {
            Some(&e) => {
                entries[e].1 += 1;
                e
            }
            None => {
                entries.push((n.to_string(), 1, i));
                index.insert(n.to_string(), entries.len() - 1);
                entries.len() - 1
            }
        }));
    }

    let mut perm: Vec<usize> = (0..entries.len()).collect();
    let rank = |name: &str| match name {
        DUZEY_DIGER => 1,
        DUZEY_EKSIK => 2,
        _ => 0,
    };
    perm.sort_by(|&a, &b| {
        let (ea, eb) = (&entries[a], &entries[b]);
        rank(&ea.0)
            .cmp(&rank(&eb.0))
            .then(eb.1.cmp(&ea.1))
            .then(ea.2.cmp(&eb.2))
    });
    let mut pos = vec![0u32; entries.len()];
    for (p, &e) in perm.iter().enumerate() {
        pos[e] = p as u32;
    }
    Ok(LevelTable {
        order: perm.iter().map(|&e| entries[e].0.clone()).collect(),
        counts: perm.iter().map(|&e| entries[e].1).collect(),
        assignment: raw.into_iter().map(|r| r.map(|e| pos[e])).collect(),
    })
}

/// Payı %5'ten küçük düzeyleri "Diğer"e birleştirme önerisi.
/// "Eksik" ve "Diğer" önerinin dışında kalır.
pub fn rare_suggestion(table: &LevelTable, n_rows: u32) -> Option<LevelMerge> {
    let mut rare = Vec::new();
    let mut common = 0;
    for (name, &c) in table.order.iter().zip(&table.counts) {
        if name == DUZEY_EKSIK {
            continue;
        }
        if 20 * u64::from(c) < u64::from(n_rows) {
            if name != DUZEY_DIGER {
                rare.push(name.clone());
            }
        } else {
            common += 1;
        }
    }
    (rare.len() >= 2 && common >= 1).then(|| LevelMerge {
        from: rare,
        to: DUZEY_DIGER.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Cell;
    use crate::schema::interpret;

    fn k(v: &[Option<&str>]) -> Vec<Option<String>> {
        v.iter().map(|x| x.map(String::from)).collect()
    }

    #[test]
    fn siklik_sirasi_ve_esitlikte_ilk_gorulme() {
        let t = build_levels(
            &k(&[Some("B"), Some("A"), Some("A"), Some("C"), Some("B")]),
            &[],
            false,
        )
        .unwrap();
        assert_eq!(t.order, ["B", "A", "C"]);
        assert_eq!(t.counts, [2, 2, 1]);
        assert_eq!(t.assignment, [Some(0), Some(1), Some(1), Some(2), Some(0)]);
    }

    #[test]
    fn diger_ve_eksik_sonda() {
        let m = [LevelMerge {
            from: vec!["C".into(), "D".into()],
            to: "Diğer".into(),
        }];
        let t = build_levels(
            &k(&[Some("C"), Some("D"), None, Some("A"), Some("C"), None, None]),
            &m,
            true,
        )
        .unwrap();
        assert_eq!(t.order, ["A", "Diğer", "Eksik"]);
    }

    #[test]
    fn eksik_duzey_degilse_atama_yok() {
        let t = build_levels(&k(&[Some("A"), None]), &[], false).unwrap();
        assert_eq!(t.assignment, [Some(0), None]);
    }

    #[test]
    fn olmayan_duzey_birlestirmesi_hata() {
        let m = [LevelMerge {
            from: vec!["Z".into()],
            to: "Diğer".into(),
        }];
        assert_eq!(
            build_levels(&k(&[Some("A")]), &m, false).unwrap_err().kod(),
            "GECERSIZ_YAPILANDIRMA"
        );
    }

    #[test]
    fn bosluk_ve_sayi_bicimi_tek_duzey() {
        let anahtarlar: Vec<Option<String>> = [
            Cell::String("Kadın ".into()),
            Cell::String("Kadın".into()),
            Cell::Int(3),
            Cell::Float(3.0),
            Cell::String("3".into()),
        ]
        .iter()
        .map(|c| level_key(&interpret(c)))
        .collect();
        assert_eq!(
            build_levels(&anahtarlar, &[], false).unwrap().order.len(),
            2
        );
    }

    #[test]
    fn negatif_sifir_tek_duzey() {
        let n = |v: f64| Value::Number {
            value: v,
            leading_zero: false,
        };
        assert_eq!(level_key(&n(-0.0)), Some("0".to_string()));
        assert_eq!(level_key(&n(0.0)), Some("0".to_string()));
        assert_eq!(level_key(&Value::Bool(true)), Some("DOĞRU".to_string()));
        assert_eq!(level_key(&Value::Bool(false)), Some("YANLIŞ".to_string()));
        assert_eq!(level_key(&Value::Missing), None);
    }

    #[test]
    fn nadir_duzey_onerisi() {
        // 40 kişi: A 20, B 17, C/D/E birer → 20·1 < 40 (C=2 olsaydı 40 < 40 yanlış olurdu).
        let mut v = vec![Some("A"); 20];
        v.extend(vec![Some("B"); 17]);
        v.extend([Some("C"), Some("D"), Some("E")]);
        let t = build_levels(&k(&v), &[], false).unwrap();
        assert_eq!(
            rare_suggestion(&t, 40),
            Some(LevelMerge {
                from: vec!["C".into(), "D".into(), "E".into()],
                to: "Diğer".into()
            })
        );
    }

    #[test]
    fn tek_nadir_ya_da_hepsi_nadirse_oneri_yok() {
        let mut v = vec![Some("A"); 39];
        v.push(Some("B"));
        assert_eq!(
            rare_suggestion(&build_levels(&k(&v), &[], false).unwrap(), 40),
            None
        );
        let hepsi: Vec<Option<String>> = (0..40).map(|i| Some(format!("D{i}"))).collect();
        assert_eq!(
            rare_suggestion(&build_levels(&hepsi, &[], false).unwrap(), 40),
            None
        );
    }
}
