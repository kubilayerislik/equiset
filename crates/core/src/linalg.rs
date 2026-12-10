//! Simetrik özdeğer ayrışımı: döngüsel Jacobi, yalnızca `+ − × ÷ sqrt abs`.
//! Sonuç yerel ve wasm32 üzerinde bit düzeyinde aynıdır.

use crate::CoreError;

/// Özayrışım sonucu.
pub struct Ozayrisim {
    /// Azalan sırada özdeğerler (eşitlikte özgün dizin sırası).
    pub degerler: Vec<f64>,
    /// n×n, satır öncelikli; sütun j, `degerler[j]` için özvektördür.
    pub vektorler: Vec<f64>,
}

const EN_FAZLA_TARAMA: usize = 100;

/// Simetrik `a` (n×n, satır öncelikli) matrisinin özayrışımı. Yalnızca üst üçgen okunur.
pub fn simetrik_ozayrisim(a: &[f64], n: usize) -> Result<Ozayrisim, CoreError> {
    if a.len() != n * n {
        return Err(CoreError::IcHata(
            "özdeğer ayrışımı: boyut uyuşmuyor".into(),
        ));
    }
    if a.iter().any(|x| !x.is_finite()) {
        return Err(CoreError::IcHata(
            "özdeğer ayrışımı: sonlu olmayan değer".into(),
        ));
    }
    // Üst üçgenden simetrik kopya.
    let mut m = vec![0.0; n * n];
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
        for j in i..n {
            m[i * n + j] = a[i * n + j];
            m[j * n + i] = a[i * n + j];
        }
    }

    let mut yakinsadi = false;
    for _ in 0..EN_FAZLA_TARAMA {
        for p in 0..n.saturating_sub(1) {
            for q in (p + 1)..n {
                let apq = m[p * n + q];
                if apq.abs() <= 1e-300 {
                    continue;
                }
                let teta = (m[q * n + q] - m[p * n + p]) / (2.0 * apq);
                let t = if teta == 0.0 {
                    1.0
                } else {
                    let isaret = if teta < 0.0 { -1.0 } else { 1.0 };
                    isaret / (teta.abs() + (teta * teta + 1.0).sqrt())
                };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                m[p * n + p] -= t * apq;
                m[q * n + q] += t * apq;
                m[p * n + q] = 0.0;
                m[q * n + p] = 0.0;
                for r in 0..n {
                    if r != p && r != q {
                        let arp = m[r * n + p];
                        let arq = m[r * n + q];
                        let yp = c * arp - s * arq;
                        let yq = s * arp + c * arq;
                        m[r * n + p] = yp;
                        m[p * n + r] = yp;
                        m[r * n + q] = yq;
                        m[q * n + r] = yq;
                    }
                    let vp = v[r * n + p];
                    let vq = v[r * n + q];
                    v[r * n + p] = c * vp - s * vq;
                    v[r * n + q] = s * vp + c * vq;
                }
            }
        }
        let mut disi = 0.0;
        for p in 0..n {
            for q in (p + 1)..n {
                disi += m[p * n + q] * m[p * n + q];
            }
        }
        let mut kose = 0.0;
        for i in 0..n {
            kose += m[i * n + i] * m[i * n + i];
        }
        if kose == 0.0 || disi <= 1e-30 * kose {
            yakinsadi = true;
            break;
        }
    }
    if !yakinsadi && n > 0 {
        return Err(CoreError::IcHata("özdeğer ayrışımı yakınsamadı".into()));
    }

    // Kararlı sıralama: değer azalan, eşitlikte özgün dizin.
    let mut sira: Vec<usize> = (0..n).collect();
    sira.sort_by(|&i, &j| {
        m[j * n + j]
            .partial_cmp(&m[i * n + i])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let degerler = sira.iter().map(|&j| m[j * n + j]).collect();
    let mut vektorler = vec![0.0; n * n];
    for (yeni, &eski) in sira.iter().enumerate() {
        for r in 0..n {
            vektorler[r * n + yeni] = v[r * n + eski];
        }
    }
    Ok(Ozayrisim {
        degerler,
        vektorler,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::{Akis, aralikli, uretec};

    /// B (n×k) için B·Bᵀ.
    fn bbt(b: &[f64], n: usize, k: usize) -> Vec<f64> {
        let mut a = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                let mut t = 0.0;
                for l in 0..k {
                    t += b[i * k + l] * b[j * k + l];
                }
                a[i * n + j] = t;
            }
        }
        a
    }

    /// Değerler [-10, 10] içinde 0.01 adımlı.
    fn rastgele_b(tohum: u64, n: usize, k: usize) -> Vec<f64> {
        let mut r = uretec(tohum, Akis::Cekim);
        (0..n * k)
            .map(|_| (aralikli(&mut r, 2001) as f64 - 1000.0) / 100.0)
            .collect()
    }

    #[test]
    fn kosegen_ve_iki_kare() {
        let o = simetrik_ozayrisim(&[3.0, 0.0, 0.0, 1.0], 2).unwrap();
        assert_eq!(o.degerler, vec![3.0, 1.0]);
        let o = simetrik_ozayrisim(&[2.0, 1.0, 1.0, 2.0], 2).unwrap();
        assert!((o.degerler[0] - 3.0).abs() < 1e-15 && (o.degerler[1] - 1.0).abs() < 1e-15);
    }

    #[test]
    fn yeniden_kurma_ve_diklik() {
        let n = 12;
        let a = bbt(&rastgele_b(7, n, n), n, n);
        let o = simetrik_ozayrisim(&a, n).unwrap();
        let en_buyuk = a.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        for i in 0..n {
            for j in 0..n {
                let mut t = 0.0;
                for k in 0..n {
                    t += o.vektorler[i * n + k] * o.degerler[k] * o.vektorler[j * n + k];
                }
                assert!(
                    (t - a[i * n + j]).abs() <= 1e-12 * en_buyuk,
                    "yeniden kurma ({i},{j})"
                );
                let mut d = 0.0;
                for k in 0..n {
                    d += o.vektorler[k * n + i] * o.vektorler[k * n + j];
                }
                let beklenen = if i == j { 1.0 } else { 0.0 };
                assert!((d - beklenen).abs() <= 1e-13, "diklik ({i},{j})");
            }
        }
        for w in o.degerler.windows(2) {
            assert!(w[0] >= w[1]);
        }
    }

    #[test]
    fn rank_eksik_matris() {
        let n = 6;
        let mut b = rastgele_b(11, n, n);
        // Sütun 4 = sütun 0 + sütun 1; sütun 5 = sütun 2 − sütun 3 → rank 4.
        for i in 0..n {
            b[i * n + 4] = b[i * n] + b[i * n + 1];
            b[i * n + 5] = b[i * n + 2] - b[i * n + 3];
        }
        let a = bbt(&b, n, n);
        let o = simetrik_ozayrisim(&a, n).unwrap();
        let esik = 1e-10 * o.degerler[0];
        let kucuk = o.degerler.iter().filter(|&&l| l < esik).count();
        assert_eq!(kucuk, 2, "değerler: {:?}", o.degerler);
    }

    #[test]
    fn belirlenimci() {
        let n = 9;
        let a = bbt(&rastgele_b(3, n, n), n, n);
        let x = simetrik_ozayrisim(&a, n).unwrap();
        let y = simetrik_ozayrisim(&a, n).unwrap();
        let bit = |v: &[f64]| v.iter().map(|e| e.to_bits()).collect::<Vec<_>>();
        assert_eq!(bit(&x.degerler), bit(&y.degerler));
        assert_eq!(bit(&x.vektorler), bit(&y.vektorler));
    }

    #[test]
    fn bos_matris() {
        assert!(simetrik_ozayrisim(&[], 0).unwrap().degerler.is_empty());
    }
}
