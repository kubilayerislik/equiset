//! Şema: hücre değerlerinin yorumlanması ve sütun türü çıkarımı.

pub mod suggest;
pub mod value;

pub use suggest::{ColumnSchema, SheetSchema, analyze_sheet, suggest};
pub use value::{
    Ayirici, OndalikCikarim, SayiBicimi, Value, interpret, interpret_with, iso_to_serial,
    ondalik_cikar, sayi_bicimi, sayi_metni_coz,
};
