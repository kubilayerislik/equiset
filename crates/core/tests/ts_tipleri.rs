//! Sınırı geçen JSON'ların TypeScript tiplerini `web/src/tipler/cekirdek/`'e üretir.
//! Çalıştırma: `pnpm tipler` (= `cargo test -p equiset-core --features ts --test ts_tipleri`).
//! Üretilen dosyalar depodadır; CI yeniden üretip `git diff --exit-code` ile denetler.
#![cfg(feature = "ts")]

use equiset_core::apa::{ApaBicimi, ApaTablosu, GrafikDegeri};
use equiset_core::{
    AllocationConfig, BalanceReport, HATA_KODLARI, HataAlanlari, KalanKisi, KalanKisiIstegi,
    KriterOzeti, Sablon, SablonEslesmesi, SheetSchema, Uyari,
};
use std::path::PathBuf;
use std::sync::Once;
use ts_rs::{Config, TS};

fn dizin() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/src/tipler/cekirdek")
}

/// `HataKodu` birleşimi: çekirdeğin kodları, sonra WASM'a özgü `GECERSIZ_DURUM`.
fn hata_kodu_ts() -> String {
    let kodlar: Vec<String> = HATA_KODLARI
        .iter()
        .chain(std::iter::once(&"GECERSIZ_DURUM"))
        .map(|k| format!("\"{k}\""))
        .collect();
    format!("{BASLIK}\nexport type HataKodu = {};\n", kodlar.join(" | "))
}

/// Üretilen her dosyanın ilk satırı.
const BASLIK: &str =
    "// Otomatik üretilir (`pnpm tipler`, crates/core/tests/ts_tipleri.rs); elle düzenlemeyin.\n";

/// ts-rs dosyalarının başına Türkçe başlık satırını ekler.
fn basliklari_ekle(d: &std::path::Path) {
    for g in std::fs::read_dir(d).unwrap() {
        let yol = g.unwrap().path();
        if yol.extension().is_some_and(|e| e == "ts") {
            let icerik = std::fs::read_to_string(&yol).unwrap();
            if !icerik.starts_with(BASLIK) {
                std::fs::write(&yol, format!("{BASLIK}{icerik}")).unwrap();
            }
        }
    }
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
        KalanKisi::export_all(&cfg).unwrap();
        KalanKisiIstegi::export_all(&cfg).unwrap();
        Sablon::export_all(&cfg).unwrap();
        SablonEslesmesi::export_all(&cfg).unwrap();
        ApaBicimi::export_all(&cfg).unwrap();
        ApaTablosu::export_all(&cfg).unwrap();
        GrafikDegeri::export_all(&cfg).unwrap();
        HataAlanlari::export_all(&cfg).unwrap();
        std::fs::write(d.join("HataKodu.ts"), hata_kodu_ts()).unwrap();
        basliklari_ekle(&d);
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
        "Tur",
        "Alfa",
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
        "KalanKisi",
        "KalanKisiIstegi",
        "Sablon",
        "SablonSutunu",
        "SablonEslesmesi",
        "EslesenSutun",
        "EslesmeDurumu",
        "BulunamayanDuzey",
        "KimlikCakismasi",
        "ApaBicimi",
        "ApaTablosu",
        "ApaSatiri",
        "Parca",
        "GrafikDegeri",
        "HataKodu",
        "HataAlanlari",
        "GostergeTuru",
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

#[test]
fn hata_alanlari_bicimi() {
    let t = oku("HataAlanlari.ts");
    for alan in [
        "satir: number | null",
        "sutun: string | null",
        "ornekler: Array<string>",
        "n_t: number | null",
        "n_c: number | null",
        "n: number | null",
        "sayfa: string | null",
        "denenen: Array<string>",
        "ayrinti_anahtari: string | null",
        "gosterge: GostergeTuru | null",
        "sinir: number | null",
        "a: number | null",
    ] {
        assert!(t.contains(alan), "{alan}: {t}");
    }
    let g = oku("GostergeTuru.ts");
    for alan in ["\"eksik\"", "{ \"secenek\": Duzey }"] {
        assert!(g.contains(alan), "{alan}: {g}");
    }
}

#[test]
fn hata_kodu_birligi() {
    let t = oku("HataKodu.ts");
    for k in HATA_KODLARI {
        assert!(t.contains(&format!("\"{k}\"")), "{k}: {t}");
    }
    assert!(t.trim_end().ends_with("| \"GECERSIZ_DURUM\";"), "{t}");
}
