//! Şema: hücre değerlerinin yorumlanması ve sütun türü çıkarımı.

pub mod suggest;
pub mod value;

pub use suggest::{ColumnSchema, SheetSchema, analyze_sheet, suggest};
pub use value::{Value, interpret, iso_to_serial};
