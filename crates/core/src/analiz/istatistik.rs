//! Test istatistiği, boş tabaka kuralı, ayrılma farkı ve çekim kaydı (Görev 4; spec Karar 2,
//! Karar 1 madde 2, §4.1 madde 2, §5.1 madde 1, §5.2, K4).
//!
//! **İstatistik** (Karar 2): τ = Σ_s w_s · (ȳ_T,s − ȳ_C,s), w_s = m_s / Σ m_s. ȳ_T,s ve ȳ_C,s,
//! s tabakasında sonucu olan Deney ve Kontrol kişilerinin ortalamasıdır; m_s, tabakada atanan kişi
//! sayısıdır (sonucu olan kişi sayısı değil).
//!
//! **Boş tabaka kuralı** (Karar 2, madde 1–3): bir atamada bir tabakadaki gruplardan birinin hiç
//! sonucu yoksa tabaka düşer; toplam, iki grubunda da sonucu olan tabakalar üzerinden alınır ve
//! ağırlıklar bu tabakaların m_s toplamıyla yeniden ölçeklenir. Hepsi düşerse istatistik
//! tanımsızdır (`None`). Düşen tabakalar yalnızca kimin sonucu olduğuna ve atamaya bağlıdır; bu
//! yüzden Y ve W için aynıdır.
//!
//! **Aritmetik.** Toplama sırası tabaka sırası (plan sırası), tabaka içinde persons sırasıdır.
//! Ortalama, toplamın kişi sayısına bölümüdür. τ, Σ_s m_s · (ȳ_T,s − ȳ_C,s) toplamının kalan
//! tabakaların m_s toplamına bölümü olarak hesaplanır (w_s · fark toplamıyla matematikte aynı).
//! Bu biçimde gözlenen atamada c, kayan noktada da tam 1'dir: her tabakada fark 1 − 0 = 1 tamdır,
//! tam sayıların toplamı tamdır ve bölüm 1'dir. Ağırlıkları önce bölüp toplamak bunu güvence
//! etmez (ör. m_s = 55, 2, 54, 14, 46, 58, 41, 52 için Σ m_s/m ≠ 1).
//!
//! **c_b** (spec §5.1): aynı istatistik, gözlenen Deney göstergesine (W: 1 Deney, 0 Kontrol)
//! uygulanır; yine yalnızca sonucu olan kişiler üzerinden ve aynı boş tabaka kuralıyla.

use sha2::{Digest, Sha256};

use crate::analiz::sonuc::SonucDegerleri;
use crate::analiz::tasarim::Tasarim;

/// Analiz örneği: tabakalar, ağırlıklar ve sonucu olan kişiler. Atama bilgisi içermez; her
/// atama `deney` (persons sırasıyla Deney mi) olarak verilir.
#[derive(Debug, Clone, PartialEq)]
pub struct Ornek {
    /// Tabaka başına (plan sırasıyla) atanan kişi sayısı m_s.
    pub m_s: Vec<u32>,
    /// Tabaka başına (plan sırasıyla) sonucu olan kişiler: (persons konumu, y), persons sırasıyla.
    pub sonuclu: Vec<Vec<(u32, f64)>>,
    /// Bütün atananlar, persons sırasıyla: (persons konumu, sonucu var mı).
    atananlar: Vec<(u32, bool)>,
    /// Persons sırasıyla: gözlenen atamada Deney mi (W). Uzunluğu persons sayısıdır; özet
    /// (Görev 7) kişi maskesini bu uzunlukla kurar.
    pub(crate) gozlenen_deney: Vec<bool>,
}

impl Ornek {
    /// Tasarımdan ve sonuç değerlerinden (sayfa satırı sırasıyla) örneği kurar. Satırlar
    /// persons konumlarına `Tasarim::satir_kisi` ile eşlenir. Atanmayan kişi örneğe girmez
    /// (`sonuc_degerleri` onların değerini zaten `None` yapar).
    pub fn kur(t: &Tasarim, s: &SonucDegerleri) -> Ornek {
        debug_assert_eq!(t.satir_kisi.len(), s.y.len());
        let mut kisi_y: Vec<Option<f64>> = vec![None; t.gozlenen_deney.len()];
        for (kisi, y) in t.satir_kisi.iter().zip(&s.y) {
            if let (Some(k), Some(y)) = (kisi, y) {
                kisi_y[*k as usize] = Some(*y);
            }
        }
        let mut m_s = Vec::with_capacity(t.atanan.len());
        let mut sonuclu = Vec::with_capacity(t.atanan.len());
        let mut atananlar: Vec<(u32, bool)> = Vec::new();
        for uyeler in &t.atanan {
            let mut uyeler = uyeler.clone();
            uyeler.sort_unstable();
            m_s.push(u32::try_from(uyeler.len()).unwrap_or(u32::MAX));
            sonuclu.push(
                uyeler
                    .iter()
                    .filter_map(|&p| kisi_y[p as usize].map(|y| (p, y)))
                    .collect(),
            );
            atananlar.extend(uyeler.iter().map(|&p| (p, kisi_y[p as usize].is_some())));
        }
        atananlar.sort_unstable();
        Ornek {
            m_s,
            sonuclu,
            atananlar,
            gozlenen_deney: t.gozlenen_deney.clone(),
        }
    }
}

/// İstatistiğin uygulandığı değer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kaynak {
    /// Gözlenen sonuç (D_b(Y)).
    Y,
    /// Gözlenen Deney göstergesi, 1 ya da 0 (c_b).
    W,
}

/// Tanımlı istatistik ve düşen tabakalar.
#[derive(Debug, Clone, PartialEq)]
pub struct Tau {
    pub deger: f64,
    /// Düşen tabakaların plan dizinleri, artan sırayla.
    pub dusen: Vec<u32>,
}

/// `deney` (persons sırasıyla Deney mi) atamasında tabaka ağırlıklı fark; bütün tabakalar
/// düşerse `None`.
pub fn tau(o: &Ornek, deney: &[bool], kaynak: Kaynak) -> Option<Tau> {
    debug_assert_eq!(deney.len(), o.gozlenen_deney.len());
    let mut pay = 0.0f64;
    let mut payda = 0u64;
    let mut dusen = Vec::new();
    for (s, (kisiler, &m_s)) in o.sonuclu.iter().zip(&o.m_s).enumerate() {
        let (mut top_t, mut n_t, mut top_c, mut n_c) = (0.0f64, 0u32, 0.0f64, 0u32);
        for &(p, y) in kisiler {
            let v = match kaynak {
                Kaynak::Y => y,
                Kaynak::W => {
                    if o.gozlenen_deney[p as usize] {
                        1.0
                    } else {
                        0.0
                    }
                }
            };
            if deney[p as usize] {
                top_t += v;
                n_t += 1;
            } else {
                top_c += v;
                n_c += 1;
            }
        }
        if n_t == 0 || n_c == 0 {
            dusen.push(u32::try_from(s).unwrap_or(u32::MAX));
            continue;
        }
        let fark = top_t / f64::from(n_t) - top_c / f64::from(n_c);
        pay += f64::from(m_s) * fark;
        payda += u64::from(m_s);
    }
    if dusen.len() == o.sonuclu.len() {
        return None;
    }
    Some(Tau {
        deger: pay / payda as f64,
        dusen,
    })
}

/// Ayrılma farkı (spec §5.2): (Deney'de sonucu olmayan / Deney'de atanan) − (Kontrol'de sonucu
/// olmayan / Kontrol'de atanan). Ağırlıksızdır; bütün tabakalar dahildir.
pub fn ayrilma_farki(o: &Ornek, deney: &[bool]) -> f64 {
    debug_assert_eq!(deney.len(), o.gozlenen_deney.len());
    let (mut atanan_t, mut eksik_t, mut atanan_c, mut eksik_c) = (0u32, 0u32, 0u32, 0u32);
    for &(p, sonucu_var) in &o.atananlar {
        let eksik = u32::from(!sonucu_var);
        if deney[p as usize] {
            atanan_t += 1;
            eksik_t += eksik;
        } else {
            atanan_c += 1;
            eksik_c += eksik;
        }
    }
    f64::from(eksik_t) / f64::from(atanan_t) - f64::from(eksik_c) / f64::from(atanan_c)
}

/// Bir atamanın saklanan kaydı (spec Karar 5, §5.1, K4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CekimKaydi {
    /// D_b(Y); tanımsızsa `None`.
    pub d_y: Option<f64>,
    /// c_b; `d_y` ile aynı tabakalar düştüğü için ikisi birlikte tanımlı ya da tanımsızdır.
    pub c: Option<f64>,
    /// Ayrılma farkı (her atamada tanımlı).
    pub ayrilma: f64,
    /// Bu atamada düşmeyen tabakalarda sonucu olan her kişinin grubu gözlenen grubuyla aynıysa
    /// (tam sayı karşılaştırması; §5.1 madde 1, Görev 5 düzeltme turunda genişletildi). `d_y`
    /// tanımsızsa (bütün tabakalar düştü) koşul sağlanır. Tanımlı kayıtta c = 1 ⇔ her zaman uç.
    pub her_zaman_uc: bool,
    /// Bütün atananların (persons sırasıyla) Deney göstergelerinin (kişi başına bir bayt: 1
    /// Deney, 0 Kontrol) SHA-256'sının ilk 8 baytı, küçük-endian (K4).
    pub ozet: u64,
}

/// `deney` atamasının kaydı.
pub fn kaydet(o: &Ornek, deney: &[bool]) -> CekimKaydi {
    kaydet_dusen(o, deney).0
}

/// Atama özeti (K4): `atananlar` (persons sırasıyla bütün atananlar) için Deney göstergelerinin
/// (kişi başına bir bayt: 1 Deney, 0 Kontrol) SHA-256'sının ilk 8 baytı, küçük-endian.
pub(crate) fn atama_ozeti(atananlar: impl IntoIterator<Item = u32>, deney: &[bool]) -> u64 {
    let baytlar: Vec<u8> = atananlar
        .into_iter()
        .map(|p| u8::from(deney[p as usize]))
        .collect();
    let h = Sha256::digest(&baytlar);
    let mut ilk = [0u8; 8];
    ilk.copy_from_slice(&h[..8]);
    u64::from_le_bytes(ilk)
}

/// `kaydet` ve bu atamada en az bir tabakanın düşüp düşmediği (bütün tabakaların düştüğü tanımsız
/// atama dahil). Kayıt tabaka bilgisi taşımaz (Karar 5 madde 6 düzeltmesi); bu bilgi yalnızca
/// "en az bir tabakası düşen çekiliş sayısı" sayacına gider (Görev 8).
pub(crate) fn kaydet_dusen(o: &Ornek, deney: &[bool]) -> (CekimKaydi, bool) {
    let t_y = tau(o, deney, Kaynak::Y);
    let dusen_var = t_y.as_ref().is_none_or(|t| !t.dusen.is_empty());
    let d_y = t_y.map(|t| t.deger);
    let c = tau(o, deney, Kaynak::W).map(|t| t.deger);
    // Her zaman uç (spec §5.1 madde 1, genişletilmiş tanım; Görev 5 düzeltme turu): bu atamada
    // düşmeyen tabakalarda sonucu olan herkes gözlenen grubunda. Tam sayı (bool)
    // karşılaştırması. Bütün tabakalar düşerse (tanımsız) koşul boş yere sağlanır; gözlenenle aynı
    // bölünme de bu koşulun özel durumudur.
    let her_zaman_uc = o.sonuclu.iter().all(|kisiler| {
        let deneyde = kisiler.iter().any(|&(p, _)| deney[p as usize]);
        let kontrolde = kisiler.iter().any(|&(p, _)| !deney[p as usize]);
        let duser = !(deneyde && kontrolde);
        duser
            || kisiler
                .iter()
                .all(|&(p, _)| deney[p as usize] == o.gozlenen_deney[p as usize])
    });
    debug_assert!(d_y.is_some() || her_zaman_uc);
    let kayit = CekimKaydi {
        d_y,
        c,
        ayrilma: ayrilma_farki(o, deney),
        her_zaman_uc,
        ozet: atama_ozeti(o.atananlar.iter().map(|&(p, _)| p), deney),
    };
    (kayit, dusen_var)
}
