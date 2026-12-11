//! Sınırı geçen JSON'ların TypeScript tiplerini `web/src/tipler/cekirdek/`'e üretir.
//! Çalıştırma: `pnpm tipler` (= `cargo test -p equiset-core --features ts --test ts_tipleri`).
//! Üretilen dosyalar depodadır; CI yeniden üretip `git diff --exit-code` ile denetler.
#![cfg(feature = "ts")]

use equiset_core::{AllocationConfig, BalanceReport, KriterOzeti, SheetSchema, Uyari};
use std::path::PathBuf;
use std::sync::Once;
use ts_rs::{Config, TS};

fn dizin() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/src/tipler/cekirdek")
}

static URET: Once = Once::new();

/// Tipleri (bağımlılıklarıyla) bir kez yazar. `large_int` varsayılanı (`bigint`) bırakılır:
/// 64 bitlik her alan `#[ts(type = ...)]` ile açıkça işaretlenmelidir (bkz. `bigint_yok`).
fn uret() {
    URET.call_once(|| {
        let d = dizin();
        if d.exists() {
            std::fs::remove_dir_all(&d).unwrap();
        }
        let cfg = Config::new().with_out_dir(&d);
        AllocationConfig::export_all(&cfg).unwrap();
        SheetSchema::export_all(&cfg).unwrap();
        BalanceReport::export_all(&cfg).unwrap();
        Uyari::export_all(&cfg).unwrap();
        KriterOzeti::export_all(&cfg).unwrap();
    });
}

fn oku(ad: &str) -> String {
    uret();
    std::fs::read_to_string(dizin().join(ad)).unwrap_or_else(|e| panic!("{ad}: {e}"))
}

#[test]
fn tipler_uretilir() {
    for ad in [
        "AllocationConfig",
        "ColumnSpec",
        "LevelMerge",
        "Role",
        "OndalikAyirici",
        "AcceptanceProb",
        "MissingMethod",
        "SheetSchema",
        "ColumnSchema",
        "OndalikCikarim",
        "Ayirici",
        "BalanceReport",
        "GenelSatir",
        "RaporSatiri",
        "SatirTuru",
        "Ozet",
        "TestSonucu",
        "TestTuru",
        "Uyari",
        "YinelenenDeger",
        "KriterOzeti",
    ] {
        assert!(!oku(&format!("{ad}.ts")).is_empty(), "{ad}");
    }
}

#[test]
fn tohum_metin_zaman_sayi() {
    let t = oku("AllocationConfig.ts");
    assert!(t.contains("seed: string"), "{t}");
    assert!(t.contains("created_at_unix_ms: number"), "{t}");
    assert!(t.contains("p_a: AcceptanceProb"), "{t}");
    let p = oku("AcceptanceProb.ts");
    assert!(p.contains("\"0.05\"") && p.contains("\"0.001\""), "{p}");
}

#[test]
fn bigint_yok() {
    uret();
    for e in std::fs::read_dir(dizin()).unwrap() {
        let yol = e.unwrap().path();
        let t = std::fs::read_to_string(&yol).unwrap();
        assert!(!t.contains("bigint"), "{}: {t}", yol.display());
    }
}
