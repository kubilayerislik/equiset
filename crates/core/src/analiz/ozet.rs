//! Grup özeti, Hedges' g ve analiz örneğinde denge (Görev 7; spec §4.2 "Özet'te gruplara göre",
//! §5.8, Ö10, K6, K7).
//!
//! **Analiz örneği:** sonucu olan **ve** boş tabaka kuralıyla düşen bir tabakada olmayan
//! kişiler. Grup istatistikleri, g ve analiz örneğinde denge yalnızca bu kişilerden hesaplanır.
//!
//! **Koruma ilkesi:** buradaki her istatistik grup düzeyindedir; tabaka ya da tabaka × grup
//! düzeyinde sonuç istatistiği dışarı verilmez.
//!
//! **Aritmetik.**
//! - Ortalama, `tau` ile aynı biçimde tabaka ağırlıklıdır: Σ_s m_s · ȳ_g,s / Σ_s m_s, kalan
//!   tabakalar üzerinden; tabaka sırası plan sırası, tabaka içinde persons sırası. Böylece iki
//!   grubun ortalamalarının farkı matematikte τ̂'ya eşittir (kayan noktada yuvarlama farkı kadar).
//! - Standart sapma ağırlıksızdır, n − 1 paydalıdır ve grubun analiz örneğindeki bütün
//!   değerleri üzerinden persons sırasıyla, denge raporundaki `sayisal_ozet` ile aynı biçimde
//!   hesaplanır: kaydırılmış ortalama x0 + Σ(x − x0)/n (x0 ilk değer), sonra iki geçiş. Sabit
//!   dizide her fark tam 0 olduğundan ss tam 0 çıkar (K6, Review Focus 4).

use serde::Serialize;

use crate::analiz::KUCUK_GRUP;
use crate::analiz::hata::AnalizHatasi;
use crate::analiz::istatistik::{Ornek, Tau};
use crate::analiz::tasarim::Tasarim;
use crate::balance::{BalanceReport, denge_raporu};
use crate::kriter::Grup;

/// Bir grubun analiz örneğindeki özeti.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct GrupOzeti {
    /// Analiz örneğinde bu gruptaki kişi sayısı (sonucu olan, düşmeyen tabakada).
    pub n: u32,
    /// Tabaka ağırlıklı ortalama, Σ_s w_s ȳ_g,s (ağırlıklar boş tabaka kuralıyla yeniden
    /// ölçeklenir). n < 3 ise `None` (§5.8).
    pub ortalama: Option<f64>,
    /// Ağırlıksız örneklem standart sapması (n − 1 paydalı). n < 3 ise `None` (§5.8).
    pub ss: Option<f64>,
}

/// Değerlerin ağırlıksız standart sapması (n ≥ 2), denge raporundaki `sayisal_ozet` ile aynı
/// biçimde: kaydırılmış ortalama, iki geçiş, bölen n − 1.
fn standart_sapma(v: &[f64]) -> f64 {
    let n = v.len();
    debug_assert!(n >= 2);
    let x0 = v[0];
    let mut fark = 0.0;
    for x in v {
        fark += *x - x0;
    }
    let ort = x0 + fark / n as f64;
    let mut kk = 0.0;
    for x in v {
        let d = *x - ort;
        kk += d * d;
    }
    (kk / (n - 1) as f64).sqrt()
}

/// Analiz örneği maskesi, persons sırasıyla: sonucu olan ve `tau.dusen`'deki bir tabakada
/// olmayan kişiler için `true`.
pub fn analiz_ornegi(o: &Ornek, tau: &Tau) -> Vec<bool> {
    let mut maske = vec![false; o.gozlenen_deney.len()];
    for (s, kisiler) in o.sonuclu.iter().enumerate() {
        if tau.dusen.binary_search(&(s as u32)).is_ok() {
            continue;
        }
        for &(p, _) in kisiler {
            maske[p as usize] = true;
        }
    }
    maske
}

/// `deney` atamasında (persons sırasıyla Deney mi) Deney ve Kontrol gruplarının özeti.
/// `tau`, aynı atamanın `tau(o, deney, Kaynak::Y)` sonucudur; `tau.dusen`'deki tabakalar
/// dışarıda kalır.
pub fn grup_ozetleri(o: &Ornek, deney: &[bool], tau: &Tau) -> (GrupOzeti, GrupOzeti) {
    debug_assert_eq!(deney.len(), o.gozlenen_deney.len());
    // Tabaka ağırlıklı ortalamanın payı ve paydası (grup başına).
    let (mut pay_t, mut pay_c, mut payda) = (0.0f64, 0.0f64, 0u64);
    for (s, (kisiler, &m_s)) in o.sonuclu.iter().zip(&o.m_s).enumerate() {
        if tau.dusen.binary_search(&(s as u32)).is_ok() {
            continue;
        }
        let (mut top_t, mut n_t, mut top_c, mut n_c) = (0.0f64, 0u32, 0.0f64, 0u32);
        for &(p, y) in kisiler {
            if deney[p as usize] {
                top_t += y;
                n_t += 1;
            } else {
                top_c += y;
                n_c += 1;
            }
        }
        debug_assert!(n_t > 0 && n_c > 0, "düşmeyen tabakada iki grup da dolu");
        pay_t += f64::from(m_s) * (top_t / f64::from(n_t));
        pay_c += f64::from(m_s) * (top_c / f64::from(n_c));
        payda += u64::from(m_s);
    }

    // Ağırlıksız standart sapma için değerler, persons sırasıyla.
    let mut kisi_y: Vec<Option<f64>> = vec![None; o.gozlenen_deney.len()];
    for (s, kisiler) in o.sonuclu.iter().enumerate() {
        if tau.dusen.binary_search(&(s as u32)).is_ok() {
            continue;
        }
        for &(p, y) in kisiler {
            kisi_y[p as usize] = Some(y);
        }
    }
    let (mut y_t, mut y_c) = (Vec::new(), Vec::new());
    for (p, y) in kisi_y.iter().enumerate() {
        if let Some(y) = y {
            if deney[p] {
                y_t.push(*y);
            } else {
                y_c.push(*y);
            }
        }
    }

    let ozet = |degerler: &[f64], pay: f64| {
        let n = u32::try_from(degerler.len()).unwrap_or(u32::MAX);
        if n < KUCUK_GRUP {
            return GrupOzeti {
                n,
                ortalama: None,
                ss: None,
            };
        }
        GrupOzeti {
            n,
            ortalama: Some(pay / payda as f64),
            ss: Some(standart_sapma(degerler)),
        }
    };
    (ozet(&y_t, pay_t), ozet(&y_c, pay_c))
}

/// Hedges' g (WWC Handbook 5.0, Appendix E, E.1–E.4): g = ω · b / SD_p,
/// SD_p = √(((n_i − 1)·SD_i² + (n_c − 1)·SD_c²) / (n_i + n_c − 2)), ω = 1 − 3 / (4·df − 1),
/// df = n_i + n_c − 2. `b` = τ̂.
///
/// Bir grupta n < 3 ise (standart sapma yok) ya da SD_p = 0 ise (K6) `None`. 0/1 sonuçta
/// çağrılmaz (orada oranlar verilir, g verilmez).
pub fn hedges_g(b: f64, deney: &GrupOzeti, kontrol: &GrupOzeti) -> Option<f64> {
    if deney.n < KUCUK_GRUP || kontrol.n < KUCUK_GRUP {
        return None;
    }
    let (sd_i, sd_c) = (deney.ss?, kontrol.ss?);
    let (n_i, n_c) = (f64::from(deney.n), f64::from(kontrol.n));
    let df = n_i + n_c - 2.0;
    let sd_p = (((n_i - 1.0) * sd_i * sd_i + (n_c - 1.0) * sd_c * sd_c) / df).sqrt();
    if sd_p == 0.0 {
        return None;
    }
    let omega = 1.0 - 3.0 / (4.0 * df - 1.0);
    Some(omega * b / sd_p)
}

/// Analiz örneğinde denge (Ö10; proje sahibi, 20 Aralık 2026): `t.sonuc`'un kopyasında analiz
/// örneğinde olmayanların grubu `Atanmadi` yapılır ve denge raporu (`denge_raporu`) aynen
/// hesaplanır. `analiz_ornegi`, persons sırasıyla [`analiz_ornegi`] maskesidir.
pub fn analiz_ornegi_dengesi(
    t: &Tasarim,
    analiz_ornegi: &[bool],
) -> Result<BalanceReport, AnalizHatasi> {
    let mut sonuc = t.sonuc.clone();
    if analiz_ornegi.len() != sonuc.atama.gruplar.len() {
        return Err(AnalizHatasi::IcHata(
            "analiz örneği maskesinin uzunluğu kişi sayısı değil".into(),
        ));
    }
    for (g, &icinde) in sonuc.atama.gruplar.iter_mut().zip(analiz_ornegi) {
        if !icinde {
            *g = Grup::Atanmadi;
        }
    }
    Ok(denge_raporu(&sonuc)?)
}
