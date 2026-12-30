//! Girdi/çıktı: okuma (`read`, `parse`) ve sonuç dosyası (`sonuc`).

pub(crate) mod eski;
pub mod parametreler;
pub mod parse;
pub mod read;
pub mod sayfa;
pub mod sonuc;

pub use parametreler::{SonucParametreleri, parametreler_oku};
pub use parse::{EXCEL_HUCRE_SINIRI, ParsedRow, ParsedSheet, parse_sheet, sutun_harfi};
pub use read::{PREVIEW_ROWS, inspect};
