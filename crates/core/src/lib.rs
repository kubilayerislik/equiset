//! Equiset çekirdeği: saf Rust, ağ ve dosya erişimi yok.

pub mod analiz;
pub mod apa;
pub mod balance;
pub mod cell;
pub mod config;
pub mod encode;
pub mod error;
pub mod esik;
pub mod io;
pub mod kalan;
pub mod kriter;
pub mod linalg;
pub mod math;
pub mod metin;
pub mod ozet;
pub mod rerand;
mod rng;
pub mod sablon;
pub mod schema;
pub mod sonlu;
pub mod strata;
pub mod tohum;
pub mod uyari;

pub use balance::{
    BalanceReport, GenelSatir, GostergeSatiri, Ozet, PERMUTASYON_SAYISI, RaporSatiri, SMD_ESIGI,
    SatirTuru, TestSonucu, TestTuru, denge_raporu, smd_isaretli,
};
pub use cell::{Cell, SheetInfo, WorkbookInfo};
pub use config::{
    AcceptanceProb, Alfa, AllocationConfig, CREATED_AT_ARALIGI, ColumnSpec, GRUP_ETIKETI_SINIRI,
    LevelMerge, MissingMethod, OndalikAyirici, Role, Tur, VARSAYILAN_ETIKETLER_EN,
    VARSAYILAN_ETIKETLER_TR, YASAK_GRUP_ADLARI, dile_uyan_etiketler, etiketleri_dogrula,
    varsayilan_cift, varsayilan_etiketler,
};
pub use encode::{
    Duzey, EncodedColumn, EncodedMatrix, LevelTable, VariableEncoding, build_levels, encode,
    encode_surumle, level_key, level_key_surumle, rare_suggestion,
};
pub use error::{Ayrinti, CoreError, HATA_KODLARI, HataAlanlari};
pub use esik::GostergeTuru;
pub use io::sonuc::{
    BICIM_SURUMU, JSON_HUCRE_SINIRI, SAYFA_DENGE, SAYFA_PARAMETRELER, sayi_metni, sonuc_yaz,
};
pub use io::{
    EXCEL_HUCRE_SINIRI, PREVIEW_ROWS, ParsedRow, ParsedSheet, SonucParametreleri, inspect,
    parametreler_oku, parse_sheet, sutun_harfi,
};
pub use kalan::{KalanKisi, KalanKisiIstegi, kalan_kisi};
pub use kriter::{AZAMI_DEGISKEN, AZAMI_HUCRE, Grup, Kriter, KriterOzeti};
pub use metin::{Dil, Metinler};
pub use ozet::{SutunOzeti, VeriOzetleri, girdi_ozeti, veri_ozetleri};
pub use rerand::{AZAMI_CEKIM, Allocation, AllocationResult, Allocator, Progress, alfa_ile};
pub use sablon::{
    BulunamayanDuzey, EslesenSutun, EslesmeDurumu, KimlikCakismasi, SABLON_SURUMU, Sablon,
    SablonEslesmesi, SablonSutunu, sablon_eslestir, sablon_oku, sablon_yaz,
};
pub use schema::{
    Ayirici, ColumnSchema, OndalikCikarim, SayiBicimi, SheetSchema, Value, analyze_sheet,
    interpret, interpret_with, iso_to_serial, ondalik_cikar, sayi_bicimi, sayi_metni_coz, suggest,
};
pub use sonlu::{sonlu_denetle, sonlu_denetle_yapili};
pub use strata::{Birlesme, StrataPlan, Tabaka, TabakaEtiketi, tabakalari_kur};
pub use tohum::{tohum_coz, tohum_metni};
pub use uyari::{Uyari, YinelenenDeger};

/// Çekirdek sürümü (Cargo paket sürümü).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surum_cargo_ile_ayni() {
        assert_eq!(VERSION, "0.4.0");
    }
}
