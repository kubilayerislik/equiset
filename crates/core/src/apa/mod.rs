//! APA 7 tablosu: sayı yazımı ve tablo modeli. Excel yazıcısı ve arayüz modeli
//! olduğu gibi çizer; sayıları kendileri biçimlemez.

mod bicim;
mod tablo;

use serde::Serialize;

pub use bicim::{ApaBicimi, alfa_metni, p_degeri, p_degeri_alfa, sayi, yuvarla_metin, yuzde};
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

/// Tablodaki sütun sayısı: Değişken, deney, kontrol, Test, Karar, *p*, SMD.
pub const APA_SUTUN_SAYISI: usize = 7;

/// Tablo satırı. Sütunlar: Değişken, deney, kontrol, Test, Karar, *p*, SMD.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ApaSatiri {
    /// Seçenek ve eksik göstergesi satırları girintilidir.
    pub girinti: bool,
    pub hucreler: [Hucre; 7],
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
    pub ust_baslik: [Hucre; 7],
    /// Sütun adları ve grup büyüklükleri satırı.
    pub alt_baslik: [Hucre; 7],
    pub satirlar: Vec<ApaSatiri>,
    /// "Not." satırı.
    pub not: Hucre,
    pub dipnotlar: Vec<Hucre>,
}

/// Denge raporunun bir satırının ekran değerleri: denge grafiğinin değer sütunları ve
/// Sonuç ekranındaki ayrıntılı tablonun hücreleri. Örnekler Türkçe virgüllü biçimdedir;
/// İngilizce ekranda İngilizce APA biçimi ("42.0%", "34.12", ".049"; Görev 15a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct GrafikDegeri {
    /// SMD, üç ondalık (APA tablosunun SMD hücresiyle aynı metin).
    pub fark: String,
    /// Kontrol grubunun oranı ("%42,0") ya da ortalaması ("34,12").
    pub kontrol: String,
    /// Deney grubunun oranı ya da ortalaması.
    pub deney: String,
    /// Ayrıntılı tablonun *p* hücresi (APA tablosuyla aynı yazım: ",049",
    /// "< ,001", "1,000"); testsiz satırda ya da *p* tanımsızsa "—".
    pub p: String,
    /// Ayrıntılı tablonun deney hücresi: sayısalda "34,12 (5,01)", oranda
    /// "%42,0"; tanımsızsa "—".
    pub deney_ozet: String,
    /// Ayrıntılı tablonun kontrol hücresi.
    pub kontrol_ozet: String,
}
