//! Kodlama: kategorik düzeyler ve (sonraki görevlerde) tasarım matrisi.

pub mod levels;

pub use levels::{DUZEY_DIGER, DUZEY_EKSIK, LevelTable, build_levels, level_key, rare_suggestion};
