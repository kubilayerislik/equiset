//! Belirlenimci rastgelelik: ChaCha20 üreteci ve yansız aralıklı tamsayı.
//! Bu modülün işlevleri Faz 1b'de kullanılır; o zamana kadar yalnızca testler çağırır.

#![cfg_attr(not(test), allow(dead_code))]

use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};

/// Her rastgele kullanım alanının kendi akış numarası vardır.
#[repr(u64)]
#[derive(Clone, Copy)]
pub(crate) enum Akis {
    /// Çekim (örnekleme) kararları.
    Cekim = 0,
    /// Eşitlik bozma.
    EsitlikBozma = 1,
    /// Permütasyon.
    Permutasyon = 2,
}

/// Tohumdan ChaCha20 üreteci kurar. Anahtar: tohumun küçük-endian 8 baytı + 24 sıfır bayt.
pub(crate) fn uretec(tohum: u64, akis: Akis) -> ChaCha20Rng {
    let mut anahtar = [0u8; 32];
    anahtar[..8].copy_from_slice(&tohum.to_le_bytes());
    let mut r = ChaCha20Rng::from_seed(anahtar);
    r.set_stream(akis as u64);
    r
}

/// Lemire (2019), "Fast random integer generation in an interval"; reddetmeli, yansız.
/// `n ≥ 1` beklenir; çağıranlar bunu garanti eder.
pub(crate) fn aralikli(rng: &mut ChaCha20Rng, n: u64) -> u64 {
    debug_assert!(n >= 1, "aralikli: n = 0");
    let mut m = u128::from(rng.next_u64()) * u128::from(n);
    let mut alt = m as u64;
    if alt < n {
        let esik = n.wrapping_neg() % n;
        while alt < esik {
            m = u128::from(rng.next_u64()) * u128::from(n);
            alt = m as u64;
        }
    }
    (m >> 64) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ayni_tohum_ayni_dizi() {
        let mut a = uretec(42, Akis::Cekim);
        let mut b = uretec(42, Akis::Cekim);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn akislar_birbirinden_farkli() {
        let a = uretec(42, Akis::Cekim).next_u64();
        let b = uretec(42, Akis::EsitlikBozma).next_u64();
        let c = uretec(42, Akis::Permutasyon).next_u64();
        assert!(a != b && b != c && a != c);
    }

    #[test]
    fn anahtar_kurulumu_sabit() {
        // İlk çalıştırmada üretilen değerler buraya yazılır ve sabitlenir.
        // Bu test, rand_chacha ya da anahtar kurulumu değişirse düşmelidir.
        let mut r = uretec(0x0123_4567_89AB_CDEF, Akis::Cekim);
        assert_eq!(
            [r.next_u64(), r.next_u64(), r.next_u64()],
            [
                5742345763973234561,
                18209822919501222139,
                17930413858594261191
            ]
        );
    }

    #[test]
    fn akis_1_ve_2_sabit() {
        let mut e = uretec(0x0123_4567_89AB_CDEF, Akis::EsitlikBozma);
        assert_eq!(
            [e.next_u64(), e.next_u64(), e.next_u64()],
            [
                8225329149863805184,
                7189436246118055640,
                6812644028319682225
            ]
        );
        let mut p = uretec(0x0123_4567_89AB_CDEF, Akis::Permutasyon);
        assert_eq!(
            [p.next_u64(), p.next_u64(), p.next_u64()],
            [
                421217942479609032,
                17093601624459859231,
                1640574459694061966
            ]
        );
    }

    #[test]
    fn aralikli_sabit_dizi() {
        let mut r = uretec(7, Akis::Cekim);
        let v: Vec<u64> = (0..8).map(|_| aralikli(&mut r, 10)).collect();
        assert_eq!(v, vec![2, 0, 1, 1, 9, 4, 2, 9]);
    }

    #[test]
    fn aralikli_sinirda_ve_tekduze() {
        let mut r = uretec(1, Akis::Cekim);
        assert_eq!(aralikli(&mut r, 1), 0);
        let mut sayac = [0u32; 6];
        for _ in 0..60_000 {
            sayac[aralikli(&mut r, 6) as usize] += 1;
        }
        for s in sayac {
            assert!((9_600..=10_400).contains(&s), "{sayac:?}");
        }
    }
}
