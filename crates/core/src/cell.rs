//! Hücre ve çalışma kitabı tipleri; hücreler ham türüyle taşınır.

use serde::{Deserialize, Serialize};

/// Ham hücre değeri (calamine `Data` varyantlarının birebir karşılığı).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tur", content = "deger")]
pub enum Cell {
    Empty,
    String(String),
    Float(f64),
    Int(i64),
    Bool(bool),
    /// Excel seri tarih değeri.
    DateTime(f64),
    DateTimeIso(String),
    DurationIso(String),
    /// Hata metni (`#DIV/0!` gibi).
    Error(String),
}

/// Bir sayfanın özeti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SheetInfo {
    pub name: String,
    /// Kullanılan aralığın yüksekliği (başlık dahil).
    pub rows: u32,
    /// Kullanılan aralığın genişliği.
    pub cols: u32,
    /// Aralığın ilk `PREVIEW_ROWS` satırı.
    pub preview: Vec<Vec<Cell>>,
}

/// Okunan çalışma kitabı.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkbookInfo {
    pub sheets: Vec<SheetInfo>,
}
