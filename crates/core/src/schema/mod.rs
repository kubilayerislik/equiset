//! Şema: hücre değerlerinin yorumlanması ve sütun türü çıkarımı.

pub mod value;

pub use value::{Value, interpret, iso_to_serial};
