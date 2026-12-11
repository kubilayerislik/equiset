//! Girdi/çıktı: okuma (`read`, `parse`) ve sonuç dosyası (`sonuc`).

pub mod parse;
pub mod read;
pub mod sonuc;

pub use parse::{EXCEL_HUCRE_SINIRI, ParsedRow, ParsedSheet, parse_sheet, sutun_harfi};
pub use read::{PREVIEW_ROWS, inspect};
