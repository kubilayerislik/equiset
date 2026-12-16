//! Sürüm 1 (v0.1.0–v0.3.0) dosyalarının `role` alanlı yapılandırmasını bugünkü alanlara
//! çeviren tek yer (spec §5). Sonuç dosyası (Parametreler) ve şablon okuyucuları aynı
//! `rol_cevir`'i kullanır.

use serde::Deserialize;

use crate::config::{
    AcceptanceProb, Alfa, AllocationConfig, ColumnSpec, LevelMerge, MissingMethod, OndalikAyirici,
    Tur,
};
use crate::error::CoreError;

/// Sürüm 1'in sütun rolü (`ColumnSpec.role`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RolV1 {
    Id,
    Numeric,
    Categorical,
    Stratum,
    Unused,
}

/// Bir eski rolün bugünkü karşılığı. `tur: None`: tür eski dosyada yok ("bilinmiyor");
/// okuyucu kendi kuralıyla doldurur. `kimlik`: sütun `kimlik_sutunu` olur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EskiRol {
    pub tur: Option<Tur>,
    pub dengelensin: bool,
    pub esit_dagit: bool,
    pub kimlik: bool,
}

/// Spec §5 tablosu; eski rolün tek çeviri fonksiyonu.
pub(crate) fn rol_cevir(r: RolV1) -> EskiRol {
    let (tur, dengelensin, esit_dagit, kimlik) = match r {
        RolV1::Id => (None, false, false, true),
        RolV1::Numeric => (Some(Tur::Sayi), true, false, false),
        RolV1::Categorical => (Some(Tur::Secenek), true, false, false),
        RolV1::Stratum => (Some(Tur::Secenek), true, true, false),
        RolV1::Unused => (None, false, false, false),
    };
    EskiRol {
        tur,
        dengelensin,
        esit_dagit,
        kimlik,
    }
}

/// Sürüm 1'in `ColumnSpec`'i.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SutunV1 {
    index: u32,
    header: String,
    role: RolV1,
    merges: Vec<LevelMerge>,
    #[serde(default)]
    ondalik_ayirici: OndalikAyirici,
}

/// Sürüm 1'in `AllocationConfig`'i (`kimlik_sutunu` ve `alfa` yok).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct YapilandirmaV1 {
    input_name: String,
    sheet: String,
    header_row: u32,
    columns: Vec<SutunV1>,
    n_t: u32,
    n_c: u32,
    group_labels: (String, String),
    p_a: AcceptanceProb,
    missing: MissingMethod,
    #[serde(with = "crate::tohum::seed_serde")]
    seed: u64,
    created_at_unix_ms: i64,
}

/// Sonuç dosyasının (Parametreler) sürüm 1 `config`'i: önerinin dayanacağı dosya olmadığından
/// türü bilinmeyen sütun (`unused`, kimlik) `kullanilamaz` olur; α = 0,05. Birden fazla `id`
/// `ParametrelerOkunamadi` ile reddedilir.
pub(crate) fn v1_yapilandirma(deger: serde_json::Value) -> Result<AllocationConfig, CoreError> {
    let okunamadi = |m: String| CoreError::ParametrelerOkunamadi(m);
    let v: YapilandirmaV1 = serde_json::from_value(deger).map_err(|e| okunamadi(e.to_string()))?;
    let mut kimlikler: Vec<&SutunV1> = Vec::new();
    let mut columns = Vec::with_capacity(v.columns.len());
    for s in &v.columns {
        let r = rol_cevir(s.role);
        if r.kimlik {
            kimlikler.push(s);
        }
        columns.push(ColumnSpec {
            index: s.index,
            header: s.header.clone(),
            tur: r.tur.unwrap_or(Tur::Kullanilamaz),
            dengelensin: r.dengelensin,
            esit_dagit: r.esit_dagit,
            merges: s.merges.clone(),
            ondalik_ayirici: s.ondalik_ayirici,
        });
    }
    if kimlikler.len() > 1 {
        let adlar: Vec<&str> = kimlikler.iter().map(|s| s.header.as_str()).collect();
        return Err(okunamadi(format!(
            "birden fazla kimlik sütunu: {}",
            adlar.join(", ")
        )));
    }
    Ok(AllocationConfig {
        input_name: v.input_name,
        sheet: v.sheet,
        header_row: v.header_row,
        kimlik_sutunu: kimlikler.first().map(|s| s.index),
        columns,
        n_t: v.n_t,
        n_c: v.n_c,
        group_labels: v.group_labels,
        p_a: v.p_a,
        alfa: Alfa::A05,
        missing: v.missing,
        seed: v.seed,
        created_at_unix_ms: v.created_at_unix_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rol_cevir_tablosu() {
        let e = |tur, dengelensin, esit_dagit, kimlik| EskiRol {
            tur,
            dengelensin,
            esit_dagit,
            kimlik,
        };
        let tablo = [
            (RolV1::Id, e(None, false, false, true)),
            (RolV1::Numeric, e(Some(Tur::Sayi), true, false, false)),
            (
                RolV1::Categorical,
                e(Some(Tur::Secenek), true, false, false),
            ),
            (RolV1::Stratum, e(Some(Tur::Secenek), true, true, false)),
            (RolV1::Unused, e(None, false, false, false)),
        ];
        for (r, beklenen) in tablo {
            assert_eq!(rol_cevir(r), beklenen, "{r:?}");
        }
    }

    #[test]
    fn rol_metinleri() {
        for (m, r) in [
            ("\"id\"", RolV1::Id),
            ("\"numeric\"", RolV1::Numeric),
            ("\"categorical\"", RolV1::Categorical),
            ("\"stratum\"", RolV1::Stratum),
            ("\"unused\"", RolV1::Unused),
        ] {
            assert_eq!(serde_json::from_str::<RolV1>(m).unwrap(), r);
        }
    }

    fn json(sutunlar: &str) -> serde_json::Value {
        serde_json::from_str(&format!(
            r#"{{"input_name":"x.xlsx","sheet":"S","header_row":1,"columns":[{sutunlar}],"n_t":2,"n_c":2,"group_labels":["Deney","Kontrol"],"p_a":"0.01","missing":"exclude_rows","seed":"7","created_at_unix_ms":5}}"#
        ))
        .unwrap()
    }

    #[test]
    fn tabaka_ve_birlestirme_cevrilir() {
        let c = v1_yapilandirma(json(
            r#"{"index":0,"header":"No","role":"id","merges":[]},
               {"index":1,"header":"Okul","role":"stratum","merges":[{"from":["A","a"],"to":"A"}],"ondalik_ayirici":"virgul"},
               {"index":2,"header":"Tarih","role":"unused","merges":[]}"#,
        ))
        .unwrap();
        assert_eq!(c.kimlik_sutunu, Some(0));
        assert_eq!(c.alfa, Alfa::A05);
        assert_eq!(
            (c.p_a, c.missing, c.seed),
            (AcceptanceProb::P01, MissingMethod::ExcludeRows, 7)
        );
        let okul = &c.columns[1];
        assert_eq!(
            (okul.tur, okul.dengelensin, okul.esit_dagit),
            (Tur::Secenek, true, true)
        );
        assert_eq!(okul.merges.len(), 1);
        assert_eq!(okul.ondalik_ayirici, OndalikAyirici::Virgul);
        assert_eq!(c.columns[2].tur, Tur::Kullanilamaz);
        c.dogrula().unwrap();
    }

    #[test]
    fn kimliksiz_ve_bilinmeyen_alan() {
        let c = v1_yapilandirma(json(
            r#"{"index":0,"header":"Yaş","role":"numeric","merges":[]}"#,
        ))
        .unwrap();
        assert_eq!(c.kimlik_sutunu, None);
        let e = v1_yapilandirma(json(
            r#"{"index":0,"header":"Yaş","role":"numeric","merges":[],"tur":"sayi"}"#,
        ))
        .unwrap_err();
        assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    }
}
