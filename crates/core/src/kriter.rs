//! Karar 1: denge ölçütü (tasarım §5.6). Ölçeklenmiş V üzerinde Mahalanobis uzaklığı.
//!
//! Yalnızca `+ − × ÷ sqrt abs` kullanılır; toplama sırası: tabaka sırası, üye sırası, sütun sırası.

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::linalg::simetrik_ozayrisim;
use crate::math::ki_kare_yuzdelik;
use crate::strata::StrataPlan;
use crate::uyari::Uyari;

/// Kodlanmış sütun sayısı (K) üst sınırı.
pub const AZAMI_DEGISKEN: u32 = 200;
/// Kodlanmış matris hücre sayısı (N·K) üst sınırı.
pub const AZAMI_HUCRE: u64 = 10_000_000;

/// Bir katılımcının grubu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grup {
    Deney,
    Kontrol,
    Atanmadi,
}

/// Ölçüt hazırlığının özeti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct KriterOzeti {
    /// `EncodedMatrix::k`.
    pub k: u32,
    /// En az bir tabakada kodlanmış değerleri bit düzeyinde eşit olmayan sütun sayısı.
    pub k_etkin: u32,
    pub r: u32,
    /// `k_etkin` ile aynı kural, yalnızca tabaka sütunu olmayan (denge) sütunlarda.
    pub k_etkin_denge: u32,
    /// Ṽ'nin denge sütunlarına kısıtlı alt matrisinin ranku.
    pub r_denge: u32,
    /// Havuzda sabit (s_k = 0) sütunların dizinleri.
    pub sabit_sutunlar: Vec<u32>,
    /// χ²(r) yüzdeliği; r = 0 ise `None`.
    pub a: Option<f64>,
    pub p_a: f64,
}

/// Ulaşılamayan eşik denetiminin ön koşulu (spec §5.1).
///
/// M = d̃′Ṽ_r⁺d̃ (Ṽ = DVD, d̃ = Dd, Ṽ_r kesilmiş). Tek koordinat için Cauchy–Schwarz,
/// M ≥ d̃_j² / Ṽ_jj = d_j² / V_jj, d̃ Ṽ_r'nin değer uzayındaysa ve Ṽ_r = Ṽ ise kanıtlıdır. Bu
/// ikisi şu durumda sağlanır: atılan yönlerin hepsi Ṽ'nin tam sıfır satırlarına (V_jj = 0;
/// tabaka içinde sabit sütunlar) karşılık gelir. O sütunlarda d de sıfırdır. Döngüsel Jacobi
/// tam sıfır satırları sıfır bırakır (sıfır öğeli dönüşler atlanır), bu yüzden özdeğerlerin
/// K − (sıfır olmayan satır sayısı) tanesi tam sıfırdır ve koşul r = sıfır olmayan satır
/// sayısıdır.
///
/// Ek koşul (uygulayıcının kararı, Görev 6): tutulan en küçük özdeğerin en büyüğe oranı
/// `esik::KOSUL_SINIRI`'nden küçük değilse. M'nin kayan noktalı hesabındaki göreli hata
/// yaklaşık K·ε·κ'dır; bu oranla κ ≤ 10⁴ ve hata 10⁻⁹'luk paydan küçük kalır. Kötü koşullu
/// matriste denetim yapılmaz; hiçbir atama yanlışlıkla reddedilmez.
fn esik_kosulu(vt: &[f64], v_kosegen: &[f64], k: usize, r: usize, kosul_orani: f64) -> bool {
    if r == 0 {
        return false;
    }
    let mut sifir_disi = 0usize;
    for j in 0..k {
        let sifir = vt[j * k..(j + 1) * k].iter().all(|&x| x == 0.0);
        // Sıfır satır ile V_jj = 0 aynı sütunları göstermeli.
        if sifir == (v_kosegen[j] > 0.0) {
            return false;
        }
        if !sifir {
            sifir_disi += 1;
        }
    }
    r == sifir_disi && kosul_orani >= crate::esik::KOSUL_SINIRI
}

/// Hazırlanmış ölçüt: beyazlatma matrisi ve tabaka bilgileri.
#[derive(Debug, Clone)]
pub struct Kriter {
    k: usize,
    r: usize,
    /// N×K, satır öncelikli (kodlanmış matris; sahipliği alınmıştır).
    veri: Vec<f64>,
    /// r×K, satır öncelikli.
    w: Vec<f64>,
    /// Tabaka sırasıyla w_s = m_s / m.
    w_s: Vec<f64>,
    n_t: Vec<f64>,
    n_c: Vec<f64>,
    /// Tabaka başına üye konumları (matris satırları).
    uyeler: Vec<Vec<u32>>,
    /// diag(V), ölçeklenmemiş (ulaşılamayan eşik denetimi, spec §5).
    v_kosegen: Vec<f64>,
    /// Kabul eşiği a; r = 0 ise `None`.
    a: Option<f64>,
    /// Ulaşılamayan eşik denetiminin ön koşulu (spec §5.1; `esik_kosulu`).
    esik_kosulu: bool,
}

impl Kriter {
    /// Ölçütü kurar. `veri`: N×K satır öncelikli kodlanmış matris (sahipliği alınır; `into_veri` geri verir);
    /// N = plandaki Σ n_s.
    pub fn kur(
        veri: Vec<f64>,
        k: usize,
        plan: &StrataPlan,
        p_a: f64,
        tabaka_sutunu: &[bool],
    ) -> Result<(Kriter, KriterOzeti, Vec<Uyari>), CoreError> {
        // 1. Sınırlar (veri kurulmadan).
        if k > AZAMI_DEGISKEN as usize {
            return Err(CoreError::DegiskenSayisiCokFazla {
                k: k.min(u32::MAX as usize) as u32,
                sinir: AZAMI_DEGISKEN,
            });
        }
        let n: usize = plan.tabakalar.iter().map(|t| t.uyeler.len()).sum();
        if (n as u64) * (k as u64) > AZAMI_HUCRE {
            return Err(CoreError::MatrisCokBuyuk {
                n: n.min(u32::MAX as usize) as u32,
                k: k as u32,
            });
        }
        if veri.len() != n * k {
            return Err(CoreError::IcHata(
                "ölçüt: veri boyutu planla uyuşmuyor".into(),
            ));
        }
        if tabaka_sutunu.len() != k {
            return Err(CoreError::IcHata(
                "ölçüt: tabaka sütunu maskesi K ile uyuşmuyor".into(),
            ));
        }
        if plan.tabakalar.is_empty() || n < 2 {
            return Err(CoreError::IcHata("ölçüt: yetersiz katılımcı".into()));
        }
        let mut m_toplam = 0.0f64;
        for t in &plan.tabakalar {
            if t.n_t == 0
                || t.n_c == 0
                || t.uyeler.is_empty()
                || u64::from(t.n_t) + u64::from(t.n_c) > t.uyeler.len() as u64
                || t.uyeler.iter().any(|&p| p as usize >= n)
            {
                return Err(CoreError::IcHata("ölçüt: geçersiz tabaka planı".into()));
            }
            m_toplam += f64::from(t.m_s);
        }
        if m_toplam <= 0.0 {
            return Err(CoreError::IcHata("ölçüt: geçersiz tabaka planı".into()));
        }

        // 2. Havuz standart sapması (iki geçiş, bölen N−1).
        let nf = n as f64;
        let mut s_k = vec![0.0f64; k];
        let mut sabit_sutunlar: Vec<u32> = Vec::new();
        for j in 0..k {
            let ilk = veri[j].to_bits();
            let ayni = (0..n).all(|i| veri[i * k + j].to_bits() == ilk);
            let mut s = 0.0;
            if !ayni {
                let mut top = 0.0;
                for i in 0..n {
                    top += veri[i * k + j];
                }
                let ort = top / nf;
                let mut kt = 0.0;
                for i in 0..n {
                    let f = veri[i * k + j] - ort;
                    kt += f * f;
                }
                s = libm::sqrt(kt / (nf - 1.0));
            }
            if s > 0.0 {
                s_k[j] = s;
            } else {
                sabit_sutunlar.push(j as u32);
            }
        }

        // 3.–4. Tabaka kovaryansları, k_etkin ve V.
        let mut etkin_sutun = vec![false; k];
        let mut v = vec![0.0f64; k * k];
        let mut w_s = Vec::with_capacity(plan.tabakalar.len());
        let mut n_t = Vec::with_capacity(plan.tabakalar.len());
        let mut n_c = Vec::with_capacity(plan.tabakalar.len());
        let mut uyeler = Vec::with_capacity(plan.tabakalar.len());
        for t in &plan.tabakalar {
            let ns = t.uyeler.len();
            let nsf = ns as f64;
            // Tabaka içinde bit düzeyinde sabit sütunların sapması tam sıfır sayılır
            // (ortalamanın son basamak sapması sahte varyans üretmesin).
            let mut degisken = vec![false; k];
            for j in 0..k {
                if s_k[j] == 0.0 {
                    continue;
                }
                let ilk = veri[t.uyeler[0] as usize * k + j].to_bits();
                if t.uyeler
                    .iter()
                    .any(|&p| veri[p as usize * k + j].to_bits() != ilk)
                {
                    degisken[j] = true;
                    etkin_sutun[j] = true;
                }
            }
            let ws = f64::from(t.m_s) / m_toplam;
            let (nt, nc) = (f64::from(t.n_t), f64::from(t.n_c));
            if ns >= 2 && k > 0 {
                let mut ort = vec![0.0f64; k];
                for &p in &t.uyeler {
                    let p = p as usize;
                    for j in 0..k {
                        ort[j] += veri[p * k + j];
                    }
                }
                for o in ort.iter_mut() {
                    *o /= nsf;
                }
                let katsayi = ws * ws * (1.0 / nt + 1.0 / nc) / (nsf - 1.0);
                let mut kov = vec![0.0f64; k * k];
                let mut f = vec![0.0f64; k];
                for &p in &t.uyeler {
                    let p = p as usize;
                    for j in 0..k {
                        f[j] = if degisken[j] {
                            veri[p * k + j] - ort[j]
                        } else {
                            0.0
                        };
                    }
                    for a in 0..k {
                        for b in a..k {
                            kov[a * k + b] += f[a] * f[b];
                        }
                    }
                }
                for a in 0..k {
                    for b in a..k {
                        v[a * k + b] += katsayi * kov[a * k + b];
                    }
                }
            }
            w_s.push(ws);
            n_t.push(nt);
            n_c.push(nc);
            uyeler.push(t.uyeler.clone());
        }
        let k_etkin = etkin_sutun.iter().filter(|&&e| e).count();
        let denge: Vec<usize> = (0..k).filter(|&j| !tabaka_sutunu[j]).collect();
        let k_etkin_denge = denge.iter().filter(|&&j| etkin_sutun[j]).count();

        // Ṽ = D V D (üst üçgen; alt üçgen yansıtılır).
        let d: Vec<f64> = s_k
            .iter()
            .map(|&s| if s > 0.0 { 1.0 / s } else { 0.0 })
            .collect();
        let mut vt = vec![0.0f64; k * k];
        for a in 0..k {
            for b in a..k {
                let x = d[a] * v[a * k + b] * d[b];
                vt[a * k + b] = x;
                vt[b * k + a] = x;
            }
        }

        // 5. Özayrışım, rank, W.
        let mut r = 0usize;
        let mut w = Vec::new();
        let mut kosul_orani = 0.0f64;
        if k > 0 {
            let oz = simetrik_ozayrisim(&vt, k)?;
            let lmax = oz.degerler[0];
            if lmax > 0.0 {
                let esik = 1e-10 * lmax;
                r = oz.degerler.iter().filter(|&&l| l > esik).count();
                w = vec![0.0f64; r * k];
                for i in 0..r {
                    let c = 1.0 / libm::sqrt(oz.degerler[i]);
                    for j in 0..k {
                        w[i * k + j] = c * oz.vektorler[j * k + i] * d[j];
                    }
                }
                kosul_orani = oz.degerler[r - 1] / lmax;
            }
        }
        let v_kosegen: Vec<f64> = (0..k).map(|j| v[j * k + j]).collect();
        let esik_kosulu = esik_kosulu(&vt, &v_kosegen, k, r, kosul_orani);

        // Denge sütunlarına kısıtlı rank (tabaka dummy'lerinin birleşmeden doğan bağımlılığı sayılmaz).
        let mut r_denge = 0usize;
        let kd = denge.len();
        if kd > 0 {
            let mut alt = vec![0.0f64; kd * kd];
            for (a, &ja) in denge.iter().enumerate() {
                for (b, &jb) in denge.iter().enumerate() {
                    alt[a * kd + b] = vt[ja * k + jb];
                }
            }
            let oz = simetrik_ozayrisim(&alt, kd)?;
            let lmax = oz.degerler[0];
            if lmax > 0.0 {
                let esik = 1e-10 * lmax;
                r_denge = oz.degerler.iter().filter(|&&l| l > esik).count();
            }
        }

        // 6. Eşik ve uyarılar.
        let mut uyarilar = Vec::new();
        let a = if r == 0 {
            uyarilar.push(Uyari::OlcutYok);
            None
        } else {
            Some(ki_kare_yuzdelik(p_a, r as f64))
        };
        if r_denge < k_etkin_denge {
            uyarilar.push(Uyari::RankDusuk {
                k_etkin_denge: k_etkin_denge as u32,
                r_denge: r_denge as u32,
            });
        }
        let ozet = KriterOzeti {
            k: k as u32,
            k_etkin: k_etkin as u32,
            r: r as u32,
            k_etkin_denge: k_etkin_denge as u32,
            r_denge: r_denge as u32,
            sabit_sutunlar,
            a,
            p_a,
        };
        let kriter = Kriter {
            k,
            r,
            veri,
            w,
            w_s,
            n_t,
            n_c,
            uyeler,
            v_kosegen,
            a,
            esik_kosulu,
        };
        Ok((kriter, ozet, uyarilar))
    }

    /// Kodlanmış sütun sayısı K.
    pub fn k(&self) -> usize {
        self.k
    }

    /// Kabul eşiği a; r = 0 ise `None` (her çekim kabul edilir).
    pub fn a(&self) -> Option<f64> {
        self.a
    }

    /// diag(V), ölçeklenmemiş: V = Σ_s w_s² (1/n_t,s + 1/n_c,s) S_s (`kur`, adım 3–4).
    pub fn v_kosegen(&self) -> &[f64] {
        &self.v_kosegen
    }

    /// Ulaşılamayan eşik denetimi uygulanabilir mi (spec §5.1; `esik_kosulu`).
    pub fn esik_denetlenebilir(&self) -> bool {
        self.esik_kosulu
    }

    /// Tabaka sırasıyla deney ve kontrol büyüklükleri ile üyeler.
    pub(crate) fn tabaka(&self, s: usize) -> (f64, f64, &[u32]) {
        (self.n_t[s], self.n_c[s], &self.uyeler[s])
    }

    /// Tabaka sayısı.
    pub(crate) fn tabaka_sayisi(&self) -> usize {
        self.uyeler.len()
    }

    /// Kodlanmış matris (N×K, satır öncelikli).
    pub fn veri(&self) -> &[f64] {
        &self.veri
    }

    /// Kodlanmış matrisi (N×K) geri verir.
    pub fn into_veri(self) -> Vec<f64> {
        self.veri
    }

    /// Tabaka sırasıyla w_s = m_s / m.
    pub fn w_s(&self) -> &[f64] {
        &self.w_s
    }

    /// Beyazlatma matrisi W (r×K, satır öncelikli) ve r.
    pub fn beyazlatma(&self) -> (&[f64], usize) {
        (&self.w, self.r)
    }

    /// M = ‖W d‖². `gruplar`: matris satır sırasıyla (persons sırası). d: tabaka sırası,
    /// üye sırasıyla T ve C toplamları; x̄ = toplam / n_t,s (n_c,s); d = Σ w_s (x̄_T − x̄_C).
    pub fn m(&self, gruplar: &[Grup]) -> f64 {
        let k = self.k;
        if self.r == 0 {
            return 0.0;
        }
        let mut d = vec![0.0f64; k];
        let mut st = vec![0.0f64; k];
        let mut sc = vec![0.0f64; k];
        for (s, uy) in self.uyeler.iter().enumerate() {
            st.iter_mut().for_each(|x| *x = 0.0);
            sc.iter_mut().for_each(|x| *x = 0.0);
            for &p in uy {
                let p = p as usize;
                let hedef = match gruplar.get(p) {
                    Some(Grup::Deney) => &mut st,
                    Some(Grup::Kontrol) => &mut sc,
                    _ => continue,
                };
                for j in 0..k {
                    hedef[j] += self.veri[p * k + j];
                }
            }
            for j in 0..k {
                d[j] += self.w_s[s] * (st[j] / self.n_t[s] - sc[j] / self.n_c[s]);
            }
        }
        let mut toplam = 0.0;
        for i in 0..self.r {
            let mut z = 0.0;
            for j in 0..k {
                z += self.w[i * k + j] * d[j];
            }
            toplam += z * z;
        }
        toplam
    }
}
