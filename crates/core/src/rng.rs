//! Belirlenimci rastgelelik: ChaCha20 üreteci ve yansız aralıklı tamsayı.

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
    /// Permütasyon (denge raporu; yalnızca dengelenen bilgiler).
    Permutasyon = 2,
    /// Analiz tohumunun türetilmesi (v0.5.0; spec Karar 5.2): bu akışın ilk `next_u64`'ü,
    /// bkz. [`analiz_tohumu`].
    AnalizTohumu = 3,
    /// Kapalı bilgilerin permütasyonları için taban; akış numarası `kapali_akisi`'yle sütun
    /// numarasından türetilir. Bu numara `uretec`'e doğrudan verilmez.
    Kapali = 4,
}

/// Tohumdan ChaCha20 üreteci kurar. Anahtar: tohumun küçük-endian 8 baytı + 24 sıfır bayt.
pub(crate) fn uretec(tohum: u64, akis: Akis) -> ChaCha20Rng {
    akisli_uretec(tohum, akis as u64)
}

fn akisli_uretec(tohum: u64, akis: u64) -> ChaCha20Rng {
    let mut anahtar = [0u8; 32];
    anahtar[..8].copy_from_slice(&tohum.to_le_bytes());
    let mut r = ChaCha20Rng::from_seed(anahtar);
    r.set_stream(akis);
    r
}

/// Kapalı bir bilginin akış numarası (spec §7.2, Görev 19): `(4 << 32) | index`; `index`
/// sütunun dosyadaki özgün numarasıdır (`ColumnSpec::index`). Üst 32 bit `Akis::Kapali`, alt 32
/// bit sütun numarası; bu yüzden `Akis` numaralarından (0–3) ve v0.5.0 analiz akışlarından
/// (`(1 << 32) | i`, `(2 << 32) | i`) ayrıktır.
pub(crate) fn kapali_akisi(index: u32) -> u64 {
    ((Akis::Kapali as u64) << 32) | u64::from(index)
}

/// Kapalı bir bilginin permütasyon üreteci: yapılandırmanın tohumu, akış `kapali_akisi(index)`.
pub(crate) fn kapali_uretec(tohum: u64, index: u32) -> ChaCha20Rng {
    akisli_uretec(tohum, kapali_akisi(index))
}

/// Analiz tohumu (v0.5.0; spec Karar 5.2, plan Görev 3): atama tohumunun `Akis::AnalizTohumu`
/// akışının ilk `next_u64`'ü. Kullanıcıdan alınmaz; atama tohumundan belirlenimci olarak türer.
pub fn analiz_tohumu(atama_tohumu: u64) -> u64 {
    uretec(atama_tohumu, Akis::AnalizTohumu).next_u64()
}

/// Analiz akışının türü; akış numarasının üst 32 bitidir.
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnalizAkisi {
    /// Referans çekimlerinin blokları: blok i'nin akışı `(1 << 32) | i`.
    Blok = 1,
    /// Ön çekim: blok j'nin akışı `(2 << 32) | j`.
    OnCekim = 2,
}

/// Analiz akışının numarası: `(tur << 32) | i`.
pub(crate) fn analiz_akisi(tur: AnalizAkisi, i: u32) -> u64 {
    ((tur as u64) << 32) | u64::from(i)
}

/// Analiz üreteci: anahtar analiz tohumu (`uretec`'teki anahtar kurulumu), akış
/// `analiz_akisi(tur, i)`. Anahtar atama tohumu değil, ondan türeyen analiz tohumudur.
pub(crate) fn analiz_uretec(analiz_tohumu: u64, tur: AnalizAkisi, i: u32) -> ChaCha20Rng {
    akisli_uretec(analiz_tohumu, analiz_akisi(tur, i))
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

    /// Görev 19: kapalı bilgilerin akışları (`kapali_akisi`) bugünkü akışlardan, v0.5.0 için
    /// ayrılan `AnalizTohumu = 3`'ten ve v0.5.0 analiz akışlarından (`(1 << 32) | i`,
    /// `(2 << 32) | i`) ayrıktır; her sütun numarası ayrı bir akış verir.
    #[test]
    fn akis_numaralari_birbirinden_farkli() {
        use std::collections::HashSet;
        let ornek_sutunlar = [
            0u32,
            1,
            2,
            3,
            4,
            5,
            63,
            255,
            1 << 16,
            u32::MAX - 1,
            u32::MAX,
        ];
        let mut hepsi: Vec<u64> = vec![
            Akis::Cekim as u64,
            Akis::EsitlikBozma as u64,
            Akis::Permutasyon as u64,
            Akis::AnalizTohumu as u64,
        ];
        hepsi.extend(ornek_sutunlar.iter().map(|&i| kapali_akisi(i)));
        // v0.5.0 analiz akışları (türetilmiş analiz tohumunda): ayrık tutulur.
        for &i in &ornek_sutunlar {
            hepsi.push((1u64 << 32) | u64::from(i));
            hepsi.push((2u64 << 32) | u64::from(i));
        }
        let tekil: HashSet<u64> = hepsi.iter().copied().collect();
        assert_eq!(tekil.len(), hepsi.len(), "{hepsi:?}");
        assert_eq!(kapali_akisi(0), 4u64 << 32);
        assert_eq!(kapali_akisi(7), (4u64 << 32) | 7);
    }

    /// Plan Görev 3, `akis_numaralari_ayrik` (proje sahibi, 20 Aralık 2026). Akış numaraları
    /// üreteçlerin kendisinden (`get_stream`) okunur; formül yeniden yazılmaz.
    ///
    /// Anahtarlar farklıdır: `Akis` akışları ve kapalı bilgi akışları atama tohumuyla, analiz
    /// blok ve ön çekim akışları analiz tohumuyla anahtarlanır. Ayrıklık iki düzeyde denetlenir:
    /// 1. (anahtar türü, akış numarası) çiftleri birbirinden farklıdır (gereken koşul);
    /// 2. daha güçlüsü: akış numaraları anahtar türünden bağımsız olarak da birbirinden farklıdır,
    ///    yani iki tohum rastlantıyla eşit olsa bile hiçbir iki akış çakışmaz.
    ///
    /// Kapsam: bütün `Akis` değişkenleri (`Kapali` tabanı dahil), analiz blok ve ön çekim
    /// akışları i = 0…99, kapalı bilgi akışları `(4 << 32) | index` (index = 0…99 ve uç değerler).
    #[test]
    fn akis_numaralari_ayrik() {
        use std::collections::HashSet;
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        enum Anahtar {
            AtamaTohumu,
            AnalizTohumu,
        }
        let tohum = 0x0123_4567_89AB_CDEF;
        let analiz = analiz_tohumu(tohum);
        let mut hepsi: Vec<(Anahtar, u64)> = Vec::new();
        for a in [
            Akis::Cekim,
            Akis::EsitlikBozma,
            Akis::Permutasyon,
            Akis::AnalizTohumu,
            Akis::Kapali,
        ] {
            hepsi.push((Anahtar::AtamaTohumu, uretec(tohum, a).get_stream()));
        }
        let uclar = [1u32 << 16, u32::MAX - 1, u32::MAX];
        for index in (0..100u32).chain(uclar) {
            hepsi.push((
                Anahtar::AtamaTohumu,
                kapali_uretec(tohum, index).get_stream(),
            ));
        }
        for i in 0..100u32 {
            for tur in [AnalizAkisi::Blok, AnalizAkisi::OnCekim] {
                hepsi.push((
                    Anahtar::AnalizTohumu,
                    analiz_uretec(analiz, tur, i).get_stream(),
                ));
            }
        }
        assert_eq!(hepsi.len(), 5 + 103 + 200);
        let ciftler: HashSet<(Anahtar, u64)> = hepsi.iter().copied().collect();
        assert_eq!(ciftler.len(), hepsi.len(), "(anahtar, akış) çakışması");
        let akislar: HashSet<u64> = hepsi.iter().map(|&(_, s)| s).collect();
        assert_eq!(akislar.len(), hepsi.len(), "akış numarası çakışması");
        // Şema: blok i → (1 << 32) | i, ön çekim j → (2 << 32) | j, anahtar analiz tohumu.
        assert_eq!(
            analiz_uretec(analiz, AnalizAkisi::Blok, 7).get_stream(),
            (1u64 << 32) | 7
        );
        assert_eq!(
            analiz_uretec(analiz, AnalizAkisi::OnCekim, 7).get_stream(),
            (2u64 << 32) | 7
        );
        let mut elle = akisli_uretec(analiz, (1u64 << 32) | 7);
        assert_eq!(
            analiz_uretec(analiz, AnalizAkisi::Blok, 7).next_u64(),
            elle.next_u64()
        );
    }

    /// Analiz tohumu: `Akis::AnalizTohumu` akışının ilk `next_u64`'ü; sabitlenir.
    #[test]
    fn analiz_tohumu_sabit() {
        let tohum = 0x0123_4567_89AB_CDEF;
        let mut r = uretec(tohum, Akis::AnalizTohumu);
        assert_eq!(analiz_tohumu(tohum), r.next_u64());
        assert_ne!(analiz_tohumu(tohum), analiz_tohumu(tohum + 1));
        assert_eq!(analiz_tohumu(tohum), ANALIZ_TOHUMU_SABIT);
    }

    /// İlk çalıştırmada üretilen değer buraya yazılır ve sabitlenir.
    const ANALIZ_TOHUMU_SABIT: u64 = 17_234_274_659_708_948_573;

    #[test]
    fn kapali_uretec_sabit_ve_sutuna_bagli() {
        let mut k0 = kapali_uretec(0x0123_4567_89AB_CDEF, 0);
        let mut k5 = kapali_uretec(0x0123_4567_89AB_CDEF, 5);
        let a = [k0.next_u64(), k0.next_u64(), k0.next_u64()];
        let b = [k5.next_u64(), k5.next_u64(), k5.next_u64()];
        assert_ne!(a, b);
        let p = uretec(0x0123_4567_89AB_CDEF, Akis::Permutasyon).next_u64();
        assert_ne!(a[0], p);
        assert_ne!(b[0], p);
        // İlk çalıştırmada üretilen değerler buraya yazılır ve sabitlenir (`anahtar_kurulumu_sabit`).
        assert_eq!(
            a,
            [
                17306536136090279561,
                14171029113746331026,
                1727662300593672483
            ]
        );
        assert_eq!(
            b,
            [
                8515587933785363306,
                4652937924230128254,
                15110914870791106975
            ]
        );
        // Şemanın kendisi: anahtar `uretec`'teki gibi, akış `(4 << 32) | 5`.
        let mut anahtar = [0u8; 32];
        anahtar[..8].copy_from_slice(&0x0123_4567_89AB_CDEFu64.to_le_bytes());
        let mut elle = ChaCha20Rng::from_seed(anahtar);
        elle.set_stream((4u64 << 32) | 5);
        assert_eq!(elle.next_u64(), b[0]);
        // Üst 32 bit gerçekten akışa girer (kesilseydi `(4 << 32) | i` akışı `i` olurdu).
        for (i, ilk) in [(0u64, a[0]), (5, b[0])] {
            assert_ne!(akisli_uretec(0x0123_4567_89AB_CDEF, i).next_u64(), ilk);
            assert_ne!(akisli_uretec(0x0123_4567_89AB_CDEF, 4).next_u64(), ilk);
        }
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
