//! Analiz modu, Görev 5: ε, p(τ₀), kesin eşit kuyruklu güven aralığı, en küçük ulaşılabilir p ve
//! Monte Carlo SE (spec Karar 4, §5.1 madde 1–5, §5.2, §5.9; sentetik kayıtlar).
//!
//! Kayıtlar (`CekimKaydi`) doğrudan kurulur. Başvuru sayımı (`g_sayimi`) spec'in tek işlevini
//! harfiyen uygular: g_b(τ₀) = (D_b − τ̂) + τ₀ · (1 − c_b); üst uç g ≥ −ε, alt uç g ≤ +ε; her
//! zaman uç kayıtlar iki sayıma da girer.

use equiset_core::analiz::istatistik::CekimKaydi;
use equiset_core::analiz::{
    Aralik, PDegerleri, ayrilma_p_degerleri, en_kucuk_p, epsilon, guven_araligi, mc_se, p_degerleri,
};
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

/// c < 1, her zaman uç olmayan kayıt.
fn kayit(d: f64, c: f64) -> CekimKaydi {
    CekimKaydi {
        d_y: Some(d),
        c: Some(c),
        ayrilma: 0.0,
        her_zaman_uc: false,
        ozet: 0,
    }
}

/// Tanımsız kayıt (bütün tabakalar düştü): her zaman uç.
fn tanimsiz() -> CekimKaydi {
    CekimKaydi {
        d_y: None,
        c: None,
        ayrilma: 0.0,
        her_zaman_uc: true,
        ozet: 0,
    }
}

/// Sonucu olanları gözlenenle aynı bölen kayıt: c = 1, her zaman uç.
fn ayni_bolunme(d: f64) -> CekimKaydi {
    CekimKaydi {
        d_y: Some(d),
        c: Some(1.0),
        ayrilma: 0.0,
        her_zaman_uc: true,
        ozet: 0,
    }
}

/// c = 1 ama bayrağı yanlış. `kaydet` bunu üretmez: genişletilmiş tanımla (spec §5.1 madde 1,
/// Görev 5 düzeltme turu) c = 1 olan her tanımlı kayıt her zaman uçtur. Çıkarım böyle bir kaydı
/// da her zaman uç sayar.
fn c_bir_isaretsiz(d: f64) -> CekimKaydi {
    CekimKaydi {
        d_y: Some(d),
        c: Some(1.0),
        ayrilma: 0.0,
        her_zaman_uc: false,
        ozet: 0,
    }
}

/// Spec §5.1 madde 2–3'ün harfiyen uygulaması: (n₊, n₋), 1 dahil.
fn g_sayimi(k: &[CekimKaydi], tau_hat: f64, tau0: f64, eps: f64) -> (u32, u32) {
    let (mut arti, mut eksi) = (1u32, 1u32);
    for r in k {
        match (r.d_y, r.c) {
            (Some(d), Some(c)) if !r.her_zaman_uc => {
                let g = (d - tau_hat) + tau0 * (1.0 - c);
                arti += u32::from(g >= -eps);
                eksi += u32::from(g <= eps);
            }
            _ => {
                arti += 1;
                eksi += 1;
            }
        }
    }
    (arti, eksi)
}

/// (n₊, n₋) sayımlarından p değerleri, spec §5.1 madde 3.
fn sayimdan(arti: u32, eksi: u32, b: usize) -> PDegerleri {
    let payda = (b + 1) as f64;
    let (a, e) = (f64::from(arti) / payda, f64::from(eksi) / payda);
    PDegerleri {
        arti: a,
        eksi: e,
        p: (2.0 * a.min(e)).min(1.0),
    }
}

fn icinde(a: &Aralik, t: f64) -> bool {
    match *a {
        Aralik::TumGercek => true,
        Aralik::Sinirli { alt, ust } => alt <= t && t <= ust,
    }
}

fn her_zaman_uc_sayisi(k: &[CekimKaydi]) -> u32 {
    k.iter().filter(|r| r.her_zaman_uc).count() as u32
}

/// İki yönlü p 1'e kırpılır (spec §5.1 madde 3: p = min(1, 2 · min(p₊, p₋)); Görev 20e, C; proje
/// sahibi, 2 Ocak 2027). Bozulmamış kayıtlar (D'ler farklı, SD > 0), τ̂ = 0, τ₀ = 0, B = 6,
/// ε = 1e-9: D = −2, −1, 0, 0, 1, 2. Üst uç (g ≥ −ε): 0, 0, 1, 2; alt uç (g ≤ ε): −2, −1, 0, 0.
/// n₊ = n₋ = 1 + 4 = 5; p₊ = p₋ = 5/7 > 0,5; 2 · 5/7 = 10/7 > 1, p = 1. Etki testinin (`p_degerleri`)
/// ve ayrılma testinin (`ayrilma_p_degerleri`) ikisi de kırpar.
#[test]
fn p_bire_kirpilir() {
    let k: Vec<CekimKaydi> = [-2.0, -1.0, 0.0, 0.0, 1.0, 2.0]
        .into_iter()
        .map(|d| kayit(d, 0.5))
        .collect();
    let eps = 1e-9;
    assert_eq!(g_sayimi(&k, 0.0, 0.0, eps), (5, 5));
    let p = p_degerleri(&k, 0.0, 0.0, eps);
    assert_eq!((p.arti, p.eksi), (5.0 / 7.0, 5.0 / 7.0));
    assert!(2.0 * p.arti.min(p.eksi) > 1.0);
    assert_eq!(p.p, 1.0);
    assert_eq!(p, sayimdan(5, 5, 6));

    // Ayrılma testi: aynı sayım, kaydın `ayrilma`'sı ile.
    let ayr: Vec<CekimKaydi> = k
        .iter()
        .map(|r| CekimKaydi {
            ayrilma: r.d_y.unwrap(),
            ..*r
        })
        .collect();
    let pa = ayrilma_p_degerleri(&ayr, 0.0, eps);
    assert_eq!((pa.arti, pa.eksi, pa.p), (5.0 / 7.0, 5.0 / 7.0, 1.0));
}

/// B = 9, τ̂ = 1, ε = 1e-9 (|Y| ≤ 1). Kayıtlar ve a = D − τ̂:
///
/// | # | D | c | a | τ₀ = 0'da | τ₀ = −10'da g = a + τ₀(1 − c) |
/// |---|---|---|---|---|---|
/// | 1 | 3 | 0,2 | 2 | üst | 2 − 8 = −6: alt |
/// | 2 | 1 | 0,5 | 0 (bağ) | iki yön | 0 − 5 = −5: alt |
/// | 3 | 3,5 | 0,1 | 2,5 | üst | 2,5 − 9 = −6,5: alt |
/// | 4 | 2 | 0,3 | 1 | üst | 1 − 7 = −6: alt |
/// | 5 | 1,5 | −0,2 | 0,5 | üst | 0,5 − 12 = −11,5: alt |
/// | 6 | tanımsız | – | – | iki yön (her zaman uç) | iki yön |
/// | 7 | 1 + 1e-10 | 0 | ≈ 1e-10 (ε içinde bağ) | iki yön | ≈ −10: alt |
/// | 8 | 4 | 0,6 | 3 | üst | 3 − 4 = −1: alt |
/// | 9 | 5 | 0,4 | 4 | üst | 4 − 6 = −2: alt |
///
/// τ₀ = 0: n₊ = 1 + 1 (kayıt 6) + 8 (1, 2, 3, 4, 5, 7, 8, 9) = 10,
/// n₋ = 1 + 1 (kayıt 6) + 2 (bağlı 2 ve 7) = 4. p₊ = 10/10 = 1, p₋ = 4/10 = 0,4, p = min(1, 0,8) = 0,8.
/// τ₀ = −10: n₊ = 1 + 1 (yalnızca 6) = 2, n₋ = 1 + 1 + 8 = 10. p₊ = 0,2, p₋ = 1, p = 0,4.
#[test]
fn bilinen_kucuk_ornek() {
    let k = vec![
        kayit(3.0, 0.2),
        kayit(1.0, 0.5),
        kayit(3.5, 0.1),
        kayit(2.0, 0.3),
        kayit(1.5, -0.2),
        tanimsiz(),
        kayit(1.0 + 1e-10, 0.0),
        kayit(4.0, 0.6),
        kayit(5.0, 0.4),
    ];
    let eps = epsilon(&[1.0, -0.5]);
    assert_eq!(eps, 1e-9);

    let p0 = p_degerleri(&k, 1.0, 0.0, eps);
    assert_eq!(p0.arti, 10.0 / 10.0);
    assert_eq!(p0.eksi, 4.0 / 10.0);
    assert_eq!(p0.p, 2.0 * (4.0 / 10.0));
    assert_eq!(p0, sayimdan(10, 4, 9));

    let p10 = p_degerleri(&k, 1.0, -10.0, eps);
    assert_eq!(p10.arti, 2.0 / 10.0);
    assert_eq!(p10.eksi, 10.0 / 10.0);
    assert_eq!(p10.p, 2.0 * (2.0 / 10.0));

    // Başvuru sayımıyla aynı.
    assert_eq!(g_sayimi(&k, 1.0, 0.0, eps), (10, 4));
    assert_eq!(g_sayimi(&k, 1.0, -10.0, eps), (2, 10));

    // Bağ, ε dışına çıkınca yalnızca bir yönde sayılır: kayıt 7, a ≈ 2e-9 > ε.
    let mut k2 = k.clone();
    k2[6] = kayit(1.0 + 2e-9, 0.0);
    let p = p_degerleri(&k2, 1.0, 0.0, eps);
    assert_eq!(p.eksi, 3.0 / 10.0);
    assert_eq!(p.arti, 10.0 / 10.0);
}

/// 99 kayıt, D_b = b/10 (b = 0…98), c = 0,5, τ̂ = 4,9, A = 0, α = 0,05.
/// p > α ⇔ n > 2,5 ⇔ n ≥ 3; n₊ = 1 + #{r⁺ ≤ τ₀}, yani alt sınır 2. en küçük r⁺'dır.
/// r⁺_b = (−(D_b − 4,9) − ε) / 0,5 = 2(4,9 − D_b) − 2ε; en küçük ikisi D = 9,8 ve 9,7:
/// alt ≈ 2(4,9 − 9,7) = −9,6. Simetrik olarak üst ≈ 2(4,9 − 0,1) = 9,6.
fn dizi_99() -> Vec<CekimKaydi> {
    (0..99).map(|b| kayit(f64::from(b) / 10.0, 0.5)).collect()
}

#[test]
fn kapali_aralik() {
    let k = dizi_99();
    let eps = 1e-9;
    let a = guven_araligi(&k, 4.9, eps, 0.05);
    let Aralik::Sinirli { alt, ust } = a else {
        panic!("sınırlı beklenir: {a:?}");
    };
    assert!((alt + 9.6).abs() < 1e-6, "alt = {alt}");
    assert!((ust - 9.6).abs() < 1e-6, "üst = {ust}");
    // Sınır noktalarında p > α (kapalı), hemen dışında p ≤ α.
    assert!(p_degerleri(&k, 4.9, alt, eps).p > 0.05);
    assert!(p_degerleri(&k, 4.9, ust, eps).p > 0.05);
    assert!(p_degerleri(&k, 4.9, alt.next_down(), eps).p <= 0.05);
    assert!(p_degerleri(&k, 4.9, ust.next_up(), eps).p <= 0.05);
    // Sınırda bağlı kayıt iki yönde sayılır: alt sınırda D = 9,7 kaydının g'si ≈ −ε.
    assert_eq!(p_degerleri(&k, 4.9, alt, eps).arti, 3.0 / 100.0);
}

#[test]
fn sinirsiz() {
    // B = 100, D = b, c = 0, τ̂ = 50.
    let duz = |uc: usize| -> Vec<CekimKaydi> {
        (0..100)
            .map(|b| {
                if b < uc {
                    tanimsiz()
                } else {
                    kayit(f64::from(b as u32), 0.0)
                }
            })
            .collect()
    };
    // A = 2: 2 · 3/101 ≈ 0,0594 > 0,05.
    let k = duz(2);
    assert!(en_kucuk_p(2, 100) > 0.05);
    assert_eq!(guven_araligi(&k, 50.0, 1e-9, 0.05), Aralik::TumGercek);
    for t in [-1e9, -100.0, 0.0, 50.0, 1e9] {
        assert!(p_degerleri(&k, 50.0, t, 1e-9).p > 0.05, "τ₀ = {t}");
    }
    // A = 1: 2 · 2/101 ≈ 0,0396 ≤ 0,05.
    let k = duz(1);
    assert!(en_kucuk_p(1, 100) <= 0.05);
    match guven_araligi(&k, 50.0, 1e-9, 0.05) {
        Aralik::Sinirli { alt, ust } => {
            assert!(
                alt.is_finite() && ust.is_finite() && alt <= ust,
                "{alt} {ust}"
            );
        }
        a => panic!("sınırlı beklenir: {a:?}"),
    }
    // A = 0, α = 0,01: 2/101 ≈ 0,0198 > 0,01.
    let k = duz(0);
    assert_eq!(guven_araligi(&k, 50.0, 1e-9, 0.01), Aralik::TumGercek);
    assert!(matches!(
        guven_araligi(&k, 50.0, 1e-9, 0.05),
        Aralik::Sinirli { .. }
    ));
}

#[test]
fn epsilon_olcek() {
    assert_eq!(epsilon(&[1e12, -3.0, 2.5e11]), 1e3);
    assert_eq!(epsilon(&[-1e12, 3.0]), 1e3);
    assert_eq!(epsilon(&[0.5, -1.0, 0.0]), 1e-9);
    assert_eq!(epsilon(&[]), 1e-9);
    assert_eq!(epsilon(&[-4.0]), 4e-9);
}

#[test]
fn en_kucuk_p_ve_mc_se() {
    assert_eq!(en_kucuk_p(0, 10_000), 2.0 * (1.0 / 10_001.0));
    assert_eq!(en_kucuk_p(4, 10_000), 2.0 * (5.0 / 10_001.0));
    assert_eq!(en_kucuk_p(5, 9), 1.0);
    let p = PDegerleri {
        arti: 0.2,
        eksi: 0.5,
        p: 0.4,
    };
    assert_eq!(mc_se(&p, 10_000), 2.0 * (0.2f64 * 0.8 / 10_000.0).sqrt());
    let p = PDegerleri {
        arti: 0.9,
        eksi: 0.1,
        p: 0.2,
    };
    assert_eq!(mc_se(&p, 100), 2.0 * (0.1f64 * 0.9 / 100.0).sqrt());
}

/// Ayrılma testi (spec §5.2): aynı işlev, `d_y` yerine `ayrilma`, c = 0, τ₀ = 0, her zaman uç
/// yok. Tanımsız ve "her zaman uç" kayıtlar da yalnızca ayrılmalarıyla sayılır.
///
/// Gözlenen ayrılma 0,1, ε = 1e-9. Ayrılmalar: −0,2, 0,1 (bağ), 0,3, 0, 0,1 + 1e-12 (bağ):
/// n₊ = 1 + {0,1; 0,3; bağ} = 4, n₋ = 1 + {−0,2; 0,1; 0; bağ} = 5; B = 5.
#[test]
fn ayrilma_testi() {
    let mut k = vec![
        kayit(1.0, 0.5),
        tanimsiz(),
        ayni_bolunme(2.0),
        kayit(3.0, 0.2),
        c_bir_isaretsiz(7.0),
    ];
    for (r, a) in k.iter_mut().zip([-0.2, 0.1, 0.3, 0.0, 0.1 + 1e-12]) {
        r.ayrilma = a;
    }
    let p = ayrilma_p_degerleri(&k, 0.1, 1e-9);
    assert_eq!(p, sayimdan(4, 5, 5));
    // Eşlenmiş kayıtlarla p_degerleri aynı sonucu verir.
    let eslenmis: Vec<CekimKaydi> = k
        .iter()
        .map(|r| CekimKaydi {
            d_y: Some(r.ayrilma),
            c: Some(0.0),
            her_zaman_uc: false,
            ..*r
        })
        .collect();
    assert_eq!(p, p_degerleri(&eslenmis, 0.1, 0.0, 1e-9));
}

/// c = 1 olan kayıtlar her zaman uçtur (spec §5.1 madde 1, genişletilmiş tanım; Görev 5
/// düzeltme turu). Bayrağı yanlış gelse de çıkarım onları her zaman uç sayar. Böylece tek yanı
/// sınırsız aralık oluşmaz ve en küçük p, en_kucuk_p(A, B)'dir ve τ₀ → ±∞'da ulaşılır.
///
/// (1) B = 100: 1 kayıt c = 1, D = 10 > τ̂ = 0; 99 kayıt D = b − 49, c = 0. A = 1:
/// 2 · 2/101 ≈ 0,0396 ≤ 0,05 → iki yanı sonlu.
/// (2) Aynı dizide 30 kayıt c = 1 (eski sürümde alt = −∞ veriyordu): A = 30, 2 · 31/101 > 0,05 →
/// bütün gerçek sayılar.
#[test]
fn c_bir_her_zaman_uc() {
    for isaretli in [true, false] {
        let c_bir = |d| {
            if isaretli {
                ayni_bolunme(d)
            } else {
                c_bir_isaretsiz(d)
            }
        };
        let mut k = vec![c_bir(10.0)];
        k.extend((0..99).map(|b| kayit(f64::from(b) - 49.0, 0.0)));
        let a = guven_araligi(&k, 0.0, 1e-9, 0.05);
        let Aralik::Sinirli { alt, ust } = a else {
            panic!("sınırlı beklenir: {a:?}");
        };
        assert!(alt.is_finite() && ust.is_finite() && alt <= ust, "{a:?}");
        assert!(p_degerleri(&k, 0.0, alt, 1e-9).p > 0.05);
        assert!(p_degerleri(&k, 0.0, alt.next_down(), 1e-9).p <= 0.05);
        assert!(p_degerleri(&k, 0.0, ust, 1e-9).p > 0.05);
        assert!(p_degerleri(&k, 0.0, ust.next_up(), 1e-9).p <= 0.05);
        // En küçük p kesindir ve iki uçta ulaşılır.
        for t in [-1e12, 1e12] {
            assert_eq!(
                p_degerleri(&k, 0.0, t, 1e-9).p,
                en_kucuk_p(1, 100),
                "τ₀ = {t}"
            );
        }

        let mut k: Vec<CekimKaydi> = (0..30).map(|_| c_bir(10.0)).collect();
        k.extend((0..70).map(|b| kayit(f64::from(b) - 35.0, 0.0)));
        assert_eq!(guven_araligi(&k, 0.0, 1e-9, 0.05), Aralik::TumGercek);
        for t in [-1e12, 1e12] {
            assert_eq!(
                p_degerleri(&k, 0.0, t, 1e-9).p,
                en_kucuk_p(30, 100),
                "τ₀ = {t}"
            );
        }
    }
}

// ---- proptest ----

/// Rastgele kayıt dizisi: 50–500 kayıt; D ve τ̂ yarım tam sayılardan (çok bağ), bazıları ε
/// içinde ya da hemen dışında; c < 1 değerleri, c = 1 (her zaman uç) ve tanımsızlar.
/// `isaretsiz_binde` > 0 ise binde o kadar kayıt c = 1 ama bayrağı yanlış gelir.
fn kayit_stratejisi(isaretsiz_binde: u32) -> impl Strategy<Value = CekimKaydi> {
    let c_degerleri = prop::sample::select(vec![-1.0, -0.5, 0.0, 0.25, 0.5, 2.0 / 3.0, 0.75, 0.9]);
    (0u32..1000, -8i32..=8, c_degerleri, 0u32..4).prop_map(move |(tur, d, c, bag)| {
        let d = f64::from(d) / 2.0;
        // ε = 4e-9: 3e-9 içeride, 6e-9 dışarıda.
        let d = match bag {
            1 => d + 3e-9,
            2 => d - 6e-9,
            _ => d,
        };
        match tur {
            0..2 => tanimsiz(),
            2..6 => ayni_bolunme(d),
            t if t < 6 + isaretsiz_binde => c_bir_isaretsiz(d),
            _ => kayit(d, c),
        }
    })
}

fn dizi_stratejisi_ile(isaretsiz_binde: u32) -> impl Strategy<Value = (Vec<CekimKaydi>, f64)> {
    (
        prop::collection::vec(kayit_stratejisi(isaretsiz_binde), 50..=500),
        -10i32..=10,
    )
        .prop_map(|(k, t)| (k, f64::from(t) / 2.0))
}

fn dizi_stratejisi() -> impl Strategy<Value = (Vec<CekimKaydi>, f64)> {
    dizi_stratejisi_ile(0)
}

const EPS_PROP: f64 = 4e-9;

/// Spec formülüyle kökler, (−(D − τ̂) ∓ ε)/(1 − c), sıralı; yalnızca ızgarada köke yakın
/// noktaları ayıklamak için.
fn kokler(k: &[CekimKaydi], tau_hat: f64, eps: f64) -> Vec<f64> {
    let mut v: Vec<f64> = k
        .iter()
        .filter(|r| !r.her_zaman_uc)
        .filter_map(|r| Some((r.d_y?, r.c?)))
        .flat_map(|(d, c)| {
            [
                (-(d - tau_hat) - eps) / (1.0 - c),
                (-(d - tau_hat) + eps) / (1.0 - c),
            ]
        })
        .collect();
    v.sort_by(f64::total_cmp);
    v
}

/// τ₀ sıralı köklerden birine göreli 1e-12'den yakın mı.
fn koke_yakin(kokler: &[f64], tau0: f64) -> bool {
    let i = kokler.partition_point(|&r| r < tau0);
    [i.checked_sub(1), Some(i)]
        .into_iter()
        .flatten()
        .filter_map(|j| kokler.get(j))
        .any(|&r| (tau0 - r).abs() <= 1e-12 * r.abs().max(1.0))
}

/// Sabit tohum: CI belirlenimcidir. Tohum sabit olduğu için hata kaydı dosyası yazılmaz.
fn yapilandirma(cases: u32, tohum: u64) -> ProptestConfig {
    ProptestConfig {
        cases,
        rng_seed: RngSeed::Fixed(tohum),
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

proptest! {
    #![proptest_config(yapilandirma(64, 20_261_220))]
    /// Kesin aralık, sık ızgara taramasıyla her noktada aynı kararı verir: [alt − 1, üst + 1]
    /// aralığında 10⁵ nokta ve sınırların ±1e-12 ve bir ulp komşuları.
    #[test]
    fn kesin_izgara_ayni((k, tau_hat) in dizi_stratejisi(), alfa_bir in any::<bool>()) {
        let alfa = if alfa_bir { 0.01 } else { 0.05 };
        let b = k.len() as u32;
        let a = guven_araligi(&k, tau_hat, EPS_PROP, alfa);
        let tum = en_kucuk_p(her_zaman_uc_sayisi(&k), b) > alfa;
        prop_assert_eq!(tum, a == Aralik::TumGercek);
        let (lo, hi, sinirlar) = match a {
            Aralik::TumGercek => (-100.0, 100.0, vec![]),
            Aralik::Sinirli { alt, ust } => {
                prop_assert!(alt.is_finite() && ust.is_finite() && alt <= ust, "{:?}", a);
                (alt - 1.0, ust + 1.0, vec![alt, ust])
            }
        };
        let mut noktalar: Vec<f64> = (0..=100_000)
            .map(|i| lo + (hi - lo) * (f64::from(i) / 100_000.0))
            .collect();
        for x in sinirlar {
            noktalar.extend([x, x - 1e-12, x + 1e-12, x.next_down(), x.next_up()]);
        }
        noktalar.extend([-1e9, 1e9]);
        let kok = kokler(&k, tau_hat, EPS_PROP);
        let mut bagimsiz = 0u32;
        for t in noktalar {
            let pd = p_degerleri(&k, tau_hat, t, EPS_PROP);
            prop_assert_eq!(
                pd.p > alfa,
                icinde(&a, t),
                "τ₀ = {:e}, p = {}, aralık = {:?}", t, pd.p, a
            );
            // Kök formülünün bağımsız denetimi: köke yakın olmayan noktada spec'in g sayımı.
            if !koke_yakin(&kok, t) {
                let (n_arti, n_eksi) = g_sayimi(&k, tau_hat, t, EPS_PROP);
                prop_assert_eq!(pd, sayimdan(n_arti, n_eksi, k.len()), "τ₀ = {:e}", t);
                bagimsiz += 1;
            }
        }
        prop_assert!(bagimsiz >= 99_000,"bağımsız denetlenen nokta: {}", bagimsiz);
    }
}

proptest! {
    #![proptest_config(yapilandirma(256, 20_261_222))]
    /// Tek yanı sınırsız aralık hiçbir rastgele girdide çıkmaz (Görev 5 düzeltme turu). Girdide
    /// bayrağı yanlış c = 1 kayıtları da vardır (binde 20); çıkarım onları her zaman uç sayar.
    /// Aralık ya `TumGercek` ya da iki yanı sonlu `Sinirli`dir; en küçük p kesindir ve τ₀ → ±∞'da
    /// ulaşılır.
    #[test]
    fn tek_yan_sinirsiz_yok((k, tau_hat) in dizi_stratejisi_ile(20), alfa_bir in any::<bool>()) {
        let alfa = if alfa_bir { 0.01 } else { 0.05 };
        let b = k.len() as u32;
        let a_uc = k.iter().filter(|r| r.her_zaman_uc || r.c == Some(1.0)).count() as u32;
        let en_kucuk = en_kucuk_p(a_uc, b);
        let a = guven_araligi(&k, tau_hat, EPS_PROP, alfa);
        match a {
            Aralik::TumGercek => prop_assert!(en_kucuk > alfa),
            Aralik::Sinirli { alt, ust } => {
                prop_assert!(en_kucuk <= alfa);
                prop_assert!(alt.is_finite() && ust.is_finite() && alt <= ust, "{:?}", a);
            }
        }
        for t in [-1e9, 1e9] {
            prop_assert_eq!(p_degerleri(&k, tau_hat, t, EPS_PROP).p, en_kucuk, "τ₀ = {:e}", t);
        }
    }
}

proptest! {
    #![proptest_config(yapilandirma(256, 20_261_221))]
    /// 0 aralıkta değil ⇔ p(0) ≤ α; p(0), spec'in g sayımıyla bit düzeyinde aynıdır.
    #[test]
    fn sifir_denkligi((k, tau_hat) in dizi_stratejisi(), alfa_bir in any::<bool>()) {
        let alfa = if alfa_bir { 0.01 } else { 0.05 };
        let a = guven_araligi(&k, tau_hat, EPS_PROP, alfa);
        let p0 = p_degerleri(&k, tau_hat, 0.0, EPS_PROP);
        let (n_arti, n_eksi) = g_sayimi(&k, tau_hat, 0.0, EPS_PROP);
        prop_assert_eq!(p0, sayimdan(n_arti, n_eksi, k.len()));
        prop_assert_eq!(!icinde(&a, 0.0), p0.p <= alfa, "p(0) = {}, aralık = {:?}", p0.p, a);
    }
}
