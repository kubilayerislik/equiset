//! Girdi/çıktı: okuma (`read`) ve yazma (`write`).

pub mod parse;
pub mod read;
pub mod sonuc;
pub mod write;

pub use parse::{ParsedRow, ParsedSheet, parse_sheet, sutun_harfi};
pub use read::{PREVIEW_ROWS, inspect};
pub use write::{ExportMeta, SHEET_PARAMS, SHEET_PREVIEW, export};
