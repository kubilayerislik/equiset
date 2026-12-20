//! Görev 10 tasarımı (kapsama senaryosu): kapsama testi (`analiz_kapsama`) ve "her zaman uç"
//! karşılaştırması (`analiz_her_zaman_uc`, Görev 8c) aynı tanımı kullanır. Tümü sentetiktir.
//!
//! Tasarım (plan, Görev 10 Step 2): n = 60, iki tabaka (A 36, B 24), hepsi atanır (Deney 30,
//! Kontrol 30). Tek bir sayı sütunu ("Ön test", 50 + 10·gürültü, 1 ondalık) dengede kullanılır.
//! Atama, verilen tohumla `Allocator`'ın ürün akışından gelir; sütun değerleri de bu tohumdan
//! türetilen ayrı bir üreteçten (`tohum ^ 0x5eed`) gelir.
//!
//! Kullanan test kökünde `mod analiz_senaryolar;` bildirilmiş olmalıdır.
#![allow(dead_code)]

use super::analiz_senaryolar::gurultu;
use super::analiz_senaryolar::senaryolar::yapilandirma;
use equiset_core::Role::{Id, Numeric, Stratum};
use equiset_core::{Allocator, sonuc_yaz};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use rust_xlsxwriter::Workbook;

/// Kişi sayısı.
pub const N: u32 = 60;
/// A tabakasının kişi sayısı (ilk 36 satır); B tabakası kalan 24 satırdır.
pub const N_A: u32 = 36;
/// Deney ve Kontrol grubunun büyüklüğü.
pub const GRUP: u32 = 30;
/// Sabit etki (kapsama testinde gerçek τ).
pub const TAU: f64 = 2.0;

/// Görev 10 tasarımının sonuç dosyası (Atama sayfası dahil), verilen atama tohumuyla.
pub fn tasarim(atama_tohumu: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(atama_tohumu ^ 0x5eed);
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "Ön test").unwrap();
    ws.write_string(0, 2, "Tabaka").unwrap();
    for i in 0..N {
        ws.write_string(i + 1, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_number(
            i + 1,
            1,
            ((50.0 + 10.0 * gurultu(&mut r)) * 10.0).round() / 10.0,
        )
        .unwrap();
        ws.write_string(i + 1, 2, if i < N_A { "A" } else { "B" })
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = yapilandirma(
        &b,
        "Sheet1",
        &[Id, Numeric, Stratum],
        GRUP,
        GRUP,
        atama_tohumu,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}
