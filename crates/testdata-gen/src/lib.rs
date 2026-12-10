//! Equiset için sentetik xlsx test verisi üreteci.
//!
//! Aynı tohum ve aynı sürüm, bayt düzeyinde aynı dosyaları üretir.

mod dosyalar;

use std::error::Error;
use std::path::{Path, PathBuf};

/// Üretimin sabit tohumu. Dosya başına tohum: `TOHUM ^ dosya_sirasi`.
pub const TOHUM: u64 = 0x0045_5155_4953_4554; // "EQUISET" (ASCII)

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
