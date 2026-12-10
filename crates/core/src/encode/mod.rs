//! Kodlama: kategorik düzeyler ve tasarım matrisi.

pub mod levels;
pub mod matrix;

pub use levels::{DUZEY_DIGER, DUZEY_EKSIK, LevelTable, build_levels, level_key, rare_suggestion};
pub use matrix::{EncodedColumn, EncodedMatrix, VariableEncoding, encode};
