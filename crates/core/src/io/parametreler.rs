//! Sonuç xlsx'inin Parametreler sayfasındaki makine JSON'unu okuyan ortak işlev
//! (ayar şablonu içe aktarma ve Faz 4 kullanır).

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Cursor;

use crate::error::ayrinti;
use crate::io::eski::{sonuc_duzeylerini_cevir, v1_yapilandirma};
use crate::io::sayfa::{SayfaGorevi, parametreler_sayfasi};
use crate::io::sonuc::{AtamaSutunlari, BICIM_SURUMU};
use crate::{
    Allocation, AllocationConfig, CoreError, KriterOzeti, StrataPlan, Uyari, VariableEncoding,
    VeriOzetleri,
};

pub(crate) const PARCA_ONEKI: &str = "yapilandirma_json_";

/// Parametreler sayfasındaki makine JSON'u; `sonuc.rs` `YapilandirmaJson`'un sahipli aynası
/// (aynı alan adları ve sırası).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SonucParametreleri {
    pub bicim_surumu: u32,
    /// Sayfa görevi → dosyadaki ad (sürüm 3; spec §4.2). Eski dosyalarda boş: okuyucu doğrudan
    /// iki dildeki varsayılan adları dener.
    #[serde(default)]
    pub sayfalar: BTreeMap<SayfaGorevi, String>,
    pub config: AllocationConfig,
    pub kriter: KriterOzeti,
    pub atama: Allocation,
    pub plan: StrataPlan,
    pub girdi_sha256: String,
    pub veri_ozetleri: VeriOzetleri,
    pub atama_sutunlari: AtamaSutunlari,
    pub atama_basliklari: Vec<String>,
    pub degiskenler: Vec<VariableEncoding>,
    pub uyarilar: Vec<Uyari>,
}

fn okunamadi(m: impl std::fmt::Display) -> CoreError {
    CoreError::ParametrelerOkunamadi(crate::error::Ayrinti::ham(m))
}

/// Parametreler sayfasında `yapilandirma_json_1`, `_2`, … parçalarını (C sütunu) sırayla,
/// arasına bir şey eklemeden birleştirip çözer.
pub fn parametreler_oku(xlsx: &[u8]) -> Result<SonucParametreleri, CoreError> {
    let (surum, mut deger) = parametreler_ham(xlsx)?;
    if surum == 1 {
        // Sürüm 1 (`role` alanlı) yapılandırma tek çeviriden geçer (spec §5); diğer alanlar
        // bugünkü tiplerle okunur.
        let eski = deger
            .get_mut("config")
            .map(serde_json::Value::take)
            .ok_or_else(|| CoreError::ParametrelerOkunamadi(ayrinti!(config_yok)))?;
        let config = v1_yapilandirma(eski)?;
        deger["config"] = serde_json::to_value(config).map_err(okunamadi)?;
    }
    parametreler_coz(deger)
}

/// Bugünkü biçimdeki (sürüm 1 çevrilmiş, sürüm 2 ya da 3) makine JSON'unu çözer.
pub(crate) fn parametreler_coz(deger: serde_json::Value) -> Result<SonucParametreleri, CoreError> {
    serde_json::from_value(deger).map_err(okunamadi)
}

/// Parametreler sayfasının makine JSON'u ve `bicim_surumu`'su. Sayfa adıyla değil içeriğiyle
/// bulunur (`parametreler_sayfasi`; spec §4.2). Sürüm 1–2'nin Türkçe makine değerleri
/// (`Diğer`, `Eksik`, `DOĞRU`, `YANLIŞ`, tabaka etiketleri) sürüm 3'ün yapısına çevrilmiş döner
/// (`sonuc_duzeylerini_cevir`); sürüm 1'in `role` alanlı `config`'i çevrilmez.
/// Desteklenenden yeni sürüm `BicimSurumuYeni`; 0 ve negatif sürüm `ParametrelerOkunamadi`.
pub(crate) fn parametreler_ham(xlsx: &[u8]) -> Result<(u32, serde_json::Value), CoreError> {
    let okunamadi_m = CoreError::ParametrelerOkunamadi;
    let mut kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx))
        .map_err(|e: calamine::XlsxError| okunamadi_m(ayrinti!(dosya_acilamadi(&e.to_string()))))?;
    let ad = parametreler_sayfasi(&mut kitap)?;
    let aralik = kitap
        .worksheet_range(&ad)
        .map_err(|e| okunamadi_m(ayrinti!(sayfa_okunamadi(&ad, &e.to_string()))))?;

    let mut parcalar: BTreeMap<u32, String> = BTreeMap::new();
    if let (Some((ilk, _)), Some((son, _))) = (aralik.start(), aralik.end()) {
        for satir in ilk..=son {
            let Some(Data::String(a)) = aralik.get_value((satir, 0)) else {
                continue;
            };
            let Some(no) = a.strip_prefix(PARCA_ONEKI) else {
                continue;
            };
            let no: u32 = no
                .parse()
                .map_err(|_| okunamadi_m(ayrinti!(gecersiz_parca_adi(a.as_str()))))?;
            let Some(Data::String(metin)) = aralik.get_value((satir, 2)) else {
                return Err(okunamadi_m(ayrinti!(parca_metin_degil(a.as_str()))));
            };
            if parcalar.insert(no, metin.clone()).is_some() {
                return Err(okunamadi_m(ayrinti!(parca_yinelenmis(a.as_str()))));
            }
        }
    }
    if parcalar.is_empty() {
        return Err(okunamadi_m(ayrinti!(parca_yok)));
    }
    for (beklenen, (&no, _)) in (1u32..).zip(parcalar.iter()) {
        if no != beklenen {
            return Err(okunamadi_m(ayrinti!(parca_eksik(&format!(
                "{PARCA_ONEKI}{beklenen}"
            )))));
        }
    }
    let tam: String = parcalar.into_values().collect();

    let mut deger: serde_json::Value = serde_json::from_str(&tam).map_err(okunamadi)?;
    let alan = deger.get("bicim_surumu");
    if let Some(eksi) = alan.and_then(serde_json::Value::as_i64).filter(|s| *s <= 0) {
        // Yayımlanmış hiçbir sürüm 0 ya da negatif yazmadı (spec §4.1).
        return Err(CoreError::ParametrelerOkunamadi(ayrinti!(
            gecersiz_bicim_surumu(eksi)
        )));
    }
    let surum = alan
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| okunamadi_m(ayrinti!(bicim_surumu_yok)))?;
    if surum > u64::from(BICIM_SURUMU) {
        return Err(CoreError::BicimSurumuYeni {
            surum: u32::try_from(surum).unwrap_or(u32::MAX),
            desteklenen: BICIM_SURUMU,
        });
    }
    if surum < 3 {
        sonuc_duzeylerini_cevir(&mut deger);
    }
    // `1 <= surum <= BICIM_SURUMU`: u32'ye sığar.
    Ok((surum as u32, deger))
}
