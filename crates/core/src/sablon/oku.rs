//! Şablon okuma: JSON ya da sonuç xlsx'i. Sürüm 1 (v0.2.0–v0.3.0 şablonu, v0.1.0–v0.3.0 sonuç
//! dosyası) `io::eski`'nin tek rol çevirisinden geçer; türü bilinmeyen sütun `tur: None` kalır.

use std::collections::BTreeSet;

use super::{SABLON_SURUMU, Sablon};
use crate::config::{birlestirmeleri_dogrula, etiket_bicimini_dogrula};
use crate::error::{Ayrinti, ayrinti};
use crate::io::eski::{sablon_duzeylerini_cevir, v1_sablon, v1_sablon_json};
use crate::io::parametreler::{parametreler_coz, parametreler_ham};
use crate::{CoreError, Tur};

/// Alttaki kütüphanenin iletisiyle (iki dilde aynı) `SablonOkunamadi`.
fn okunamadi(m: impl std::fmt::Display) -> CoreError {
    CoreError::SablonOkunamadi(Ayrinti::ham(m))
}

/// Metin kümesinden kurulan ayrıntıyla `SablonOkunamadi`.
fn gecersiz(a: Ayrinti) -> CoreError {
    CoreError::SablonOkunamadi(a)
}

/// Doğrulama hatalarını `SablonOkunamadi`'ya çevirir (ayrıntı ve anahtarı aynı kalır).
fn eslestir(e: CoreError) -> CoreError {
    match e {
        CoreError::GecersizYapilandirma(m) => CoreError::SablonOkunamadi(m),
        CoreError::BicimSurumuYeni { surum, desteklenen } => {
            CoreError::SablonSurumuYeni { surum, desteklenen }
        }
        CoreError::ParametrelerOkunamadi(m) => CoreError::SablonOkunamadi(m),
        diger => diger,
    }
}

/// `PK\x03\x04` ile başlıyorsa sonuç xlsx'inden, değilse JSON'dan şablon okur.
pub fn sablon_oku(bytes: &[u8]) -> Result<Sablon, CoreError> {
    let sablon = if bytes.starts_with(b"PK\x03\x04") {
        xlsx_oku(bytes)?
    } else {
        json_oku(bytes)?
    };
    dogrula(&sablon)?;
    Ok(sablon)
}

/// Sonuç xlsx'i: sürüm 1'in `config`'i doğrudan şablona çevrilir (Parametreler okuyucusunun
/// `unused` → `kullanilamaz` çevirisine uğramaz); sürüm 2–3'te yapılandırma ve α olduğu gibi
/// geçer. Sürüm 1–2'nin metin düzeyleri `parametreler_ham`'da işaretli düzeye çevrilmiştir.
/// Dosyanın dili şablona geçmez (spec §4.1).
fn xlsx_oku(bytes: &[u8]) -> Result<Sablon, CoreError> {
    let (surum, mut deger) = parametreler_ham(bytes).map_err(eslestir)?;
    if surum == 1 {
        let config = deger
            .get_mut("config")
            .map(serde_json::Value::take)
            .ok_or_else(|| gecersiz(ayrinti!(config_yok)))?;
        return v1_sablon(config);
    }
    let p = parametreler_coz(deger).map_err(eslestir)?;
    Ok(Sablon::yapilandirmadan(&p.config, p.config.alfa))
}

fn json_oku(bytes: &[u8]) -> Result<Sablon, CoreError> {
    let metin = std::str::from_utf8(bytes).map_err(okunamadi)?;
    let metin = metin.strip_prefix('\u{FEFF}').unwrap_or(metin);
    let mut deger: serde_json::Value = serde_json::from_str(metin).map_err(okunamadi)?;
    let surum = deger
        .get("sablon_surumu")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| gecersiz(ayrinti!(sablon_surumu_yok)))?;
    if surum > u64::from(SABLON_SURUMU) {
        return Err(CoreError::SablonSurumuYeni {
            surum: u32::try_from(surum).unwrap_or(u32::MAX),
            desteklenen: SABLON_SURUMU,
        });
    }
    if matches!(surum, 1 | 2) {
        sablon_duzeylerini_cevir(&mut deger);
    }
    match surum {
        1 => v1_sablon_json(deger),
        2 | 3 => serde_json::from_value(deger).map_err(okunamadi),
        _ => Err(gecersiz(ayrinti!(gecersiz_sablon_surumu(surum)))),
    }
}

/// Başlıklar tekil (kırpılmış), birleştirmeler ve etiketler geçerli; tür ve dengeleme alanları
/// yapılandırmanın kurallarına uyar (`AllocationConfig::dogrula`); kimlik başlığı sütunlarda
/// bulunur, dengelenmez ve orantılı dağıtılmaz.
fn dogrula(s: &Sablon) -> Result<(), CoreError> {
    let mut gorulen = BTreeSet::new();
    for c in &s.sutunlar {
        let baslik = c.baslik.trim();
        if !gorulen.insert(baslik) {
            return Err(gecersiz(ayrinti!(baslik_yinelenmis(baslik))));
        }
        if c.esit_dagit && c.tur != Some(Tur::Secenek) {
            return Err(gecersiz(ayrinti!(orantili_secenekli_olmali(&c.baslik))));
        }
        if c.esit_dagit && !c.dengelensin {
            return Err(gecersiz(ayrinti!(orantili_dengelenmeli(&c.baslik))));
        }
        if c.dengelensin && matches!(c.tur, None | Some(Tur::Kullanilamaz)) {
            return Err(gecersiz(ayrinti!(turu_bilinmeyen_dengelenemez(&c.baslik))));
        }
        birlestirmeleri_dogrula(&c.baslik, &c.birlestirmeler).map_err(eslestir)?;
    }
    if let Some(k) = &s.kimlik_sutunu {
        let Some(c) = s.sutunlar.iter().find(|c| c.baslik.trim() == k.trim()) else {
            return Err(gecersiz(ayrinti!(kimlik_listede_yok(k))));
        };
        if c.dengelensin {
            return Err(gecersiz(ayrinti!(kimlik_dengelenemez(&c.baslik))));
        }
    }
    // Yasaklı grup adı burada reddedilmez: ayarlar yüklenir, adı Gruplar adımı gösterir.
    etiket_bicimini_dogrula(&s.grup_etiketleri).map_err(eslestir)
}
