//! Girdi/çıktı: okuma (`read`) ve yazma (`write`).

pub mod read;
pub mod write;

pub use read::{PREVIEW_ROWS, inspect};
pub use write::{ExportMeta, SHEET_PARAMS, SHEET_PREVIEW, export};
