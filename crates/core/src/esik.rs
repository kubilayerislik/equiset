//! Ulaşılamayan eşik denetimi (spec §5, karar 6).
//!
//! Tek bir 0/1 sütun (eksik göstergesi ya da bir seçeneğin göstergesi) M'ye bir alt sınır koyar:
//! M ≥ d_j,min² / V_jj. d_j,min, d_j'nin bütün olası atamalar üzerindeki en küçük mutlak
//! değeridir. Sınır kabul eşiği a'yı aşarsa hiçbir atama kabul edilemez; bu, çekilişten önce
//! `ESIK_ULASILAMAZ` ile söylenir.
//!
//! Yalnızca kanıtlanabilen durumda uygulanır (hiçbir atama yanlışlıkla reddedilmez):
//! - ölçütün ön koşulu sağlanır (`Kriter::esik_denetlenebilir`; kesilmiş sözde-ters yalnızca tam
//!   sıfır satırları attı ve matris iyi koşullu);
//! - sütun tek bir tabakada değişkendir (tabakasız tasarımda her zaman); öteki tabakalarda
//!   sabittir ve d_j'ye katkısı tam sıfırdır;
//! - sütun tabakalama sütunu değildir.
//!
//! Denetim rastgele sayı çekmez; atamayı ve kabul edilen hiçbir sonucu değiştirmez.

use serde::{Deserialize, Serialize};

use crate::config::{AcceptanceProb, Role};
use crate::encode::{Duzey, EncodedColumn, EncodedMatrix};
use crate::error::CoreError;
use crate::kriter::Kriter;
use crate::math::ki_kare_yuzdelik;
use crate::strata::StrataPlan;

/// Karşılaştırmanın göreli payı: sınır > a · (1 + `GORELI_PAY`) ise reddedilir (spec §5.1).
/// Eşitlikte imkânsız sayılmaz.
pub const GORELI_PAY: f64 = 1e-9;

/// Denetimin uygulandığı en kötü koşul: tutulan en küçük özdeğer / en büyük özdeğer
/// (`kriter::esik_kosulu`; uygulayıcının kararı, Görev 6).
pub const KOSUL_SINIRI: f64 = 1e-4;

/// Sınırı aşan 0/1 göstergenin türü.
///
/// JSON: `"eksik"` ya da `{"secenek": düzey}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum GostergeTuru {
    /// Sayı sütununun eksik göstergesi (`EncodedColumn::MissingIndicator`).
    Eksik,
    /// Seçenekli sütunun bir seçeneğinin göstergesi (`EncodedColumn::Dummy`); «Gruplara al»da
    /// "Eksik" seçeneği dahil.
    Secenek(Duzey),
}

/// Tek tabakada (n₁ deney, n₂ kontrol, n kişi, k tanesi 1) d = a/n₁ − b/n₂'nin bütün olası
/// atamalar üzerindeki en küçük mutlak değeri (spec §5.2). a: deneydeki, b: kontroldeki birler;
/// kalan k − a − b bir atanmayan u = n − n₁ − n₂ kişide.
///
/// Tam sayı aritmetiğiyle en küçük |a·n₂ − b·n₁| bulunur, sonra n₁·n₂'ye bölünür. Her a için b,
/// [max(0, k − u − a), min(n₂, k − a)] içinde a·n₂/n₁'e en yakın tam sayıdır (|a·n₂ − b·n₁| b'de
/// dışbükey). O(n₁). Geçersiz girdide (n₁ = 0, n₂ = 0, n₁ + n₂ > n, k > n) 0 döner: sınır yok.
pub fn d_min_tabakasiz(n1: u32, n2: u32, n: u32, k: u32) -> f64 {
    let (n1, n2, n, k) = (u64::from(n1), u64::from(n2), u64::from(n), u64::from(k));
    if n1 == 0 || n2 == 0 || n1 + n2 > n || k > n {
        return 0.0;
    }
    let u = n - n1 - n2;
    let mut en_iyi = u64::MAX;
    for a in 0..=n1.min(k) {
        let alt = k.saturating_sub(u + a);
        let ust = n2.min(k - a);
        if alt > ust {
            continue;
        }
        let taban = a * n2 / n1;
        for b in [taban, taban + 1] {
            let b = b.clamp(alt, ust);
            en_iyi = en_iyi.min((a * n2).abs_diff(b * n1));
        }
        if en_iyi == 0 {
            break;
        }
    }
    if en_iyi == u64::MAX {
        return 0.0;
    }
    en_iyi as f64 / (n1 as f64 * n2 as f64)
}

/// `sinir > a·(1 + GORELI_PAY)`.
fn asar(sinir: f64, a: f64) -> bool {
    sinir > a * (1.0 + GORELI_PAY)
}

/// j sütununun yalnızca bir tabakada değişkense o tabakadaki |d_j|'nin en küçüğü (ağırlıkla):
/// w_s · d_min. Sütunun bütün değerleri 0 ya da 1 olmalıdır. Birden çok tabakada değişkense ya
/// da hiçbirinde değilse `None` (spec §5.2: uygulanmaz).
fn tek_tabaka_d_min(kriter: &Kriter, j: usize) -> Option<f64> {
    let k = kriter.k();
    let veri = kriter.veri();
    let deger = |p: u32| veri[p as usize * k + j];
    let mut degisken: Option<usize> = None;
    for s in 0..kriter.tabaka_sayisi() {
        let (_, _, uyeler) = kriter.tabaka(s);
        let ilk = deger(*uyeler.first()?).to_bits();
        if uyeler.iter().any(|&p| deger(p).to_bits() != ilk) {
            if degisken.is_some() {
                return None;
            }
            degisken = Some(s);
        }
    }
    let s = degisken?;
    let (n_t, n_c, uyeler) = kriter.tabaka(s);
    let mut birler = 0u32;
    for &p in uyeler {
        let x = deger(p);
        if x == 1.0 {
            birler += 1;
        } else if x != 0.0 {
            return None;
        }
    }
    let n = u32::try_from(uyeler.len()).ok()?;
    let d = d_min_tabakasiz(n_t as u32, n_c as u32, n, birler);
    Some(kriter.w_s()[s] * d)
}

/// Ulaşılamayan eşik denetimi (spec §5): çekilişten önce, `Kriter::kur`'dan sonra çağrılır.
///
/// Görev 12b (proje sahibi, 27 Aralık 2026): denetim ilk engelleyen göstergede durmaz; bütün
/// 0/1 sütunların sınırı hesaplanır. Hata kodlanmış sütun sırasıyla ilk aşan göstergeyi
/// (sütun, gösterge, sınır) söyler; öteki engelleyen bilgilerin başlıkları `diger_sutunlar`'da
/// (yinelenmeden, ilkinin bilgisi hariç). `p05_yeter` engelleyen bütün göstergelerin sınırı
/// pₐ = 0,05'teki eşiği aşmıyorsa doğrudur. Aşan yoksa `Ok`.
pub fn esik_denetle(
    kodlama: &EncodedMatrix,
    plan: &StrataPlan,
    kriter: &Kriter,
) -> Result<(), CoreError> {
    let Some(a) = kriter.a() else {
        return Ok(());
    };
    let k = kriter.k();
    // Uyuşmazlık olamaz (ikisi aynı kodlamadan kurulur); olursa denetim yapılmaz, hiçbir şey
    // reddedilmez. Ölçütün ön koşulu sağlanmıyorsa da (spec §5.1) denetim yapılmaz.
    if kodlama.columns.len() != k
        || plan.tabakalar.len() != kriter.tabaka_sayisi()
        || !kriter.esik_denetlenebilir()
    {
        return Ok(());
    }
    // K1: pₐ = 0,05'teki eşik bir sınırı aşmıyorsa hassasiyeti "0,05" yapmak o engeli kaldırır
    // (iletinin R3a satırı). r pₐ'ya bağlı değildir; seçili pₐ zaten 0,05 ise a o eşiktir ve
    // engelleyen her sınır onu aşar.
    let a_05 = ki_kare_yuzdelik(AcceptanceProb::P05.value(), kriter.r() as f64);
    let v = kriter.v_kosegen();
    let mut ilk: Option<(String, GostergeTuru, f64)> = None;
    let mut diger_sutunlar: Vec<String> = Vec::new();
    let mut p05_yeter = a_05.is_finite();
    for (j, sutun) in kodlama.columns.iter().enumerate() {
        let (kaynak, gosterge) = match sutun {
            EncodedColumn::Numeric { .. } => continue,
            EncodedColumn::MissingIndicator { source } => (*source, GostergeTuru::Eksik),
            EncodedColumn::Dummy { source, level } => {
                (*source, GostergeTuru::Secenek(level.clone()))
            }
        };
        let Some(degisken) = kodlama.variables.iter().find(|v| v.source == kaynak) else {
            continue;
        };
        // Tabakalama sütunları dışarıda kalır (spec §5.1).
        if degisken.role == Role::Stratum {
            continue;
        }
        let v_jj = v[j];
        if !(v_jj > 0.0 && v_jj.is_finite()) {
            continue;
        }
        let Some(d) = tek_tabaka_d_min(kriter, j) else {
            continue;
        };
        let sinir = d * d / v_jj;
        if !asar(sinir, a) {
            continue;
        }
        p05_yeter &= !asar(sinir, a_05);
        match &ilk {
            None => ilk = Some((degisken.header.clone(), gosterge, sinir)),
            Some((ilk_sutun, _, _)) => {
                // Aynı bilginin başka bir göstergesi (ör. ikinci seçeneği) listeye girmez.
                if *ilk_sutun != degisken.header && !diger_sutunlar.contains(&degisken.header) {
                    diger_sutunlar.push(degisken.header.clone());
                }
            }
        }
    }
    match ilk {
        None => Ok(()),
        Some((sutun, gosterge, sinir)) => Err(CoreError::EsikUlasilamaz {
            sutun,
            gosterge,
            sinir,
            a,
            p05_yeter,
            diger_sutunlar,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esitlikte_reddedilmez() {
        assert!(!asar(0.5, 0.5));
        assert!(!asar(0.5 * (1.0 + 1e-10), 0.5));
        assert!(asar(0.5 * (1.0 + 1e-8), 0.5));
        assert!(!asar(0.4, 0.5));
    }

    #[test]
    fn gecersiz_girdide_sinir_yok() {
        assert_eq!(d_min_tabakasiz(0, 5, 10, 1), 0.0);
        assert_eq!(d_min_tabakasiz(5, 0, 10, 1), 0.0);
        assert_eq!(d_min_tabakasiz(6, 6, 10, 1), 0.0);
        assert_eq!(d_min_tabakasiz(5, 5, 10, 11), 0.0);
    }
}
