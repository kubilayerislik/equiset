//! Sonuç sütunu: tür ve değerler (spec §4.1 madde 5, 8, 9; §5.3).
//!
//! Eksik sayılan tek şey boş hücredir. Sayı olmayan her değer analizi durdurur; tür kullanıcının
//! seçimidir ve veriden çıkarılmaz, yalnızca önerilir.

use serde::Serialize;

use crate::Cell;
use crate::analiz::hata::{AnalizHatasi, Kimlik};
use crate::analiz::oku::AnalizDosyasi;
use crate::kriter::Grup;

/// İletide listelenen en çok sorunlu hücre sayısı (spec §4.1 madde 8).
const LISTE_SINIRI: usize = 20;

/// Sonuç türü: sayı ya da evet/hayır (0/1; 1 olayın gerçekleştiğini gösterir).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum SonucTuru {
    Sayi,
    EvetHayir,
}

/// Sonuç sütununun değerleri.
#[derive(Debug, Clone, PartialEq)]
pub struct SonucDegerleri {
    /// Sayfa satırı sırasıyla; boş hücre ve atanmayan kişi `None`.
    pub y: Vec<Option<f64>>,
    /// `Atanmadı` satırlarındaki dolu hücre sayısı; bu değerler kullanılmaz.
    pub atanmayan_degerli: u32,
}

fn sayi(c: &Cell) -> Option<f64> {
    match c {
        Cell::Float(f) if f.is_finite() => Some(*f),
        Cell::Int(i) => Some(*i as f64),
        _ => None,
    }
}

fn sifir_bir(c: &Cell) -> Option<f64> {
    sayi(c).filter(|&v| v == 0.0 || v == 1.0)
}

/// Önerilen tür: sütunun dolu hücrelerinin hepsi 0 ya da 1 ise (en az bir dolu hücre)
/// `EvetHayir`, öbür durumlarda `Sayi` (spec §5.3).
pub fn onerilen_tur(h: &[Cell]) -> SonucTuru {
    let mut dolu = false;
    for c in h {
        if *c == Cell::Empty {
            continue;
        }
        if sifir_bir(c).is_none() {
            return SonucTuru::Sayi;
        }
        dolu = true;
    }
    if dolu {
        SonucTuru::EvetHayir
    } else {
        SonucTuru::Sayi
    }
}

/// Seçilen sütunun değerleri. `Sayi`: sayı olmayan dolu hücre `AnalizSayiDegil`; `EvetHayir`:
/// 0 ve 1 dışındaki dolu hücre `AnalizIkiDegerliKod`. Atanmayan kişilerin hücreleri
/// denetlenmez ve kullanılmaz; doluysa sayılır.
pub fn sonuc_degerleri(
    d: &AnalizDosyasi,
    sutun: &str,
    tur: SonucTuru,
) -> Result<SonucDegerleri, AnalizHatasi> {
    let j = d
        .adaylar
        .iter()
        .position(|a| a == sutun)
        .ok_or_else(|| AnalizHatasi::ic("aday_degil", |t| (t.aday_degil)(sutun)))?;
    let hucreler = &d.aday_hucreleri[j];
    if hucreler.len() != d.gruplar.len() || hucreler.len() != d.kimlikler.len() {
        return Err(AnalizHatasi::ic("aday_uzunlugu", |t| {
            t.aday_uzunlugu.to_string()
        }));
    }

    let mut y = Vec::with_capacity(hucreler.len());
    let mut atanmayan_degerli = 0u32;
    // Sorunlu hücreler; değerin metni iletinin dilinde kurulur (`AnalizHatasi::ileti`).
    let mut sorunlu: Vec<(Kimlik, Cell)> = Vec::new();
    let mut kalan = 0u32;
    for (i, c) in hucreler.iter().enumerate() {
        let bos = *c == Cell::Empty;
        if d.gruplar[i] == Grup::Atanmadi {
            if !bos {
                atanmayan_degerli += 1;
            }
            y.push(None);
            continue;
        }
        if bos {
            y.push(None);
            continue;
        }
        let deger = match tur {
            SonucTuru::Sayi => sayi(c),
            SonucTuru::EvetHayir => sifir_bir(c),
        };
        match deger {
            Some(v) => y.push(Some(v)),
            None => {
                if sorunlu.len() < LISTE_SINIRI {
                    sorunlu.push((d.kimlikler[i].clone(), c.clone()));
                } else {
                    kalan += 1;
                }
                y.push(None);
            }
        }
    }
    if !sorunlu.is_empty() {
        let hucreler = sorunlu;
        return Err(match tur {
            SonucTuru::Sayi => AnalizHatasi::AnalizSayiDegil { hucreler, kalan },
            SonucTuru::EvetHayir => AnalizHatasi::AnalizIkiDegerliKod { hucreler, kalan },
        });
    }
    Ok(SonucDegerleri {
        y,
        atanmayan_degerli,
    })
}
