//! Sonuç dosyasında sayfaları bulma (spec §4.2, §4.5).
//!
//! Parametreler sayfası içeriğinden tanınır: A sütununda `bicim_surumu` ve
//! `yapilandirma_json_N` satırları (v0.1.0–v0.3.0 dosyalarının hepsinde ikisi de var);
//! önce varsayılan adlı sayfa, sonra bütün sayfalar denenir. Öteki sayfalar görevle aranır:
//! eşlemedeki ad → Türkçe varsayılan ad → İngilizce varsayılan ad.

use calamine::{Data, Reader, Xlsx};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Seek};

use crate::CoreError;
use crate::io::parametreler::PARCA_ONEKI;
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
    /// Analiz dosyasının sayfaları (v0.5.0, Görev 20d). Analiz dosyasının Parametreler sayfası
    /// `Parametreler` görevidir. Sonuç dosyası bu görevleri yazmaz (`io::sonuc::sayfa_adlari`).
    AnalizOzet,
    AnalizAyrilma,
    AnalizDenge,
    AnalizTabakalar,
    AnalizDagilim,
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
            SayfaGorevi::AnalizOzet => a.ozet,
            SayfaGorevi::AnalizAyrilma => a.ayrilma,
            SayfaGorevi::AnalizDenge => a.analiz_denge,
            SayfaGorevi::AnalizTabakalar => a.tabakalar,
            SayfaGorevi::AnalizDagilim => a.dagilim,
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

/// `SAYFA_YOK` (spec §4.5): `sayfa` aranan ilk addır (eşlemedeki ad ya da Türkçe varsayılan
/// ad); `denenen` görevin iki dildeki varsayılan adıdır, Türkçe önce. Arayüz iletide iki
/// varsayılan adı kendi dili önce yazar; eşlemedeki ad iletiye girmez.
impl From<SayfaBulunamadi> for CoreError {
    fn from(e: SayfaBulunamadi) -> Self {
        let varsayilan = aday_adlar(e.gorev, None);
        CoreError::SayfaYok {
            sayfa: e
                .denenen
                .into_iter()
                .next()
                .unwrap_or_else(|| varsayilan[0].clone()),
            denenen: varsayilan,
        }
    }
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

/// Sayfa Parametreler yapısında mı: A sütununda tam olarak `bicim_surumu` ve
/// `yapilandirma_json_` ile başlayan en az bir hücre var.
fn parametreler_yapisi<R: Read + Seek>(kitap: &mut Xlsx<R>, ad: &str) -> bool {
    let Ok(aralik) = kitap.worksheet_range(ad) else {
        return false;
    };
    let (Some((ilk, bas_sutun)), Some((son, _))) = (aralik.start(), aralik.end()) else {
        return false;
    };
    if bas_sutun != 0 {
        return false;
    }
    let (mut surum, mut parca) = (false, false);
    for satir in ilk..=son {
        if let Some(Data::String(a)) = aralik.get_value((satir, 0)) {
            surum |= a == BICIM_ANAHTARI;
            parca |= a.starts_with(PARCA_ONEKI);
        }
        if surum && parca {
            return true;
        }
    }
    false
}

/// Parametreler sayfasının adı (spec §4.2). Önce varsayılan adlar (Türkçe, İngilizce)
/// denenir; bulunan sayfa ancak Parametreler yapısındaysa (`parametreler_yapisi`) kabul
/// edilir ve tarama yapılmaz. İkisi de uymazsa bütün sayfalar kitap sırasıyla taranır
/// (kullanıcı sayfanın adını değiştirmiş olabilir): yapıya uyan tek sayfa alınır; birden çok
/// sayfa uyuyorsa dosya `ParametrelerBirdenCok` ile reddedilir, ilk uyan seçilmez (proje
/// sahibi, 25 Aralık 2026). Böylece önce gelen bir veri sayfasındaki işaretler gerçek
/// Parametreler sayfasını gölgelemez.
///
/// Hiçbir sayfa uymuyor ama "Parametreler" adlı bir sayfa varsa o sayfanın adı döner:
/// okuyucu v0.3.1'deki gibi o sayfayı okur ve eksik parçayı kendi ayrıntısıyla söyler (Görev 3
/// gözden geçirmesi M-1; "sayfa yok" demez). "Parameters" adı geri dönüşe girmez, v0.3.1 o
/// adı tanımıyordu (proje sahibi, 26 Aralık 2026). Geri dönüş de yoksa
/// `ParametrelerOkunamadi`; ileti iki dildeki varsayılan adı, ayrıntının dilininki önce olmak
/// üzere söyler (spec §4.5).
pub fn parametreler_sayfasi<R: Read + Seek>(kitap: &mut Xlsx<R>) -> Result<String, CoreError> {
    let adlar = kitap.sheet_names();
    let denenen = aday_adlar(SayfaGorevi::Parametreler, None);
    for ad in &denenen {
        if adlar.contains(ad) && parametreler_yapisi(kitap, ad) {
            return Ok(ad.clone());
        }
    }
    let mut uyanlar: Vec<String> = Vec::new();
    for ad in &adlar {
        if parametreler_yapisi(kitap, ad) {
            uyanlar.push(ad.clone());
        }
    }
    if uyanlar.len() > 1 {
        return Err(CoreError::ParametrelerBirdenCok { sayfalar: uyanlar });
    }
    if let Some(ad) = uyanlar.pop() {
        return Ok(ad);
    }
    let v031_adi = SayfaGorevi::Parametreler.varsayilan_ad(Dil::Tr);
    if let Some(ad) = adlar.iter().find(|a| *a == v031_adi) {
        return Ok(ad.clone());
    }
    Err(CoreError::ParametrelerOkunamadi(
        crate::error::Ayrinti::metinden("parametreler_sayfasi_yok", |t| {
            let mut sirali = denenen.clone();
            sirali.sort_by_key(|a| *a != t.sayfa.parametreler);
            let liste = sirali
                .iter()
                .map(|a| format!("\"{a}\""))
                .collect::<Vec<_>>()
                .join(" / ");
            (t.ayrinti.parametreler_sayfasi_yok)(&liste, BICIM_ANAHTARI, PARCA_ONEKI)
        }),
    ))
}
