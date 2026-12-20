//! WWC ayrılma sınıflandırması (spec §3): genel ayrılma ve gruplar arası ayrılma farkı, el kitabının
//! Tablo C.1'indeki sınırlarla karşılaştırılır. Girdiler yüzde ve yüzde puanıdır (0–100).
//!
//! Aralık dışı girdi: `genel_yuzde` ya da `fark_yuzde_puan` NaN, sonsuz, 0'dan küçük ya da 100'den büyükse
//! `AnalizHatasi::IcHata` döner (çağıranın iç tutarsızlığı; sessiz sınıflandırma yapılmaz).

use serde::Serialize;

use super::hata::AnalizHatasi;

/// Ayrılma sınıfı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Sinif {
    Dusuk,
    Yuksek,
}

/// Kaynak: What Works Clearinghouse, Procedures and Standards Handbook, sürüm 5.0 (Aralık 2022 gözden
/// geçirmesi), Tablo C.1, s. 150–151; PDF SHA-256
/// `e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea`.
pub const WWC_KAYNAK: &str = "What Works Clearinghouse, Procedures and Standards Handbook, sürüm 5.0 (Aralık 2022 gözden geçirmesi), Tablo C.1, s. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea";

/// Tablo C.1: dizin genel ayrılma yüzdesidir (0..=65). (temkinli, iyimser) sınırları, yüzde puanı.
/// `None`: temkinli sınır yok (N/A), hiçbir fark düşük sayılmaz.
/// Kaynak: `WWC_KAYNAK`.
const TABLO_C1: [(Option<f64>, f64); 66] = [
    (Some(5.7), 10.0), // 0
    (Some(5.8), 10.1), // 1
    (Some(5.9), 10.2), // 2
    (Some(5.9), 10.3), // 3
    (Some(6.0), 10.4), // 4
    (Some(6.1), 10.5), // 5
    (Some(6.2), 10.7), // 6
    (Some(6.3), 10.8), // 7
    (Some(6.3), 10.9), // 8
    (Some(6.3), 10.9), // 9
    (Some(6.3), 10.9), // 10
    (Some(6.2), 10.9), // 11
    (Some(6.2), 10.9), // 12
    (Some(6.1), 10.8), // 13
    (Some(6.0), 10.8), // 14
    (Some(5.9), 10.7), // 15
    (Some(5.9), 10.6), // 16
    (Some(5.8), 10.5), // 17
    (Some(5.7), 10.3), // 18
    (Some(5.5), 10.2), // 19
    (Some(5.4), 10.0), // 20
    (Some(5.3), 9.9),  // 21
    (Some(5.2), 9.7),  // 22
    (Some(5.1), 9.5),  // 23
    (Some(4.9), 9.4),  // 24
    (Some(4.8), 9.2),  // 25
    (Some(4.7), 9.0),  // 26
    (Some(4.5), 8.8),  // 27
    (Some(4.4), 8.6),  // 28
    (Some(4.3), 8.4),  // 29
    (Some(4.1), 8.2),  // 30
    (Some(4.0), 8.0),  // 31
    (Some(3.8), 7.8),  // 32
    (Some(3.6), 7.6),  // 33
    (Some(3.5), 7.4),  // 34
    (Some(3.3), 7.2),  // 35
    (Some(3.2), 7.0),  // 36
    (Some(3.1), 6.7),  // 37
    (Some(2.9), 6.5),  // 38
    (Some(2.8), 6.3),  // 39
    (Some(2.6), 6.0),  // 40
    (Some(2.5), 5.8),  // 41
    (Some(2.3), 5.6),  // 42
    (Some(2.1), 5.3),  // 43
    (Some(2.0), 5.1),  // 44
    (Some(1.8), 4.9),  // 45
    (Some(1.6), 4.6),  // 46
    (Some(1.5), 4.4),  // 47
    (Some(1.3), 4.2),  // 48
    (Some(1.2), 3.9),  // 49
    (Some(1.0), 3.7),  // 50
    (Some(0.9), 3.5),  // 51
    (Some(0.7), 3.2),  // 52
    (Some(0.6), 3.0),  // 53
    (Some(0.4), 2.8),  // 54
    (Some(0.3), 2.6),  // 55
    (Some(0.2), 2.3),  // 56
    (Some(0.0), 2.1),  // 57
    (None, 1.9),       // 58
    (None, 1.6),       // 59
    (None, 1.4),       // 60
    (None, 1.1),       // 61
    (None, 0.9),       // 62
    (None, 0.7),       // 63
    (None, 0.5),       // 64
    (None, 0.3),       // 65
];

/// (temkinli, iyimser) sınıfı. Hata: girdi 0–100 aralığında sonlu bir sayı değilse.
pub fn wwc_siniflandir(
    genel_yuzde: f64,
    fark_yuzde_puan: f64,
) -> Result<(Sinif, Sinif), AnalizHatasi> {
    for (ad, v) in [("genel", genel_yuzde), ("fark", fark_yuzde_puan)] {
        if !(0.0..=100.0).contains(&v) {
            return Err(AnalizHatasi::IcHata(format!(
                "wwc: {ad} değeri 0–100 aralığında değil: {v}"
            )));
        }
    }
    if genel_yuzde > 65.0 {
        return Ok((Sinif::Yuksek, Sinif::Yuksek));
    }
    // İki komşu satır; tam sayıda ikisi de aynı satır. Küçük sınır: N/A en küçük sayılır.
    let alt = genel_yuzde.floor() as usize;
    let ust = (genel_yuzde.ceil() as usize).min(65);
    let (ta, ia) = TABLO_C1[alt];
    let (tu, iu) = TABLO_C1[ust];
    let temkinli = match (ta, tu) {
        (Some(a), Some(u)) => Some(a.min(u)),
        _ => None,
    };
    let sinif = |sinir: Option<f64>| match sinir {
        Some(s) if fark_yuzde_puan <= s => Sinif::Dusuk,
        _ => Sinif::Yuksek,
    };
    Ok((sinif(temkinli), sinif(Some(ia.min(iu)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(g: f64, f: f64) -> (Sinif, Sinif) {
        wwc_siniflandir(g, f).unwrap()
    }
    use Sinif::{Dusuk, Yuksek};

    #[test]
    fn aralik_2022_degerleri() {
        // Ağustos 2022 dosyasında 10.9 / 10.8 / 7.0 / 6.7 basılı; Aralık 2022 değerleri kullanılır.
        for (g, sinir) in [(22.0, 9.7), (23.0, 9.5), (44.0, 5.1), (45.0, 4.9)] {
            assert_eq!(s(g, sinir).1, Dusuk, "genel {g}");
            assert_eq!(s(g, sinir + 0.01).1, Yuksek, "genel {g}");
        }
    }

    #[test]
    fn kucuk_sinir_kurali() {
        // Genel 9.5: komşular 9 ve 10; iyimser 10.9 / 10.9, temkinli 6.3 / 6.3 (küçük 6.3).
        assert_eq!(s(9.5, 6.3).0, Dusuk);
        assert_eq!(s(9.5, 6.31).0, Yuksek);
        // Genel 12.5: temkinli komşular 6.2 ve 6.1; küçüğü 6.1.
        assert_eq!(s(12.5, 6.1).0, Dusuk);
        assert_eq!(s(12.5, 6.15).0, Yuksek);
        // Genel 10.5: iyimser 10.9 ve 10.9; temkinli 6.3 ve 6.2 -> 6.2.
        assert_eq!(s(10.5, 6.2).0, Dusuk);
        assert_eq!(s(10.5, 6.25).0, Yuksek);
    }

    #[test]
    fn esit_dusuk() {
        assert_eq!(s(20.0, 5.4), (Dusuk, Dusuk));
        assert_eq!(s(20.0, 10.0), (Yuksek, Dusuk));
        assert_eq!(s(20.0, 10.0001), (Yuksek, Yuksek));
        assert_eq!(s(57.0, 0.0).0, Dusuk);
    }

    #[test]
    fn na_yuksek() {
        assert_eq!(s(57.5, 0.0).0, Yuksek);
        assert_eq!(s(58.0, 0.0).0, Yuksek);
        assert_eq!(s(66.0, 0.0), (Yuksek, Yuksek));
        assert_eq!(s(65.0, 0.3), (Yuksek, Dusuk));
        assert_eq!(s(65.5, 0.0), (Yuksek, Yuksek));
    }

    #[test]
    fn tablo_66_satir() {
        assert_eq!(TABLO_C1.len(), 66);
        assert_eq!(TABLO_C1[0], (Some(5.7), 10.0));
        assert_eq!(TABLO_C1[57], (Some(0.0), 2.1));
        assert_eq!(TABLO_C1[58], (None, 1.9));
        assert_eq!(TABLO_C1[65], (None, 0.3));
        assert_eq!(s(0.0, 5.7).0, Dusuk);
    }

    #[test]
    fn aralik_disi_hata() {
        for (g, f) in [
            (f64::NAN, 1.0),
            (1.0, f64::NAN),
            (-0.1, 1.0),
            (100.1, 1.0),
            (10.0, -0.1),
            (10.0, 100.1),
            (f64::INFINITY, 1.0),
        ] {
            assert!(
                matches!(wwc_siniflandir(g, f), Err(AnalizHatasi::IcHata(_))),
                "{g} {f}"
            );
        }
        assert!(wwc_siniflandir(0.0, 0.0).is_ok());
        assert!(wwc_siniflandir(100.0, 100.0).is_ok());
    }

    #[test]
    fn kaynak_adi() {
        assert!(
            WWC_KAYNAK.contains("e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea")
        );
        assert!(WWC_KAYNAK.contains("C.1") && WWC_KAYNAK.contains("150–151"));
    }
}
