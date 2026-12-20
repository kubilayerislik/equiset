//! Çıkarım (Görev 5; spec Karar 4, §5.1 madde 1–5, §5.2, §5.9): ε, p(τ₀), kesin eşit kuyruklu
//! güven aralığı, en küçük ulaşılabilir p ve Monte Carlo standart hatası.
//!
//! **Tek işlev** (§5.1 madde 2): g_b(τ₀) = (D_b − τ̂) + τ₀ · (1 − c_b). "Üst uç" g ≥ −ε, "alt uç"
//! g ≤ +ε. Her zaman uç kayıtlar (tanımsız ya da gözlenenle aynı bölünme) iki sayıma da girer.
//!
//! **Kökler.** c_b < 1 iken g_b, τ₀ ile artar. Bu yüzden:
//! - g_b(τ₀) ≥ −ε ⇔ τ₀ ≥ r⁺_b = (−(D_b − τ̂) − ε) / (1 − c_b);
//! - g_b(τ₀) ≤ +ε ⇔ τ₀ ≤ r⁻_b = (−(D_b − τ̂) + ε) / (1 − c_b).
//!
//! `p_degerleri` ve `guven_araligi` bu kökleri aynı işlemlerle hesaplar ve karşılaştırmayı
//! köklerle yapar. Böylece aralık, kayan noktada da tam olarak { τ₀ : p(τ₀) > α } kümesidir.
//! τ₀ = 0'da kök karşılaştırması g'nin doğrudan karşılaştırmasıyla bit düzeyinde aynı sonucu
//! verir: 0 ≥ r⁺ ⇔ −(D − τ̂) − ε ≤ 0 ⇔ D − τ̂ ≥ −ε (bölen pozitif; yuvarlama işareti korur).
//!
//! **c_b ≥ 1.** Gözlenen bölünmeyle aynı bölen atamalar her zaman uçtur. c_b = 1 olup her zaman
//! uç olmayan kayıtlarda (gözlenende kalan bir tabaka bu atamada düşmüştür) g sabittir: katkı
//! τ₀'a bağlı değildir ve D − τ̂'nın ±ε'a göre işaretiyle verilir. c_b matematikte ≤ 1'dir ve
//! τ'nun hesap biçiminde (Σ m_s · fark / Σ m_s, fark ≤ 1) kayan noktada da 1'i aşmaz; yine de
//! c_b > 1 gelirse eğim 0 alınır (c_b = 1 gibi sabit katkı), işaret ters dönmez.

use crate::analiz::istatistik::CekimKaydi;

/// ε = 10⁻⁹ · max(1, maxᵢ |Yᵢ|); maksimum analize giren kişilerin Y'leri üzerinden (spec §5.1
/// madde 2). 1e9'a bölünür: 1e9 kayan noktada tamdır, 1e-9 değildir. Böylece sonuç
/// m · 10⁻⁹'un en yakın kayan nokta değeridir (ör. m = 1e12'de tam 1e3; 1e-9 · 1e12 ise
/// 1000.0000000000001 verir).
pub fn epsilon(y_analiz: &[f64]) -> f64 {
    let m = y_analiz.iter().fold(1.0f64, |m, y| m.max(y.abs()));
    m / 1e9
}

/// Tek yönlü p değerleri ve iki yönlü p (spec §5.1 madde 3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PDegerleri {
    /// p₊ = (1 + #{g ≥ −ε ya da her zaman uç}) / (B + 1).
    pub arti: f64,
    /// p₋ = (1 + #{g ≤ +ε ya da her zaman uç}) / (B + 1).
    pub eksi: f64,
    /// p = min(1, 2 · min(p₊, p₋)).
    pub p: f64,
}

/// Güven aralığı { τ₀ : p(τ₀) > α } (kapalı; spec §5.1 madde 4–5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Aralik {
    /// [alt, üst]. Spec K2'nin durumunda iki sınır da sonludur. c_b = 1 olup her zaman uç
    /// olmayan kayıtların sabit katkısı bir yanı sınırsız yapabilir: o zaman o sınır ±∞'dur
    /// (alt = −∞ ya da üst = +∞). Hiçbir τ₀'da p > α değilse alt > üst ya da alt = üst = ±∞'dur.
    Sinirli { alt: f64, ust: f64 },
    /// Bütün gerçek sayılar: 2(1 + A)/(B + 1) > α.
    TumGercek,
}

/// Bir kaydın sayımlara katkısı.
enum Katki {
    /// Her τ₀'da iki sayıma da girer.
    HerZamanUc,
    /// τ₀'a bağlı değil: (üst sayıma girer mi, alt sayıma girer mi).
    Sabit(bool, bool),
    /// Üst sayıma τ₀ ≥ r⁺, alt sayıma τ₀ ≤ r⁻ iken girer.
    Kok { arti: f64, eksi: f64 },
}

/// Bir kaydın katkısı: d = D_b, c = c_b. İki işlev de bunu kullanır; kökler bit düzeyinde aynıdır.
fn katki(d: f64, c: f64, tau_hat: f64, eps: f64) -> Katki {
    let a = d - tau_hat;
    if c < 1.0 {
        let egim = 1.0 - c;
        Katki::Kok {
            arti: (-a - eps) / egim,
            eksi: (-a + eps) / egim,
        }
    } else {
        Katki::Sabit(a >= -eps, a <= eps)
    }
}

fn kayit_katkisi(r: &CekimKaydi, tau_hat: f64, eps: f64) -> Katki {
    match (r.d_y, r.c) {
        (Some(d), Some(c)) if !r.her_zaman_uc => katki(d, c, tau_hat, eps),
        _ => Katki::HerZamanUc,
    }
}

/// Tek yönlü p: n / (B + 1).
fn tek_yonlu(n: u32, b: u32) -> f64 {
    f64::from(n) / (f64::from(b) + 1.0)
}

/// İki yönlü p: min(1, 2 · min(p₊, p₋)).
fn iki_yonlu(arti: f64, eksi: f64) -> f64 {
    (2.0 * arti.min(eksi)).min(1.0)
}

fn sayimlar(katkilar: impl Iterator<Item = Katki>, tau0: f64) -> (u32, u32, u32) {
    let (mut b, mut arti, mut eksi) = (0u32, 1u32, 1u32);
    for k in katkilar {
        b += 1;
        let (u, l) = match k {
            Katki::HerZamanUc => (true, true),
            Katki::Sabit(u, l) => (u, l),
            Katki::Kok { arti, eksi } => (tau0 >= arti, tau0 <= eksi),
        };
        arti += u32::from(u);
        eksi += u32::from(l);
    }
    (b, arti, eksi)
}

fn pdegerleri(b: u32, arti: u32, eksi: u32) -> PDegerleri {
    let (arti, eksi) = (tek_yonlu(arti, b), tek_yonlu(eksi, b));
    PDegerleri {
        arti,
        eksi,
        p: iki_yonlu(arti, eksi),
    }
}

fn b_sayisi(k: &[CekimKaydi]) -> u32 {
    u32::try_from(k.len()).unwrap_or(u32::MAX)
}

/// p₊(τ₀), p₋(τ₀) ve p(τ₀) (spec §5.1 madde 3). B = `k.len()`.
pub fn p_degerleri(k: &[CekimKaydi], tau_hat: f64, tau0: f64, eps: f64) -> PDegerleri {
    let (b, arti, eksi) = sayimlar(k.iter().map(|r| kayit_katkisi(r, tau_hat, eps)), tau0);
    debug_assert_eq!(b, b_sayisi(k));
    pdegerleri(b, arti, eksi)
}

/// Ayrılma testi (spec §5.2): aynı sayım, D_b yerine kaydın `ayrilma`'sı, τ̂ yerine gözlenen
/// ayrılma farkı, c = 0, τ₀ = 0; her zaman uç kayıt yoktur (ayrılma her atamada tanımlıdır).
pub fn ayrilma_p_degerleri(k: &[CekimKaydi], gozlenen: f64, eps: f64) -> PDegerleri {
    let (b, arti, eksi) = sayimlar(k.iter().map(|r| katki(r.ayrilma, 0.0, gozlenen, eps)), 0.0);
    pdegerleri(b, arti, eksi)
}

/// Ulaşılabilir en küçük p: min(1, 2(1 + A)/(B + 1)) (spec §5.1 madde 5).
pub fn en_kucuk_p(a: u32, b: u32) -> f64 {
    let t = tek_yonlu(a.saturating_add(1), b);
    iki_yonlu(t, t)
}

/// Monte Carlo SE = 2 · √(p̃(1 − p̃)/B), p̃ = min(p₊, p₋) (spec §5.9). `p`, τ₀ = 0'daki değerlerdir.
pub fn mc_se(p: &PDegerleri, b: u32) -> f64 {
    let pt = p.arti.min(p.eksi);
    2.0 * (pt * (1.0 - pt) / f64::from(b)).sqrt()
}

/// Kesin eşit kuyruklu güven aralığı { τ₀ : p(τ₀) > α } (spec Karar 4, §5.1 madde 4–5).
///
/// p > α ⇔ min(1, 2 · p₊) > α ve min(1, 2 · p₋) > α. n*, bu koşulu sağlayan en küçük sayımdır.
/// - 2(1 + A)/(B + 1) > α ise her τ₀'da sağlanır: `TumGercek`.
/// - Alt sınır: n₊(τ₀) = 1 + A + (sabit üst katkılar) + #{r⁺ ≤ τ₀} ≥ n* olan en küçük τ₀; yani
///   k₊ = n* − (1 + A + sabit üst) olmak üzere sıralı r⁺'ların k₊. en küçüğü.
/// - Üst sınır: simetrik; sıralı r⁻'ların k₋. en büyüğü.
/// - k ≤ 0 ise o yan sınırsızdır (±∞); k kök sayısını aşarsa o yanda koşul hiç sağlanmaz.
pub fn guven_araligi(k: &[CekimKaydi], tau_hat: f64, eps: f64, alfa: f64) -> Aralik {
    let b = b_sayisi(k);
    let mut a = 0u32;
    let (mut sabit_arti, mut sabit_eksi) = (0u32, 0u32);
    let mut kok_arti: Vec<f64> = Vec::with_capacity(k.len());
    let mut kok_eksi: Vec<f64> = Vec::with_capacity(k.len());
    for r in k {
        match kayit_katkisi(r, tau_hat, eps) {
            Katki::HerZamanUc => a += 1,
            Katki::Sabit(u, l) => {
                sabit_arti += u32::from(u);
                sabit_eksi += u32::from(l);
            }
            Katki::Kok { arti, eksi } => {
                kok_arti.push(arti);
                kok_eksi.push(eksi);
            }
        }
    }
    if en_kucuk_p(a, b) > alfa {
        return Aralik::TumGercek;
    }
    // n* = min { n : min(1, 2 · n/(B + 1)) > α }; n = B + 1'de değer 1 > α olduğundan vardır.
    let n_yildiz = (0..=b.saturating_add(1))
        .find(|&n| iki_yonlu(tek_yonlu(n, b), tek_yonlu(n, b)) > alfa)
        .unwrap_or(b.saturating_add(1));
    kok_arti.sort_by(f64::total_cmp);
    kok_eksi.sort_by(f64::total_cmp);
    let gereken = |taban: u32| i64::from(n_yildiz) - i64::from(taban);
    let k_arti = gereken(1 + a + sabit_arti);
    let k_eksi = gereken(1 + a + sabit_eksi);
    let alt = if k_arti <= 0 {
        f64::NEG_INFINITY
    } else {
        usize::try_from(k_arti - 1)
            .ok()
            .and_then(|i| kok_arti.get(i).copied())
            .unwrap_or(f64::INFINITY)
    };
    let ust = if k_eksi <= 0 {
        f64::INFINITY
    } else {
        usize::try_from(k_eksi)
            .ok()
            .and_then(|i| kok_eksi.len().checked_sub(i))
            .and_then(|i| kok_eksi.get(i).copied())
            .unwrap_or(f64::NEG_INFINITY)
    };
    Aralik::Sinirli { alt, ust }
}
