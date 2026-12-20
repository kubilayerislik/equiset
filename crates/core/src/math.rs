//! Sayısal işlevler: yalnızca `libm` ve dört işlem (platformlar arası bit düzeyinde aynı sonuç).
//!
//! Tanım dışı girdide (`NaN`, geçersiz serbestlik derecesi, `p ∉ (0,1)`) `f64::NAN` döner.

const EPS: f64 = 1e-16;
const EN_COK_YINELEME: usize = 1_000;
const TINY: f64 = 1e-300;

/// ln Γ(x), x > 0 (işaret yok sayılır).
pub fn ln_gamma(x: f64) -> f64 {
    libm::lgamma_r(x).0
}

/// Seri açılımı: P(a, x), x < a + 1 için.
fn gamma_seri(a: f64, x: f64) -> f64 {
    let mut ap = a;
    let mut del = 1.0 / a;
    let mut toplam = del;
    for _ in 0..EN_COK_YINELEME {
        ap += 1.0;
        del *= x / ap;
        toplam += del;
        if del.abs() < toplam.abs() * EPS {
            break;
        }
    }
    toplam * libm::exp(a * libm::log(x) - x - ln_gamma(a))
}

/// Lentz sürekli kesri: Q(a, x), x ≥ a + 1 için.
fn gamma_kesir(a: f64, x: f64) -> f64 {
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..=EN_COK_YINELEME {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY {
            d = TINY;
        }
        c = b + an / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h * libm::exp(a * libm::log(x) - x - ln_gamma(a))
}

fn gamma_gecerli(a: f64, x: f64) -> bool {
    a > 0.0 && x >= 0.0 && !a.is_nan() && !x.is_nan() && a.is_finite()
}

/// Düzenli alt eksik gamma P(a, x).
pub fn gamma_p(a: f64, x: f64) -> f64 {
    if !gamma_gecerli(a, x) {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if x.is_infinite() {
        return 1.0;
    }
    if x < a + 1.0 {
        gamma_seri(a, x)
    } else {
        1.0 - gamma_kesir(a, x)
    }
}

/// Düzenli üst eksik gamma Q(a, x) = 1 − P; kuyrukta kesin olacak biçimde ayrı hesaplanır.
pub fn gamma_q(a: f64, x: f64) -> f64 {
    if !gamma_gecerli(a, x) {
        return f64::NAN;
    }
    if x == 0.0 {
        return 1.0;
    }
    if x.is_infinite() {
        return 0.0;
    }
    if x < a + 1.0 {
        1.0 - gamma_seri(a, x)
    } else {
        gamma_kesir(a, x)
    }
}

/// Eksik beta için Lentz sürekli kesri.
fn beta_kesir(a: f64, b: f64, x: f64) -> f64 {
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=EN_COK_YINELEME {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// Düzenli eksik beta I_x(a, b).
pub fn beta_inc(a: f64, b: f64, x: f64) -> f64 {
    if a.is_nan() || b.is_nan() || x.is_nan() || a <= 0.0 || b <= 0.0 || !(0.0..=1.0).contains(&x) {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if x == 1.0 {
        return 1.0;
    }
    beta_inc_xy(a, b, x, 1.0 - x, libm::log1p(-x))
}

/// I_x(a, b); y = 1 − x ve ln y çağıran tarafından (iptalsiz) verilir. 0 < x < 1.
fn beta_inc_xy(a: f64, b: f64, x: f64, y: f64, ln_y: f64) -> f64 {
    let bt = libm::exp(ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * libm::log(x) + b * ln_y);
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * beta_kesir(a, b, x) / a
    } else {
        1.0 - bt * beta_kesir(b, a, y) / b
    }
}

/// P(χ²(df) ≤ x).
pub fn ki_kare_dagilim(x: f64, df: f64) -> f64 {
    if df.is_nan() || df <= 0.0 || x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    gamma_p(df / 2.0, x / 2.0)
}

/// P(χ²(df) > x).
pub fn ki_kare_ust(x: f64, df: f64) -> f64 {
    if df.is_nan() || df <= 0.0 || x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    gamma_q(df / 2.0, x / 2.0)
}

/// Standart normal yüzdeliğine kaba yaklaşım (Abramowitz–Stegun 26.2.23); yalnızca başlangıç değeri.
fn normal_yuzdelik_kaba(p: f64) -> f64 {
    let (q, isaret) = if p < 0.5 { (p, -1.0) } else { (1.0 - p, 1.0) };
    let t = libm::sqrt(-2.0 * libm::log(q));
    let z = t
        - (2.515_517 + 0.802_853 * t + 0.010_328 * t * t)
            / (1.0 + 1.432_788 * t + 0.189_269 * t * t + 0.001_308 * t * t * t);
    isaret * z
}

/// χ² yoğunluğu.
fn ki_kare_yogunluk(a: f64, df: f64) -> f64 {
    let h = df / 2.0;
    libm::exp((h - 1.0) * libm::log(a) - a / 2.0 - h * core::f64::consts::LN_2 - ln_gamma(h))
}

/// `P(χ²(df) ≤ a) = p` çözümü a; 0 < p < 1.
pub fn ki_kare_yuzdelik(p: f64, df: f64) -> f64 {
    if p.is_nan() || df.is_nan() || !(p > 0.0 && p < 1.0) || df <= 0.0 || df.is_infinite() {
        return f64::NAN;
    }
    // Artan fonksiyon; p > 0,5 iken kesinlik için üst kuyruk kullanılır.
    let f = |a: f64| {
        if p <= 0.5 {
            ki_kare_dagilim(a, df) - p
        } else {
            (1.0 - p) - ki_kare_ust(a, df)
        }
    };
    // Wilson–Hilferty başlangıcı.
    let c = 2.0 / (9.0 * df);
    let w = 1.0 - c + normal_yuzdelik_kaba(p) * libm::sqrt(c);
    let mut a = df * w * w * w;
    if a.is_nan() || a <= 0.0 || !a.is_finite() {
        a = df.max(1e-3) * 0.01;
    }
    // Aralığı kuşatma.
    let (mut alt, mut ust);
    if f(a) < 0.0 {
        alt = a;
        ust = a * 2.0;
        for _ in 0..2_100 {
            if f(ust) >= 0.0 {
                break;
            }
            alt = ust;
            ust *= 2.0;
        }
    } else {
        ust = a;
        alt = a / 2.0;
        for _ in 0..2_100 {
            if f(alt) <= 0.0 {
                break;
            }
            ust = alt;
            alt /= 2.0;
        }
    }
    a = a.clamp(alt, ust);
    for _ in 0..200 {
        let fa = f(a);
        if fa == 0.0 {
            break;
        }
        if fa < 0.0 {
            alt = a;
        } else {
            ust = a;
        }
        let yogunluk = ki_kare_yogunluk(a, df);
        let mut yeni = a - fa / yogunluk;
        if !(yeni > alt && yeni < ust) || !yeni.is_finite() {
            yeni = alt + (ust - alt) / 2.0;
        }
        let adim = (yeni - a).abs();
        a = yeni;
        if adim <= 1e-15 * a {
            break;
        }
    }
    a
}

/// 2·P(T(df) > |t|).
pub fn t_iki_yonlu_p(t: f64, df: f64) -> f64 {
    if t.is_nan() || df.is_nan() || df <= 0.0 {
        return f64::NAN;
    }
    if t.is_infinite() {
        return 0.0;
    }
    let t2 = t * t;
    if t2 == 0.0 {
        return 1.0;
    }
    // x = df/(df+t²) ve y = t²/(df+t²) ayrı hesaplanır: küçük |t|'de 1 − x iptali olmaz.
    let toplam = df + t2;
    let (x, y) = (df / toplam, t2 / toplam);
    // y yuvarlamayla 1'e eşit olabilir (|t| ≫ √df); x hâlâ doğrudur ve kuyruğu belirler.
    if x == 0.0 {
        return 0.0;
    }
    beta_inc_xy(df / 2.0, 0.5, x, y, libm::log(y))
}

/// ln C(n, k), 0 ≤ k ≤ n.
fn ln_binom(n: u64, k: u64) -> f64 {
    ln_gamma(n as f64 + 1.0) - ln_gamma(k as f64 + 1.0) - ln_gamma((n - k) as f64 + 1.0)
}

/// R `dhyper(k, m, n, kk)`: m beyaz, n siyah, kk çekiliş, k beyaz olasılığı.
pub fn hipergeometrik_olasilik(k: u64, m: u64, n: u64, kk: u64) -> f64 {
    let Some(toplam) = m.checked_add(n) else {
        return 0.0;
    };
    if k > m || k > kk || kk - k > n || kk > toplam {
        return 0.0;
    }
    libm::exp(ln_binom(m, k) + ln_binom(n, kk - k) - ln_binom(toplam, kk))
}

/// I_p(a, b) = hedef denkleminin p ∈ (0, 1) kökü; I_p, p'de artandır. İkiye bölme, aralık
/// kayan noktada daralamayacak hâle gelene dek sürer.
fn beta_inc_ters(a: f64, b: f64, hedef: f64) -> f64 {
    let (mut alt, mut ust) = (0.0f64, 1.0f64);
    for _ in 0..EN_COK_YINELEME {
        let orta = 0.5 * (alt + ust);
        if orta <= alt || orta >= ust {
            break;
        }
        if beta_inc(a, b, orta) < hedef {
            alt = orta;
        } else {
            ust = orta;
        }
    }
    0.5 * (alt + ust)
}

/// %95 Clopper–Pearson (kesin, eşit kuyruklu) aralığı; n denemede k başarı. R
/// `binom.test(k, n)$conf.int` ile aynı tanım: alt sınır I_p(k, n − k + 1) = 0,025'in, üst
/// sınır I_p(k + 1, n − k) = 0,975'in kökü. k = 0 → alt 0; k = n → üst 1. k > n ya da n = 0
/// ise `(NaN, NaN)`.
pub fn clopper_pearson(k: u64, n: u64) -> (f64, f64) {
    if n == 0 || k > n {
        return (f64::NAN, f64::NAN);
    }
    let (kf, nf) = (k as f64, n as f64);
    let alt = if k == 0 {
        0.0
    } else {
        beta_inc_ters(kf, nf - kf + 1.0, 0.025)
    };
    let ust = if k == n {
        1.0
    } else {
        beta_inc_ters(kf + 1.0, nf - kf, 0.975)
    };
    (alt, ust)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yakin(x: f64, y: f64, tol: f64) -> bool {
        (x - y).abs() <= tol * y.abs().max(1.0)
    }

    #[test]
    fn bilinen_degerler() {
        // Beklenen değerler R 4.6.1 ile doğrulandı (digits=17).
        assert!(yakin(ln_gamma(0.5), 0.572_364_942_924_700_1, 1e-14)); // ln √π
        assert!(yakin(
            ki_kare_dagilim(3.841_458_820_694_126, 1.0),
            0.95,
            1e-12
        ));
        assert!(yakin(
            ki_kare_yuzdelik(0.95, 1.0),
            3.841_458_820_694_126,
            1e-12
        ));
        assert!(yakin(
            ki_kare_yuzdelik(0.01, 10.0),
            2.558_212_160_187_206,
            1e-12
        ));
        assert!(yakin(
            ki_kare_yuzdelik(0.001, 15.0),
            3.482_684_465_928_954_4,
            1e-11
        ));
        assert!(yakin(
            t_iki_yonlu_p(2.0, 10.0),
            0.073_388_034_770_740_39,
            1e-12
        ));
        assert!(yakin(
            hipergeometrik_olasilik(1, 5, 5, 3),
            0.416_666_666_666_666_85,
            1e-14
        )); // dhyper(1,5,5,3)
    }

    #[test]
    fn yuzdelik_dagilimin_tersi() {
        for df in [1.0, 2.0, 5.0, 13.0, 40.0, 200.0] {
            for p in [1e-6, 0.001, 0.01, 0.05, 0.5, 0.95, 0.999_999] {
                let a = ki_kare_yuzdelik(p, df);
                assert!(yakin(ki_kare_dagilim(a, df), p, 1e-12), "df={df} p={p}");
            }
        }
    }

    #[test]
    fn ust_kuyruk_kesin() {
        let q = ki_kare_ust(200.0, 10.0);
        assert!(q > 0.0 && q < 1e-30); // 1 − P yuvarlanıp 0 olmamalı
        assert!(yakin(gamma_p(3.0, 2.0) + gamma_q(3.0, 2.0), 1.0, 1e-15));
    }

    #[test]
    fn statrs_ile_capraz() {
        use statrs::distribution::{ChiSquared, ContinuousCDF, StudentsT};
        for df in [1.0, 3.0, 10.0, 50.0] {
            let c = ChiSquared::new(df).unwrap();
            for x in [0.1, 1.0, 5.0, 20.0, 80.0] {
                assert!(yakin(ki_kare_dagilim(x, df), c.cdf(x), 1e-10));
            }
            let t = StudentsT::new(0.0, 1.0, df).unwrap();
            for v in [0.2, 1.5, 3.0] {
                assert!(yakin(t_iki_yonlu_p(v, df), 2.0 * (1.0 - t.cdf(v)), 1e-10));
            }
        }
    }

    #[test]
    fn t_kucuk_mutlak_deger() {
        // R: 2*pt(t, df, lower.tail=FALSE), 17 basamak.
        assert!(yakin(
            t_iki_yonlu_p(1e-7, 10.0),
            0.999_999_922_178_323_2,
            1e-9
        ));
        let tablo = [
            (1e-9, 10.0, 0.999_999_999_221_783_2),
            (1e-8, 10.0, 0.999_999_992_217_832_3),
            (1e-7, 10.0, 0.999_999_922_178_323_2),
            (1e-6, 10.0, 0.999_999_221_783_232_1),
            (1e-3, 10.0, 0.999_221_783_374_741),
            (1e-9, 100.0, 0.999_999_999_204_107_6),
            (1e-8, 100.0, 0.999_999_992_041_076_3),
            (1e-7, 100.0, 0.999_999_920_410_762_6),
            (1e-6, 100.0, 0.999_999_204_107_626_1),
            (1e-3, 100.0, 0.999_204_107_760_103_5),
        ];
        for (t, df, beklenen) in tablo {
            assert!(yakin(t_iki_yonlu_p(t, df), beklenen, 1e-9), "t={t} df={df}");
        }
        assert_eq!(t_iki_yonlu_p(0.0, 10.0), 1.0);
    }

    #[test]
    fn t_cok_buyuk_mutlak_deger_kuyrugu() {
        // df = 1 (Cauchy): p = (2/π)·atan(1/t) ≈ 2/(π t); t² + df yuvarlamayla t²'ye eşit olsa da 0 dönmez.
        let t = 3_183_098_861.837_906_4;
        let beklenen = 2.0 / (core::f64::consts::PI * t);
        let p = t_iki_yonlu_p(t, 1.0);
        assert!((p - beklenen).abs() <= 1e-9 * beklenen, "p = {p}");
    }

    /// Plan Görev 3, `clopper_pearson_bilinen`. Beklenen değerler R 4.6.1'de yeniden üretildi
    /// (20 Aralık 2026; `options(digits = 17)`):
    /// `binom.test(0, 10)$conf.int` → 0, 0.30849710781876083;
    /// `binom.test(5, 10)$conf.int` → 0.18708602844739858, 0.81291397155260148;
    /// `binom.test(3, 7)$conf.int` → 0.09898827844250789, 0.81594843235991699;
    /// `binom.test(40, 100000)$conf.int` → 0.00028578075975967463, 0.00054464706339974855.
    /// Göreli tolerans 1e-9. Kaynakta değerler, aynı f64'ü veren en kısa yazımla durur.
    #[test]
    fn clopper_pearson_bilinen() {
        let goreli = |x: f64, y: f64| (x - y).abs() <= 1e-9 * y.abs();
        let (a, u) = clopper_pearson(0, 10);
        assert_eq!(a, 0.0);
        assert!(goreli(u, 0.308_497_107_818_760_83), "{u}");
        for (k, n, alt, ust) in [
            (5, 10, 0.187_086_028_447_398_58, 0.812_913_971_552_601_5),
            (3, 7, 0.098_988_278_442_507_89, 0.815_948_432_359_917),
            (
                40,
                100_000,
                0.000_285_780_759_759_674_6,
                0.000_544_647_063_399_748_6,
            ),
        ] {
            let (a, u) = clopper_pearson(k, n);
            assert!(goreli(a, alt), "({k}, {n}) alt {a}");
            assert!(goreli(u, ust), "({k}, {n}) üst {u}");
        }
        // k = n → üst sınır 1; simetri: (10, 10) alt = 1 − (0, 10) üst.
        let (a, u) = clopper_pearson(10, 10);
        assert_eq!(u, 1.0);
        assert!(goreli(a, 1.0 - 0.308_497_107_818_760_83), "{a}");
    }

    #[test]
    fn tanim_disi_nan() {
        assert!(ki_kare_yuzdelik(0.0, 3.0).is_nan() && ki_kare_yuzdelik(1.0, 3.0).is_nan());
        assert!(ki_kare_dagilim(1.0, -1.0).is_nan());
    }
}
