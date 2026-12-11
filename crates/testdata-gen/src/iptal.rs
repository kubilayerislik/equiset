//! Uçtan uca iptal testinin uzun girdisi: 20.000 kişi × 100 sayısal sütun.
//!
//! Depoya girmez; `--iptal-girdisi <yol>` ile istenen yere yazılır. Sabit tohumla
//! bayt düzeyinde aynı dosyayı üretir.

use std::error::Error;
use std::path::Path;

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Workbook};

use crate::TOHUM;

/// Kişi sayısı.
pub const IPTAL_KISI: u32 = 20_000;
/// Sayısal sütun sayısı (kimlik sütunu hariç).
pub const IPTAL_SUTUN: u16 = 100;

pub fn yaz(yol: &Path) -> Result<(), Box<dyn Error>> {
    let mut wb = Workbook::new();
    let tarih = ExcelDateTime::from_ymd(2026, 1, 1)?.and_hms(0, 0, 0)?;
    wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));
    let mut rng = ChaCha8Rng::seed_from_u64(TOHUM ^ 0x0001_B7A1);
    let ws = wb.add_worksheet();
    ws.set_name("Veri")?;
    ws.write_string(0, 0, "Kimlik")?;
    for c in 1..=IPTAL_SUTUN {
        ws.write_string(0, c, format!("Ölçüm {c:03}"))?;
    }
    for i in 1..=IPTAL_KISI {
        ws.write_string(i, 0, format!("K{i:05}"))?;
        for c in 1..=IPTAL_SUTUN {
            // 0,00–99,99; iki ondalık basamak dosyayı küçük tutar.
            ws.write_number(i, c, f64::from(rng.next_u32() % 10_000) / 100.0)?;
        }
    }
    wb.save(yol)?;
    Ok(())
}
