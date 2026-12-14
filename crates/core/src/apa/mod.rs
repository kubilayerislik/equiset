//! APA 7 tablosu: sayı yazımı ve tablo modeli. Excel yazıcısı ve arayüz modeli
//! olduğu gibi çizer; sayıları kendileri biçimlemez.

mod bicim;
mod tablo;

use serde::Serialize;

pub use bicim::{ApaBicimi, p_degeri, sayi, yuvarla_metin, yuzde};
pub use tablo::{apa_tablosu, grafik_degerleri};

/// Bir hücre metninin biçimli parçası.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Parca {
    pub metin: String,
    pub italik: bool,
    pub ust_simge: bool,
}

/// Hücre: parçaların sırayla birleşimi; boş vektör boş hücredir.
pub type Hucre = Vec<Parca>;

/// Tablo satırı. Sütunlar: Değişken, deney, kontrol, Test, *p*, SMD.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ApaSatiri {
    /// Seçenek ve eksik göstergesi satırları girintilidir.
    pub girinti: bool,
    pub hucreler: [Hucre; 6],
}

/// Biçimlenmiş APA 7 tablosu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ApaTablosu {
    /// "Tablo 1" / "Table 1" (çizimde kalın).
    pub numara: Hucre,
    /// Tamamı italik.
    pub baslik: Hucre,
    /// Grup adları satırı.
    pub ust_baslik: [Hucre; 6],
    /// Sütun adları ve grup büyüklükleri satırı.
    pub alt_baslik: [Hucre; 6],
    pub satirlar: Vec<ApaSatiri>,
    /// "Not." satırı.
    pub not: Hucre,
    pub dipnotlar: Vec<Hucre>,
}

/// Denge grafiğinin bir satırının değer sütunları (Türkçe ekran biçimi).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct GrafikDegeri {
    /// SMD, iki ondalık.
    pub fark: String,
    /// Kontrol grubunun oranı ("%42,0") ya da ortalaması ("34,12").
    pub kontrol: String,
    /// Deney grubunun oranı ya da ortalaması.
    pub deney: String,
}
