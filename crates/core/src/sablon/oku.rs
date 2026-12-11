//! Şablon okuma: JSON ya da sonuç xlsx'i.

use std::collections::BTreeSet;

use super::{SABLON_SURUMU, Sablon};
use crate::{CoreError, Role};
use crate::config::{birlestirmeleri_dogrula, etiketleri_dogrula};
use crate::io::parametreler::parametreler_oku;

fn okunamadi(m: impl std::fmt::Display) -> CoreError {
    CoreError::SablonOkunamadi(m.to_string())
}

/// Doğrulama hatalarını `SablonOkunamadi`'ya çevirir (ileti aynı kalır).
fn eslestir(e: CoreError) -> CoreError {
    match e {
        CoreError::GecersizYapilandirma(m) => CoreError::SablonOkunamadi(m),
        diger => diger,
    }
}

/// `PK\x03\x04` ile başlıyorsa sonuç xlsx'inden, değilse JSON'dan şablon okur.
pub fn sablon_oku(bytes: &[u8]) -> Result<Sablon, CoreError> {
    if bytes.starts_with(b"PK\x03\x04") {
        return match parametreler_oku(bytes) {
            Ok(p) => {
                let sablon = Sablon::yapilandirmadan(&p.config);
                dogrula(&sablon)?;
                Ok(sablon)
            }
            Err(CoreError::BicimSurumuYeni { surum, desteklenen }) => {
                Err(CoreError::SablonSurumuYeni { surum, desteklenen })
            }
            Err(CoreError::ParametrelerOkunamadi(m)) => Err(CoreError::SablonOkunamadi(m)),
            Err(diger) => Err(diger),
        };
    }
    let metin = std::str::from_utf8(bytes).map_err(okunamadi)?;
    let metin = metin.strip_prefix('\u{FEFF}').unwrap_or(metin);
    let deger: serde_json::Value = serde_json::from_str(metin).map_err(okunamadi)?;
    if let Some(surum) = deger
        .get("sablon_surumu")
        .and_then(serde_json::Value::as_u64)
        && surum > u64::from(SABLON_SURUMU)
    {
        return Err(CoreError::SablonSurumuYeni {
            surum: u32::try_from(surum).unwrap_or(u32::MAX),
            desteklenen: SABLON_SURUMU,
        });
    }
    let sablon: Sablon = serde_json::from_value(deger).map_err(okunamadi)?;
    dogrula(&sablon)?;
    Ok(sablon)
}

fn dogrula(s: &Sablon) -> Result<(), CoreError> {
    let mut gorulen = BTreeSet::new();
    for c in &s.sutunlar {
        let baslik = c.baslik.trim();
        if !gorulen.insert(baslik) {
            return Err(okunamadi(format!("başlık yinelenmiş: {baslik}")));
        }
        birlestirmeleri_dogrula(&c.baslik, &c.birlestirmeler).map_err(eslestir)?;
    }
    let kimlikler: Vec<&str> = s
        .sutunlar
        .iter()
        .filter(|c| c.rol == Role::Id)
        .map(|c| c.baslik.as_str())
        .collect();
    if kimlikler.len() > 1 {
        return Err(okunamadi(format!(
            "Şablonda birden fazla kimlik sütunu var: {}",
            kimlikler.join(", ")
        )));
    }
    etiketleri_dogrula(&s.grup_etiketleri).map_err(eslestir)
}
