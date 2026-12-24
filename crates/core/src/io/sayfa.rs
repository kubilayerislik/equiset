//! Sonuç dosyasında sayfaları bulma (spec §4.2, §4.5).
//!
//! Parametreler sayfası içeriğinden tanınır: A sütununda `bicim_surumu` geçen ilk sayfa
//! (v0.1.0–v0.3.0 dosyalarının hepsinde bu satır var). Öteki sayfalar görevle aranır:
//! eşlemedeki ad → Türkçe varsayılan ad → İngilizce varsayılan ad.

use calamine::{Data, Reader, Xlsx};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Seek};

use crate::CoreError;
use crate::metin::{Dil, SayfaAdlari};

/// Parametreler sayfasını tanıtan A sütunu anahtarı.
const BICIM_ANAHTARI: &str = "bicim_surumu";

/// Sonuç dosyasındaki bir sayfanın görevi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SayfaGorevi {
    Atama,
    Denge,
    Parametreler,
    ApaTr,
    ApaEn,
}

impl SayfaGorevi {
    /// Görevin bir dildeki varsayılan sayfa adı (`Metinler::sayfa`).
    pub fn varsayilan_ad(self, dil: Dil) -> &'static str {
        let a: &SayfaAdlari = &dil.metinler().sayfa;
        match self {
            SayfaGorevi::Atama => a.atama,
            SayfaGorevi::Denge => a.denge,
            SayfaGorevi::Parametreler => a.parametreler,
            SayfaGorevi::ApaTr => a.apa_tr,
            SayfaGorevi::ApaEn => a.apa_en,
        }
    }
}

/// Bir görevin sayfası bulunamadı; `denenen` aranan adlardır, arama sırasıyla ve her ad bir
/// kez (ileti dosyadaki adı ya da iki dildeki adı söyleyebilsin; spec §4.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SayfaBulunamadi {
    pub gorev: SayfaGorevi,
    pub denenen: Vec<String>,
}

/// Bir görev için denenecek adlar: eşlemedeki ad, Türkçe ad, İngilizce ad; yinelenmeden.
fn aday_adlar(gorev: SayfaGorevi, esleme: Option<&BTreeMap<SayfaGorevi, String>>) -> Vec<String> {
    let mut adlar: Vec<String> = Vec::new();
    let eslemedeki = esleme.and_then(|e| e.get(&gorev)).map(String::as_str);
    for ad in eslemedeki
        .into_iter()
        .chain([gorev.varsayilan_ad(Dil::Tr), gorev.varsayilan_ad(Dil::En)])
    {
        if !adlar.iter().any(|a| a == ad) {
            adlar.push(ad.to_string());
        }
    }
    adlar
}

/// Görevin sayfasının dosyadaki adı: eşlemedeki ad → Türkçe varsayılan ad → İngilizce
/// varsayılan ad sırasıyla, kitapta bulunan ilki.
pub fn sayfa_bul<R: Read + Seek>(
    kitap: &Xlsx<R>,
    gorev: SayfaGorevi,
    esleme: Option<&BTreeMap<SayfaGorevi, String>>,
) -> Result<String, SayfaBulunamadi> {
    let adlar = kitap.sheet_names();
    let denenen = aday_adlar(gorev, esleme);
    match denenen.iter().find(|d| adlar.contains(d)) {
        Some(ad) => Ok(ad.clone()),
        None => Err(SayfaBulunamadi { gorev, denenen }),
    }
}

/// Parametreler sayfasının adı: kitap sırasıyla, A sütununda tam olarak `bicim_surumu`
/// geçen ilk sayfa. Adına bakılmaz. Yoksa `ParametrelerOkunamadi`; ileti iki dildeki
/// varsayılan adı söyler.
pub fn parametreler_sayfasi<R: Read + Seek>(kitap: &mut Xlsx<R>) -> Result<String, CoreError> {
    for ad in kitap.sheet_names() {
        let Ok(aralik) = kitap.worksheet_range(&ad) else {
            continue;
        };
        let (Some((ilk, bas_sutun)), Some((son, _))) = (aralik.start(), aralik.end()) else {
            continue;
        };
        if bas_sutun != 0 {
            continue;
        }
        let var = (ilk..=son).any(|satir| {
            matches!(aralik.get_value((satir, 0)), Some(Data::String(a)) if a == BICIM_ANAHTARI)
        });
        if var {
            return Ok(ad);
        }
    }
    let denenen = aday_adlar(SayfaGorevi::Parametreler, None);
    Err(CoreError::ParametrelerOkunamadi(format!(
        "{} sayfası yok (A sütununda {BICIM_ANAHTARI} satırı olan sayfa yok)",
        denenen
            .iter()
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(" / ")
    )))
}
