//! Analiz modu (v0.5.0): sonuç dosyasına eklenen bir sonuç sütunundan koşullu randomizasyon
//! testi. Saf Rust; arayüz içermez. Tasarım: `docs/superpowers/specs/2026-12-18-v050-analiz-modu-design.md`.

pub mod akis;
pub mod cekim;
pub mod cikarim;
pub mod hata;
pub mod istatistik;
pub mod oku;
pub mod ozet;
pub mod sonuc;
pub mod tasarim;
pub mod wwc;
pub mod yaz;

use serde::{Deserialize, Serialize};

pub use crate::rng::analiz_tohumu;
pub use akis::{
    AYRILMA_EPSILON, Analiz, AnalizIstegi, AnalizOrnegiDengesi, AnalizSonucu, Ayrilma, BlokSonucu,
    DengeSatiri, DengeYokNedeni, Etki, FarkTuru, GrupAdlari, GrupOzetleri, GrupSayilari,
    HerZamanUc, Histogram, OnCekimOzeti, Sayimlar, TabakaSatiri, TauYokNedeni,
};
pub use cekim::{KosulluCekici, OnCekim, OnCekimDurumu, SureAraligi, SureTahmini, sure_tahmini};
pub use cikarim::{
    Aralik, PDegerleri, ayrilma_p_degerleri, en_kucuk_p, epsilon, guven_araligi, mc_se, p_degerleri,
};
pub use hata::{AnalizHatasi, AtamaAdlari, Kimlik, SatirNoNedeni, UretimNedeni};
pub use istatistik::{CekimKaydi, Kaynak, Ornek, Tau, ayrilma_farki, kaydet, tau};
pub use oku::{AnalizDosyasi, analiz_dosyasi_oku};
pub use ozet::{GrupOzeti, analiz_ornegi, analiz_ornegi_dengesi, grup_ozetleri, hedges_g};
pub use sonuc::{SonucDegerleri, SonucTuru, onerilen_tur, sonuc_degerleri};
pub use tasarim::{Tasarim, tasarim_kur};
pub use yaz::{CalismaOlcumleri, analiz_yaz};

/// Referans atama sayısı (sabit).
pub const B: u32 = 10_000;
/// Bir bloktaki kabul edilmiş atama sayısı.
pub const BLOK: u32 = 100;
/// Blok sayısı (`BLOK * BLOK_SAYISI = B`).
pub const BLOK_SAYISI: u32 = 100;
/// Ön çekim en çok bu kadar kabulde durur.
pub const ON_CEKIM_KABUL: u64 = 100;
/// Ön çekim en çok bu kadar denemede durur.
pub const ON_CEKIM_DENEME: u64 = 100_000;
/// Süre onayı: paralel üst tahmin bunu (saniye; 10 dakika) aşarsa kullanıcı onayı gerekir.
pub const SURE_ONAY_SN: f64 = 600.0;
/// Randomizasyon dağılımı histogramının eşit genişlikli sınıf sayısı.
pub const HISTOGRAM_SINIF: usize = 40;
/// Küçük grup: analize girenlerde bir grupta bundan az kişi.
pub const KUCUK_GRUP: u32 = 3;
/// Küçük örnek (koruma kuralları K2, K5 ve S2): analiz örneğinde gruplardan birinde bundan az kişi
/// varsa histogram verilmez, küçük örnek uyarısı açılır ve analiz örneğinde denge verilmez.
///
/// Eşik 10, proje sahibinin kararıdır; bir standarda dayanmaz.
pub const KUCUK_ORNEK: u32 = 10;
/// Az ayrılan (koruma kuralı S2): analiz örneğinin dışında kalan atanmış kişi sayısı bundan azsa
/// analiz örneğinde denge verilmez. Sayıya sonucu olmayanlar (ayrılanlar) ve düşen tabakalardaki
/// kişiler dahildir.
///
/// Eşik proje sahibinin kararıdır; bir standarda dayanmaz.
pub const DENGE_AZ_AYRILAN: u32 = 5;

/// Analiz α'sı (denge α'sından ayrı); varsayılan 0,05.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AnalizAlfa {
    #[default]
    #[serde(rename = "0.05")]
    Bes,
    #[serde(rename = "0.01")]
    Bir,
}

impl AnalizAlfa {
    /// Sayısal değer.
    pub fn value(self) -> f64 {
        match self {
            AnalizAlfa::Bes => 0.05,
            AnalizAlfa::Bir => 0.01,
        }
    }
}
