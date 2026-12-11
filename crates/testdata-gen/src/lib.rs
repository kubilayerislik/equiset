//! Equiset için sentetik xlsx test verisi üreteci.
//!
//! Aynı tohum ve aynı sürüm, bayt düzeyinde aynı dosyaları üretir.

mod dosyalar;
mod iptal;

use std::error::Error;
use std::path::{Path, PathBuf};

/// Üretimin sabit tohumu. Dosya başına tohum: `TOHUM ^ dosya_sirasi`.
pub const TOHUM: u64 = 0x0045_5155_4953_4554; // "EQUISET" (ASCII)

/// Uçtan uca iptal testinin tohumu: `iptal-uzun.xlsx` girdisiyle yerel çekirdekte
/// en az `IPTAL_EN_AZ_CEKIM` çekim gerektirir (`tests/iptal.rs` sabitler).
pub const T_IPTAL: u64 = 4;

/// `T_IPTAL` ile p_a 0,001'de gereken en az çekim sayısı.
pub const IPTAL_EN_AZ_CEKIM: u64 = 3_000;

/// `T_IPTAL` ile yerel çekirdekte kabul edilen çekimin sayısı (`tests/iptal.rs` sabitler);
/// e2e "iptalden sonra aynı sonuç" testi tarayıcıda aynı sayıyı bekler.
pub const IPTAL_CEKIM: u64 = 3_878;

pub use iptal::{IPTAL_KISI, IPTAL_SUTUN};

/// Her dosyanın ilk sayfasının ilk satırında beklenen başlıklar (tek kaynak:
/// üretici de aynı listeyi kullanır). İlk sayfası boş olan dosyalar için boş liste.
pub fn beklenen_basliklar() -> Vec<(&'static str, Vec<&'static str>)> {
    dosyalar::tanimlar()
        .into_iter()
        .map(|t| (t.ad, t.basliklar))
        .collect()
}

/// `hedef` dizinine 13 xlsx dosyasını ve `README.md`'yi yazar.
/// Üretilen xlsx yollarını ad sırasıyla döner.
pub fn uret(hedef: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    std::fs::create_dir_all(hedef)?;
    let tanimlar = dosyalar::tanimlar();
    let mut yollar = Vec::new();
    for (sira, t) in tanimlar.iter().enumerate() {
        let yol = hedef.join(t.ad);
        dosyalar::yaz(t, sira as u64 + 1, &yol)?;
        yollar.push(yol);
    }
    yollar.sort();
    std::fs::write(hedef.join("README.md"), dosyalar::readme(&tanimlar))?;
    Ok(yollar)
}

/// `yol`a iptal testinin uzun girdisini (20.000 × 100 sayısal sütun) yazar.
/// Depodaki `testdata/` dizinine yazılmaz; çağıran git dışı bir yol verir.
pub fn uret_iptal_girdisi(yol: &Path) -> Result<(), Box<dyn Error>> {
    if let Some(ust) = yol.parent() {
        std::fs::create_dir_all(ust)?;
    }
    iptal::yaz(yol)
}
