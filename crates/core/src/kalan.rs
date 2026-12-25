//! Canlı kişi sayısı: `encode` ile aynı eksik veri kuralı, matris kurmadan.

use serde::{Deserialize, Serialize};

use crate::config::{ColumnSpec, MissingMethod};
use crate::encode::matrix::{ham_sutunlar, kisileri_ayir, sutunlari_denetle};
use crate::error::CoreError;
use crate::io::ParsedSheet;

/// `kalan_kisi` isteği (JS sınırı); bilinmeyen alan reddedilir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct KalanKisiIstegi {
    pub columns: Vec<ColumnSpec>,
    pub missing: MissingMethod,
}

/// Seçili sütunlarla atamaya girecek kişi sayısı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct KalanKisi {
    /// Atamaya girecek kişi sayısı.
    pub kalan: u32,
    /// Eksik veri nedeniyle dışarıda kalan kişi sayısı (`ExcludeRows`).
    pub eksik_nedeniyle: u32,
}

/// `encode`'un kişi seçimiyle aynı kuralı uygular: yalnızca dengelenen sütunlar sayılır;
/// `MeanIndicator`'da herkes kalır. Sütun/başlık uyuşmazlığı ve ondalık ayırıcı hataları
/// `encode` ile aynıdır. İstek kimlik sütununu taşımaz: kimlik sütunu dengelenmediği için
/// (yapılandırma kuralı) sayıma girmez.
pub fn kalan_kisi(
    sheet: &ParsedSheet,
    columns: &[ColumnSpec],
    missing: MissingMethod,
) -> Result<KalanKisi, CoreError> {
    sutunlari_denetle(sheet, columns)?;
    // Sayım yalnızca eksik olup olmamaya bakar; düzey kuralı sonucu değiştirmez.
    let ham = ham_sutunlar(sheet, columns, None, crate::io::sonuc::BICIM_SURUMU)?;
    let (kisiler, disarida) = kisileri_ayir(&ham.raws, sheet.rows.len(), missing);
    Ok(KalanKisi {
        kalan: kisiler.len() as u32,
        eksik_nedeniyle: disarida.len() as u32,
    })
}
