//! Çıkarım (Görev 5; spec Karar 4, §5.1 madde 1–5, §5.2, §5.9): ε, p(τ₀), kesin eşit kuyruklu
//! güven aralığı, en küçük ulaşılabilir p ve Monte Carlo standart hatası.
//!
//! **Tek işlev** (§5.1 madde 2): g_b(τ₀) = (D_b − τ̂) + τ₀ · (1 − c_b). "Üst uç" g ≥ −ε, "alt uç"
//! g ≤ +ε. Her zaman uç kayıtlar iki sayıma da girer: istatistiği tanımsız olanlar ve düşmeyen
//! tabakalarda sonucu olan herkesi gözlenen grubunda bırakanlar (c_b = 1; §5.1 madde 1,
//! Görev 5 düzeltme turunda genişletilmiş tanım).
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
//! **c_b ≥ 1.** Tanımlı bir kayıtta c_b = 1 ⇔ kayıt her zaman uçtur (`kaydet` bayrağı tam sayı
//! karşılaştırmasıyla koyar). Bayrağı yanlış gelen c_b ≥ 1 kaydı da her zaman uç sayılır;
//! böylece hiçbir kayıt τ₀'dan bağımsız tek yönlü katkı vermez. c_b > 1 zaten oluşmaz: τ'nun
//! hesap biçiminde (Σ m_s · fark / Σ m_s, fark ≤ 1) kayan noktada da c_b ≤ 1'dir.
//!
//! **K2.** Her kayıt ya her zaman uçtur ya da c_b < 1'dir. Bu yüzden τ₀ → +∞ iken p₊ → 1,
//! p₋ → (1 + A)/(B + 1) olur (−∞'da simetrik). Aralık ya iki yanı sonludur ya da bütün gerçek
//! sayılardır; en küçük ulaşılabilir p tam olarak min(1, 2(1 + A)/(B + 1))'dir.

use serde::Serialize;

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
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PDegerleri {
    /// p₊ = (1 + #{g ≥ −ε ya da her zaman uç}) / (B + 1).
    pub arti: f64,
    /// p₋ = (1 + #{g ≤ +ε ya da her zaman uç}) / (B + 1).
    pub eksi: f64,
    /// p = min(1, 2 · min(p₊, p₋)).
    pub p: f64,
}

/// Güven aralığı { τ₀ : p(τ₀) > α } (kapalı; spec §5.1 madde 4–5).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum Aralik {
    /// [alt, üst]; iki sınır da sonludur ve alt ≤ üst (spec K2).
    Sinirli { alt: f64, ust: f64 },
    /// Bütün gerçek sayılar: 2(1 + A)/(B + 1) > α.
    TumGercek,
}

/// Bir kaydın sayımlara katkısı.
enum Katki {
    /// Her τ₀'da iki sayıma da girer.
    HerZamanUc,
    /// Üst sayıma τ₀ ≥ r⁺, alt sayıma τ₀ ≤ r⁻ iken girer.
    Kok { arti: f64, eksi: f64 },
}

/// Bir kaydın katkısı: d = D_b, c = c_b. İki işlev de bunu kullanır; kökler bit düzeyinde aynıdır.
/// c ≥ 1 her zaman uçtur (modül belgesi).
fn katki(d: f64, c: f64, tau_hat: f64, eps: f64) -> Katki {
    if c < 1.0 {
        let a = d - tau_hat;
        let egim = 1.0 - c;
        Katki::Kok {
            arti: (-a - eps) / egim,
            eksi: (-a + eps) / egim,
        }
    } else {
        Katki::HerZamanUc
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
/// - Değilse k = n* − (1 + A) ≥ 1 ve k ≤ B − A (kök sayısı), çünkü n* ≤ B + 1.
/// - Alt sınır: n₊(τ₀) = 1 + A + #{r⁺ ≤ τ₀} ≥ n* olan en küçük τ₀, yani sıralı r⁺'ların k.
///   en küçüğü. Üst sınır: simetrik; sıralı r⁻'ların k. en büyüğü.
pub fn guven_araligi(k: &[CekimKaydi], tau_hat: f64, eps: f64, alfa: f64) -> Aralik {
    let b = b_sayisi(k);
    let mut a = 0u32;
    let mut kok_arti: Vec<f64> = Vec::with_capacity(k.len());
    let mut kok_eksi: Vec<f64> = Vec::with_capacity(k.len());
    for r in k {
        match kayit_katkisi(r, tau_hat, eps) {
            Katki::HerZamanUc => a += 1,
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
    // 1 ≤ k ≤ kök sayısı (belgedeki gerekçe); dizinler bu yüzden her zaman geçerlidir.
    let k_sira = n_yildiz.saturating_sub(a.saturating_add(1)) as usize;
    let alt = k_sira.checked_sub(1).and_then(|i| kok_arti.get(i).copied());
    let ust = kok_eksi
        .len()
        .checked_sub(k_sira)
        .and_then(|i| kok_eksi.get(i).copied());
    match (alt, ust) {
        (Some(alt), Some(ust)) => {
            debug_assert!(alt <= ust, "alt {alt} > üst {ust}");
            Aralik::Sinirli { alt, ust }
        }
        // Erişilemez: k_sira ∈ [1, kök sayısı]. Yine de olursa hiçbir τ₀'ı dışlamayan temkinli
        // sonuç döner.
        _ => {
            debug_assert!(false, "k = {k_sira}, kök sayısı = {}", kok_arti.len());
            Aralik::TumGercek
        }
    }
}
