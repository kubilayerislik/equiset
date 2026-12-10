//! Yazma: iki sayfalı xlsx dışa aktarma.

use crate::{Cell, CoreError, VERSION, WorkbookInfo};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Workbook, Worksheet, XlsxError};

/// Önizleme sayfasının adı.
pub const SHEET_PREVIEW: &str = "Önizleme";
/// Parametreler sayfasının adı.
pub const SHEET_PARAMS: &str = "Parametreler";

/// Dışa aktarma üst verisi; oluşturulma tarihi sabitlenebilir.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportMeta {
    pub input_name: String,
    /// Oluşturulma zamanı (UTC, Unix epoch'tan milisaniye).
    pub created_at_unix_ms: i64,
}

fn yazilamadi(e: XlsxError) -> CoreError {
    CoreError::Yazilamadi(e.to_string())
}

fn hucre_yaz(ws: &mut Worksheet, r: u32, c: u16, h: &Cell) -> Result<(), XlsxError> {
    match h {
        Cell::Empty => {}
        Cell::String(s) | Cell::DateTimeIso(s) | Cell::DurationIso(s) | Cell::Error(s) => {
            ws.write_string(r, c, s)?;
        }
        Cell::Float(f) | Cell::DateTime(f) => {
            ws.write_number(r, c, *f)?;
        }
        Cell::Int(i) => {
            ws.write_number(r, c, *i as f64)?;
        }
        Cell::Bool(b) => {
            ws.write_boolean(r, c, *b)?;
        }
    }
    Ok(())
}

/// Yalnızca prototip; Faz 2'de kaldırılacak.
///
/// İki sayfalı bir xlsx üretir: `Önizleme` (ilk sayfanın önizlemesi; sayfa
/// yoksa boş) ve `Parametreler` (`Ayar | Değer` başlığı, araç sürümü, girdi
/// adı, sayfa sayısı).
///
/// Hücre yazımı: `String` -> metin; `Float` -> sayı; `Int` -> sayı (`f64`'e
/// çevrilir, okurken `Float` dönebilir); `Bool` -> mantıksal; `Empty` ->
/// atlanır; `DateTime(f64)` -> ham seri sayı (Faz 0'da tarih biçimi yok);
/// `DateTimeIso`, `DurationIso` ve `Error` -> metin.
///
/// Oluşturulma tarihi `meta.created_at_unix_ms`'ten (UTC) gelir; aynı girdi ve
/// meta aynı baytları verir. Aralık dışı tarih `Yazilamadi` döner.
pub fn export(info: &WorkbookInfo, meta: &ExportMeta) -> Result<Vec<u8>, CoreError> {
    let tarih = ExcelDateTime::from_timestamp(meta.created_at_unix_ms.div_euclid(1000))
        .map_err(yazilamadi)?;
    let mut wb = Workbook::new();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));

    let ws = wb.add_worksheet();
    ws.set_name(SHEET_PREVIEW).map_err(yazilamadi)?;
    if let Some(sayfa) = info.sheets.first() {
        for (r, satir) in sayfa.preview.iter().enumerate() {
            for (c, h) in satir.iter().enumerate() {
                let (r, c) = (
                    u32::try_from(r).map_err(|e| CoreError::Yazilamadi(e.to_string()))?,
                    u16::try_from(c).map_err(|e| CoreError::Yazilamadi(e.to_string()))?,
                );
                hucre_yaz(ws, r, c, h).map_err(yazilamadi)?;
            }
        }
    }

    let ws = wb.add_worksheet();
    let mut params = || -> Result<(), XlsxError> {
        ws.set_name(SHEET_PARAMS)?;
        ws.write_string(0, 0, "Ayar")?;
        ws.write_string(0, 1, "Değer")?;
        ws.write_string(1, 0, "Araç sürümü")?;
        ws.write_string(1, 1, VERSION)?;
        ws.write_string(2, 0, "Girdi dosyası")?;
        ws.write_string(2, 1, &meta.input_name)?;
        ws.write_string(3, 0, "Sayfa sayısı")?;
        ws.write_number(3, 1, info.sheets.len() as f64)?;
        Ok(())
    };
    params().map_err(yazilamadi)?;

    wb.save_to_buffer().map_err(yazilamadi)
}
