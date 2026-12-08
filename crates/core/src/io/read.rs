//! xlsx/xls/xlsb/ods okuma (calamine).

use crate::cell::{Cell, SheetInfo, WorkbookInfo};
use crate::error::CoreError;
use calamine::{Data, Reader, open_workbook_auto_from_rs};
use std::io::Cursor;

/// Önizlemede taşınan satır sayısı.
pub const PREVIEW_ROWS: usize = 20;

fn hucre(d: &Data) -> Cell {
    match d {
        Data::Empty => Cell::Empty,
        Data::String(s) => Cell::String(s.clone()),
        Data::Float(f) => Cell::Float(*f),
        Data::Int(i) => Cell::Int(*i),
        Data::Bool(b) => Cell::Bool(*b),
        Data::DateTime(t) => Cell::DateTime(t.as_f64()),
        Data::DateTimeIso(s) => Cell::DateTimeIso(s.clone()),
        Data::DurationIso(s) => Cell::DurationIso(s.clone()),
        Data::Error(e) => Cell::Error(e.to_string()),
    }
}

fn okunamadi(e: impl std::fmt::Display) -> CoreError {
    CoreError::Okunamadi(e.to_string())
}

/// Baytları çözümler (biçim otomatik tanınır) ve sayfa özetlerini döndürür.
pub fn inspect(bytes: &[u8]) -> Result<WorkbookInfo, CoreError> {
    if bytes.is_empty() {
        return Err(CoreError::BosDosya);
    }
    let mut kitap = open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(okunamadi)?;
    let mut sheets = Vec::new();
    for name in kitap.sheet_names() {
        let aralik = kitap.worksheet_range(&name).map_err(okunamadi)?;
        let (rows, cols) = aralik.get_size();
        let preview = aralik
            .rows()
            .take(PREVIEW_ROWS)
            .map(|satir| satir.iter().map(hucre).collect())
            .collect();
        sheets.push(SheetInfo {
            name,
            rows: u32::try_from(rows).map_err(okunamadi)?,
            cols: u32::try_from(cols).map_err(okunamadi)?,
            preview,
        });
    }
    Ok(WorkbookInfo { sheets })
}
