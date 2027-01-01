//! Denge raporu: kabul edilen atamada Deney ve Kontrol grupları için SMD ve testler.

use serde::{Deserialize, Serialize};

use rand_chacha::ChaCha20Rng;

use crate::config::{LevelMerge, Role};
use crate::encode::matrix::{KapaliOkuma, RawColumn, ham_sutun, kapali_okuma};
use crate::encode::{Duzey, EncodedColumn, build_levels};
use crate::error::{CoreError, ayrinti};
use crate::kriter::Grup;
use crate::math::{hipergeometrik_olasilik, ki_kare_ust, t_iki_yonlu_p};
use crate::metin::Dil;
use crate::rerand::AllocationResult;
use crate::rng::{Akis, aralikli, kapali_uretec, uretec};
use crate::schema::{Value, interpret_with};
use crate::uyari::Uyari;

/// Permütasyon testindeki karıştırma sayısı (B).
pub const PERMUTASYON_SAYISI: u32 = 10_000;
/// |SMD| bu değere eşit ya da büyükse satır işaretlenir.
pub const SMD_ESIGI: f64 = 0.1;

/// Denge raporu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BalanceReport {
    pub genel: GenelSatir,
    pub satirlar: Vec<RaporSatiri>,
}

impl BalanceReport {
    /// `finish` içinde, rapor hesaplanana dek yer tutucu.
    pub(crate) fn bos() -> BalanceReport {
        BalanceReport {
            genel: GenelSatir {
                m: 0.0,
                a: None,
                r: 0,
                k: 0,
                p_a: 0.0,
                cekim: 0,
                n_t: 0,
                n_c: 0,
            },
            satirlar: Vec::new(),
        }
    }
}

/// Genel satır.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct GenelSatir {
    pub m: f64,
    pub a: Option<f64>,
    pub r: u32,
    pub k: u32,
    pub p_a: f64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cekim: u64,
    pub n_t: u32,
    pub n_c: u32,
}

/// Satır türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum SatirTuru {
    Sayisal,
    Gosterge,
    Duzey,
}

/// Bir grubun özeti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum Ozet {
    Sayisal {
        n: u32,
        ortalama: Option<f64>,
        ss: Option<f64>,
    },
    Oran {
        n: u32,
        sayi: u32,
        oran: Option<f64>,
    },
}

/// Test türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum TestTuru {
    WelchT,
    KiKare,
    FisherKesin,
    Permutasyon,
}

/// Bir testin sonucu; tanımsız değerler `None`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TestSonucu {
    pub tur: TestTuru,
    pub istatistik: Option<f64>,
    pub df: Option<f64>,
    pub p: Option<f64>,
    pub permutasyon: Option<u32>,
}

/// Eksik göstergesinin satırı (spec §4.3): göstergenin geldiği sütun (`ParsedSheet::headers`
/// dizini, `ColumnSpec::index`). Satırın görünen adı ("Eksik: <başlık>") yazılırken kurulur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct GostergeSatiri {
    pub sutun: u32,
}

/// Rapor satırı.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RaporSatiri {
    /// Sütunun başlığı (gösterge satırında da; görünen ad `gorunen_ad`).
    pub degisken: String,
    pub duzey: Option<Duzey>,
    /// Yalnızca `tur = Gosterge` satırında.
    pub gosterge: Option<GostergeSatiri>,
    pub tur: SatirTuru,
    pub deney: Ozet,
    pub kontrol: Ozet,
    pub smd: Option<f64>,
    pub smd_isareti: bool,
    /// Değişken başına bir test; düzey satırlarında yalnızca ilk düzey satırında.
    pub test: Option<TestSonucu>,
    pub eksik_t: u32,
    pub eksik_c: u32,
}

impl RaporSatiri {
    /// Satırın verilen dildeki adı: başlık; gösterge satırında "Eksik: <başlık>".
    pub fn gorunen_ad(&self, dil: Dil) -> String {
        match self.gosterge {
            Some(_) => (dil.metinler().deger.gosterge)(&self.degisken),
            None => self.degisken.clone(),
        }
    }
}

/// |SMD| ≥ 0,1 mi?
pub fn smd_isaretli(smd: Option<f64>) -> bool {
    smd.is_some_and(|s| s.abs() >= SMD_ESIGI)
}

/// n, ortalama (kaydırılmış: x0 + Σ(x − x0)/n, x0 = ilk değer, dosya sırasıyla tek döngü),
/// ss (iki geçiş, aynı ortalamayla, bölen n−1). Sabit dizide her fark tam 0 olduğundan
/// ortalama birebir x0 ve ss tam 0 çıkar.
fn sayisal_ozet(v: &[f64]) -> (u32, Option<f64>, Option<f64>) {
    let n = v.len();
    if n == 0 {
        return (0, None, None);
    }
    let x0 = v[0];
    let mut fark = 0.0;
    for x in v {
        fark += *x - x0;
    }
    let ort = x0 + fark / n as f64;
    if n < 2 {
        return (n as u32, Some(ort), None);
    }
    let mut kk = 0.0;
    for x in v {
        let d = *x - ort;
        kk += d * d;
    }
    (n as u32, Some(ort), Some((kk / (n - 1) as f64).sqrt()))
}

/// Sayısal değişkenin SMD'si ve Welch testi.
fn sayisal_karsilastir(
    t: (u32, Option<f64>, Option<f64>),
    c: (u32, Option<f64>, Option<f64>),
) -> (Option<f64>, TestSonucu) {
    let bos = TestSonucu {
        tur: TestTuru::WelchT,
        istatistik: None,
        df: None,
        p: None,
        permutasyon: None,
    };
    let (Some(mt), Some(mc), Some(st), Some(sc)) = (t.1, c.1, t.2, c.2) else {
        return (None, bos);
    };
    let (vt, vc) = (st * st, sc * sc);
    let payda = ((vt + vc) / 2.0).sqrt();
    let smd = if payda > 0.0 {
        Some((mt - mc) / payda)
    } else {
        None
    };
    if vt == 0.0 && vc == 0.0 {
        return (smd, bos);
    }
    let (nt, nc) = (f64::from(t.0), f64::from(c.0));
    let (at, ac) = (vt / nt, vc / nc);
    let se = (at + ac).sqrt();
    let t_ist = (mt - mc) / se;
    let df = (at + ac) * (at + ac) / (at * at / (nt - 1.0) + ac * ac / (nc - 1.0));
    let p = t_iki_yonlu_p(t_ist, df);
    if t_ist.is_nan() || df.is_nan() || p.is_nan() {
        return (smd, bos);
    }
    (
        smd,
        TestSonucu {
            tur: TestTuru::WelchT,
            istatistik: Some(t_ist),
            df: Some(df),
            p: Some(p),
            permutasyon: None,
        },
    )
}

/// İkili (oran) SMD'si.
fn oran_smd(pt: Option<f64>, pc: Option<f64>) -> Option<f64> {
    let (pt, pc) = (pt?, pc?);
    let payda = ((pt * (1.0 - pt) + pc * (1.0 - pc)) / 2.0).sqrt();
    if payda > 0.0 {
        Some((pt - pc) / payda)
    } else {
        None
    }
}

fn oran(sayi: u32, n: u32) -> Option<f64> {
    if n == 0 {
        None
    } else {
        Some(f64::from(sayi) / f64::from(n))
    }
}

/// Bir düzeyin satırı (test dışarıda doldurulur). `etiket`: true = Deney.
fn duzey_satiri(
    degisken: String,
    duzey_adi: Option<Duzey>,
    tur: SatirTuru,
    d: usize,
    duzey: &[usize],
    etiket: &[bool],
) -> RaporSatiri {
    let (mut nt, mut nc, mut st, mut sc) = (0u32, 0u32, 0u32, 0u32);
    for (i, &x) in duzey.iter().enumerate() {
        if etiket[i] {
            nt += 1;
            st += u32::from(x == d);
        } else {
            nc += 1;
            sc += u32::from(x == d);
        }
    }
    let (pt, pc) = (oran(st, nt), oran(sc, nc));
    let smd = oran_smd(pt, pc);
    RaporSatiri {
        degisken,
        duzey: duzey_adi,
        gosterge: None,
        tur,
        deney: Ozet::Oran {
            n: nt,
            sayi: st,
            oran: pt,
        },
        kontrol: Ozet::Oran {
            n: nc,
            sayi: sc,
            oran: pc,
        },
        smd,
        smd_isareti: smd_isaretli(smd),
        test: None,
        eksik_t: 0,
        eksik_c: 0,
    }
}

/// Düzey × (T, C) sayım tablosu için Pearson X².
fn ki_kare_istatistigi(tablo_t: &[f64], tablo_c: &[f64], bt: &[f64], bc: &[f64]) -> f64 {
    let mut x2 = 0.0;
    for l in 0..tablo_t.len() {
        let d = tablo_t[l] - bt[l];
        x2 += d * d / bt[l];
        let d = tablo_c[l] - bc[l];
        x2 += d * d / bc[l];
    }
    x2
}

/// Fisher kesin testi (iki yönlü, R yöntemi). Satırlar: düzeyler, sütunlar: T, C.
fn fisher_p(t: [u64; 2], c: [u64; 2]) -> f64 {
    let m = t[0] + c[0];
    let n = t[1] + c[1];
    let kk = t[0] + t[1];
    let gozlenen = hipergeometrik_olasilik(t[0], m, n, kk);
    let esik = gozlenen * (1.0 + 1e-7);
    let alt = kk.saturating_sub(n);
    let ust = kk.min(m);
    let mut toplam = 0.0;
    for k in alt..=ust {
        let d = hipergeometrik_olasilik(k, m, n, kk);
        if d <= esik {
            toplam += d;
        }
    }
    toplam.min(1.0)
}

/// Kategorik test: `duzey[i]` kişi i'nin düzey dizini (0..l), `kisiler.etiket[i]` grubu.
/// Dönüş: test (kalan düzey < 2 ya da bir grup boşsa `None`).
fn kategorik_test(
    duzey: &[usize],
    l: usize,
    etiket: &[bool],
    rng: &mut rand_chacha::ChaCha20Rng,
) -> Option<TestSonucu> {
    let mut t = vec![0u64; l];
    let mut c = vec![0u64; l];
    for (i, &d) in duzey.iter().enumerate() {
        if etiket[i] {
            t[d] += 1;
        } else {
            c[d] += 1;
        }
    }
    // Toplamı 0 olan düzeyler çıkarılır (yeniden dizinlenir).
    let mut yeni = vec![usize::MAX; l];
    let mut kalan = 0usize;
    for j in 0..l {
        if t[j] + c[j] > 0 {
            yeni[j] = kalan;
            kalan += 1;
        }
    }
    let nt: u64 = t.iter().sum();
    let nc: u64 = c.iter().sum();
    if kalan < 2 || nt == 0 || nc == 0 {
        return None;
    }
    let tf: Vec<f64> = (0..l)
        .filter(|&j| yeni[j] != usize::MAX)
        .map(|j| t[j] as f64)
        .collect();
    let cf: Vec<f64> = (0..l)
        .filter(|&j| yeni[j] != usize::MAX)
        .map(|j| c[j] as f64)
        .collect();
    let n = (nt + nc) as f64;
    let (ntf, ncf) = (nt as f64, nc as f64);
    let bt: Vec<f64> = tf.iter().zip(&cf).map(|(a, b)| (a + b) * ntf / n).collect();
    let bc: Vec<f64> = tf.iter().zip(&cf).map(|(a, b)| (a + b) * ncf / n).collect();
    let x2 = ki_kare_istatistigi(&tf, &cf, &bt, &bc);
    let df = (kalan - 1) as f64;
    let kucuk = bt.iter().chain(bc.iter()).any(|&e| e < 5.0);
    if !kucuk {
        return Some(TestSonucu {
            tur: TestTuru::KiKare,
            istatistik: Some(x2),
            df: Some(df),
            p: Some(ki_kare_ust(x2, df)),
            permutasyon: None,
        });
    }
    if kalan == 2 {
        let p = fisher_p([tf[0] as u64, tf[1] as u64], [cf[0] as u64, cf[1] as u64]);
        return Some(TestSonucu {
            tur: TestTuru::FisherKesin,
            istatistik: None,
            df: None,
            p: Some(p),
            permutasyon: None,
        });
    }
    // Permütasyon: yalnızca kalan düzeyli kişiler, kenar toplamları sabit.
    let idx: Vec<usize> = duzey.iter().map(|&d| yeni[d]).collect();
    let esik = x2 * (1.0 - 64.0 * f64::EPSILON);
    let mut say = 0u32;
    let mut etiket = etiket.to_vec();
    let mut pt = vec![0.0f64; kalan];
    let mut pc = vec![0.0f64; kalan];
    for _ in 0..PERMUTASYON_SAYISI {
        for i in (1..etiket.len()).rev() {
            let j = aralikli(rng, (i + 1) as u64) as usize;
            etiket.swap(i, j);
        }
        pt.iter_mut().for_each(|x| *x = 0.0);
        pc.iter_mut().for_each(|x| *x = 0.0);
        for (i, &d) in idx.iter().enumerate() {
            if etiket[i] {
                pt[d] += 1.0;
            } else {
                pc[d] += 1.0;
            }
        }
        if ki_kare_istatistigi(&pt, &pc, &bt, &bc) >= esik {
            say += 1;
        }
    }
    let p = (1.0 + f64::from(say)) / (1.0 + f64::from(PERMUTASYON_SAYISI));
    Some(TestSonucu {
        tur: TestTuru::Permutasyon,
        istatistik: Some(x2),
        df: Some(df),
        p: Some(p),
        permutasyon: Some(PERMUTASYON_SAYISI),
    })
}

/// Deney ve Kontrol kişileri (kişi sırasıyla): `persons` dizini ve etiket (true = Deney).
fn deney_kontrol(result: &AllocationResult) -> Result<(Vec<usize>, Vec<bool>), CoreError> {
    if result.atama.gruplar.len() != result.kodlama.persons.len() {
        return Err(CoreError::IcHata(ayrinti!(ic_denge_grup_sayisi)));
    }
    let mut secili: Vec<usize> = Vec::new();
    let mut etiket: Vec<bool> = Vec::new();
    for (i, g) in result.atama.gruplar.iter().enumerate() {
        match g {
            Grup::Deney => {
                secili.push(i);
                etiket.push(true);
            }
            Grup::Kontrol => {
                secili.push(i);
                etiket.push(false);
            }
            Grup::Atanmadi => {}
        }
    }
    Ok((secili, etiket))
}

/// Sayı bilgisinin satırları: `Sayisal` ve (`gostergeli` ise) `Gosterge`. `gozlem`: seçili
/// kişilerin gözlenen değerleri (eksik `None`). Gösterge testi `rng`den çekebilir. `sutun`:
/// sütunun `ColumnSpec::index`'i (gösterge satırının yapısı).
fn sayisal_satirlar(
    baslik: &str,
    sutun: u32,
    gozlem: &[Option<f64>],
    etiket: &[bool],
    gostergeli: bool,
    rng: &mut ChaCha20Rng,
    satirlar: &mut Vec<RaporSatiri>,
) {
    let (mut vt, mut vc) = (Vec::new(), Vec::new());
    let (mut et, mut ec) = (0u32, 0u32);
    for (j, g) in gozlem.iter().enumerate() {
        match (g, etiket[j]) {
            (Some(x), true) => vt.push(*x),
            (Some(x), false) => vc.push(*x),
            (None, true) => et += 1,
            (None, false) => ec += 1,
        }
    }
    let (ot, oc) = (sayisal_ozet(&vt), sayisal_ozet(&vc));
    let (smd, test) = sayisal_karsilastir(ot, oc);
    satirlar.push(RaporSatiri {
        degisken: baslik.to_string(),
        duzey: None,
        gosterge: None,
        tur: SatirTuru::Sayisal,
        deney: Ozet::Sayisal {
            n: ot.0,
            ortalama: ot.1,
            ss: ot.2,
        },
        kontrol: Ozet::Sayisal {
            n: oc.0,
            ortalama: oc.1,
            ss: oc.2,
        },
        smd,
        smd_isareti: smd_isaretli(smd),
        test: Some(test),
        eksik_t: et,
        eksik_c: ec,
    });
    if gostergeli {
        let duzey: Vec<usize> = gozlem.iter().map(|g| usize::from(g.is_none())).collect();
        let mut s = duzey_satiri(
            baslik.to_string(),
            None,
            SatirTuru::Gosterge,
            1,
            &duzey,
            etiket,
        );
        s.gosterge = Some(GostergeSatiri { sutun });
        s.test = kategorik_test(&duzey, 2, etiket, rng);
        satirlar.push(s);
    }
}

/// Seçenek bilgisinin düzey satırları; test ilk düzey satırında. `duzey[j]`: seçili kişinin
/// `duzeyler` dizini.
fn secenek_satirlari(
    baslik: &str,
    duzeyler: &[Duzey],
    duzey: &[usize],
    etiket: &[bool],
    rng: &mut ChaCha20Rng,
    satirlar: &mut Vec<RaporSatiri>,
) {
    let l = duzeyler.len();
    let mut ilk = true;
    for (d, ad) in duzeyler.iter().enumerate() {
        let mut s = duzey_satiri(
            baslik.to_string(),
            Some(ad.clone()),
            SatirTuru::Duzey,
            d,
            duzey,
            etiket,
        );
        if ilk {
            s.test = kategorik_test(duzey, l, etiket, rng);
            ilk = false;
        }
        satirlar.push(s);
    }
}

/// Kabul edilen atama için denge raporunu hesaplar (yalnızca dengelenen bilgiler). Permütasyon
/// testleri tek bir akıştan (`Akis::Permutasyon`) değişken sırasıyla çeker (v0.3.0 ile aynı).
/// Kapalı bilgiler bu akışı kullanmaz (`kapali_raporu`, spec §7.2).
pub fn denge_raporu(result: &AllocationResult) -> Result<BalanceReport, CoreError> {
    let rng = &mut uretec(result.config.seed, Akis::Permutasyon);
    let kod = &result.kodlama;
    let k = kod.k as usize;
    let (secili, etiket) = deney_kontrol(result)?;
    let n_t = etiket.iter().filter(|&&e| e).count() as u32;
    let n_c = etiket.len() as u32 - n_t;
    let mut satirlar: Vec<RaporSatiri> = Vec::new();

    for var in &kod.variables {
        let ci = result
            .config
            .columns
            .iter()
            .position(|c| c.index == var.source)
            .ok_or_else(|| CoreError::IcHata(ayrinti!(ic_denge_sutun_yok)))?;
        let spec = &result.config.columns[ci];
        if var.role == Role::Numeric {
            let ayirici =
                crate::encode::matrix::sutun_ayiricisi(&result.sayfa, spec, var.role, ci)?;
            let gozlem: Vec<Option<f64>> = secili
                .iter()
                .map(|&i| {
                    let satir = &result.sayfa.rows[kod.persons[i] as usize];
                    match satir.cells.get(ci).map(|c| interpret_with(c, ayirici)) {
                        Some(Value::Number { value, .. }) => Some(value),
                        Some(Value::Date(s)) => Some(s),
                        _ => None,
                    }
                })
                .collect();
            let gostergeli = kod.columns.iter().any(
                |c| matches!(c, EncodedColumn::MissingIndicator { source } if *source == var.source),
            );
            sayisal_satirlar(
                &var.header,
                var.source,
                &gozlem,
                &etiket,
                gostergeli,
                rng,
                &mut satirlar,
            );
        } else {
            // Kategorik/tabaka: düzey kukla sütunlardan.
            let kukla: Vec<usize> = kod
                .columns
                .iter()
                .enumerate()
                .filter(|(_, c)| matches!(c, EncodedColumn::Dummy { source, .. } if *source == var.source))
                .map(|(j, _)| j)
                .collect();
            let duzey: Vec<usize> = secili
                .iter()
                .map(|&i| {
                    kukla
                        .iter()
                        .position(|&j| kod.data[i * k + j] == 1.0)
                        .map_or(0, |p| p + 1)
                })
                .collect();
            secenek_satirlari(
                &var.header,
                &var.levels,
                &duzey,
                &etiket,
                rng,
                &mut satirlar,
            );
        }
    }
    Ok(BalanceReport {
        genel: GenelSatir {
            m: result.atama.m,
            a: result.kriter.a,
            r: result.kriter.r,
            k: result.kriter.k,
            p_a: result.kriter.p_a,
            cekim: result.atama.cekim,
            n_t,
            n_c,
        },
        satirlar,
    })
}

/// Kapalı bilgilerin (APA tablosuna dengelenmeden giren sütunların) satırları, sütunların dosya
/// sırasıyla. Satır biçimi ve betimleyiciler denge raporuyla aynıdır (§7.2, §7.3):
/// - Sayı: sayı olmayan hücreler eksik sayılır (`SayiOlmayanDeger`); uygun kişilerde en az bir
///   eksik varsa (iki eksik yönteminde de) `Gosterge` satırı eklenir.
/// - Seçenek: düzeyler `build_levels(…, merges, true)` ile; eksik "Eksik" düzeyi olur ve teste girer.
/// - Ondalık ayırıcısı belirsiz/çelişkili ve seçilmemiş sayı sütunu atlanır (`KapaliSutunAtlandi`).
///
/// Permütasyon akışı (spec §7.2, Görev 19): her kapalı sütun kendi üretecinden çeker,
/// `kapali_uretec(tohum, spec.index)`. Bir kapalı sütunu gizlemek, göstermek ya da tablodaki
/// yerini değiştirmek başka hiçbir satırın *p* değerini değiştirmez; dengelenenlerin akışına
/// (`Akis::Permutasyon`) dokunulmaz. Satırlar `satirlari_temizle`'den geçirilmelidir.
/// `bicim_surumu`: düzey anahtarlarının kuralı (`level_key_surumle`), atamayla aynı.
pub(crate) fn kapali_raporu(
    result: &AllocationResult,
    bicim_surumu: u32,
) -> Result<(Vec<RaporSatiri>, Vec<Uyari>), CoreError> {
    let kod = &result.kodlama;
    let (secili, etiket) = deney_kontrol(result)?;
    let mut satirlar: Vec<RaporSatiri> = Vec::new();
    let mut uyarilar: Vec<Uyari> = Vec::new();
    for (ci, spec) in result.config.columns.iter().enumerate() {
        let (rol, ayirici) = match kapali_okuma(&result.sayfa, &result.config, spec, ci)? {
            None => continue,
            Some(KapaliOkuma::Atla) => {
                uyarilar.push(Uyari::KapaliSutunAtlandi {
                    sutun: spec.header.clone(),
                });
                continue;
            }
            Some(KapaliOkuma::Oku { rol, ayirici }) => (rol, ayirici),
        };
        let rng = &mut kapali_uretec(result.config.seed, spec.index);
        let (ham, uyari) = ham_sutun(&result.sayfa, spec, ci, rol, ayirici, bicim_surumu);
        uyarilar.extend(uyari);
        match ham {
            RawColumn::Numeric(col) => {
                let gozlem: Vec<Option<f64>> = secili
                    .iter()
                    .map(|&i| col[kod.persons[i] as usize])
                    .collect();
                let gostergeli = kod.persons.iter().any(|&p| col[p as usize].is_none());
                sayisal_satirlar(
                    &spec.header,
                    spec.index,
                    &gozlem,
                    &etiket,
                    gostergeli,
                    rng,
                    &mut satirlar,
                );
            }
            RawColumn::Categorical(col) => {
                let keys: Vec<Option<Duzey>> = kod
                    .persons
                    .iter()
                    .map(|&p| col[p as usize].clone())
                    .collect();
                // Uygun kişilerde bulunmayan birleştirme kaynakları atlanır: kapalı bilgi atamayı
                // durdurmamalı.
                let merges: Vec<LevelMerge> = spec
                    .merges
                    .iter()
                    .filter_map(|m| {
                        let from: Vec<Duzey> = m
                            .from
                            .iter()
                            .filter(|f| keys.iter().any(|k| k.as_ref() == Some(*f)))
                            .cloned()
                            .collect();
                        (!from.is_empty()).then(|| LevelMerge {
                            from,
                            to: m.to.clone(),
                        })
                    })
                    .collect();
                let tablo = build_levels(&keys, &merges, true)?;
                let duzey: Vec<usize> = secili
                    .iter()
                    .map(|&i| {
                        tablo.assignment[i]
                            .map(|a| a as usize)
                            .ok_or_else(|| CoreError::IcHata(ayrinti!(ic_kapali_atanmamis)))
                    })
                    .collect::<Result<_, _>>()?;
                secenek_satirlari(
                    &spec.header,
                    &tablo.order,
                    &duzey,
                    &etiket,
                    rng,
                    &mut satirlar,
                );
            }
        }
    }
    Ok((satirlar, uyarilar))
}

/// Rapordaki betimleyici istatistikleri (SMD, t, df, p, ortalama, SS, oran) sonluluk açısından
/// temizler. Hata ayıklama derlemesinde (`debug_assertions`) beklenmedik NaN/±∞ `IC_HATA` verir;
/// sürüm derlemesinde değer `None` ("—") olur ve `SONLU_OLMAYAN_ISTATISTIK` uyarısı eklenir.
pub(crate) fn betimleyicileri_temizle(
    rapor: &mut BalanceReport,
    uyarilar: &mut Vec<Uyari>,
) -> Result<(), CoreError> {
    satirlari_temizle(&mut rapor.satirlar, uyarilar)
}

/// `betimleyicileri_temizle`'nin satır listesi için olanı (kapalı satırlar).
pub(crate) fn satirlari_temizle(
    satirlar: &mut [RaporSatiri],
    uyarilar: &mut Vec<Uyari>,
) -> Result<(), CoreError> {
    temizle_ic(satirlar, uyarilar, cfg!(debug_assertions))
}

/// `kati`: sonlu olmayan değerde hata ver; değilse `None` yap ve uyar.
fn temizle_ic(
    satirlar: &mut [RaporSatiri],
    uyarilar: &mut Vec<Uyari>,
    kati: bool,
) -> Result<(), CoreError> {
    for (i, satir) in satirlar.iter_mut().enumerate() {
        // Uyarı başlığı ve gösterge olduğunu taşır; adı arayüz kendi dilinde kurar.
        let degisken = satir.degisken.clone();
        let gosterge = satir.gosterge.is_some();
        let mut kontrol = |alan: &str, yol: &str, x: &mut Option<f64>| -> Result<(), CoreError> {
            if x.is_some_and(|v| !v.is_finite()) {
                if kati {
                    return Err(CoreError::IcHata(ayrinti!(denge_sonlu_degil(i, yol))));
                }
                *x = None;
                uyarilar.push(Uyari::SonluOlmayanIstatistik {
                    degisken: degisken.clone(),
                    gosterge,
                    alan: alan.to_string(),
                });
            }
            Ok(())
        };
        kontrol("smd", "smd", &mut satir.smd)?;
        if satir.smd.is_none() {
            // Temizlenen (ya da zaten eksik) SMD için işaret kalmaz: satır tutarlı olsun.
            satir.smd_isareti = false;
        }
        for (yol, ozet) in [("deney", &mut satir.deney), ("kontrol", &mut satir.kontrol)] {
            match ozet {
                Ozet::Sayisal { ortalama, ss, .. } => {
                    kontrol("ortalama", &format!("{yol}.ortalama"), ortalama)?;
                    kontrol("ss", &format!("{yol}.ss"), ss)?;
                }
                Ozet::Oran { oran, .. } => kontrol("oran", &format!("{yol}.oran"), oran)?,
            }
        }
        if let Some(t) = satir.test.as_mut() {
            kontrol("istatistik", "test.istatistik", &mut t.istatistik)?;
            kontrol("df", "test.df", &mut t.df)?;
            kontrol("p", "test.p", &mut t.p)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sayisal_ozet_sabit_dizide_ortalama_birebir_ss_tam_sifir() {
        for x in [36.6, 0.1] {
            for n in [7usize, 13] {
                let (adet, ort, ss) = sayisal_ozet(&vec![x; n]);
                assert_eq!(adet, n as u32);
                assert_eq!(ort.map(f64::to_bits), Some(x.to_bits()), "{x} × {n}");
                assert_eq!(ss.map(f64::to_bits), Some(0.0f64.to_bits()), "{x} × {n}");
            }
        }
    }

    #[test]
    fn sayisal_ozet_farkli_degerde_ss_pozitif() {
        let (_, _, ss) = sayisal_ozet(&[36.6, 36.600001]);
        assert!(ss.unwrap() > 0.0);
    }

    #[test]
    fn sayisal_ozet_bos_ve_tek_eleman() {
        assert_eq!(sayisal_ozet(&[]), (0, None, None));
        assert_eq!(sayisal_ozet(&[36.6]), (1, Some(36.6), None));
    }

    fn satir(smd: Option<f64>, p: Option<f64>) -> RaporSatiri {
        RaporSatiri {
            degisken: "Yaş".into(),
            duzey: None,
            gosterge: None,
            tur: SatirTuru::Sayisal,
            deney: Ozet::Sayisal {
                n: 5,
                ortalama: Some(1.0),
                ss: Some(2.0),
            },
            kontrol: Ozet::Sayisal {
                n: 5,
                ortalama: Some(1.5),
                ss: Some(2.5),
            },
            smd,
            smd_isareti: false,
            test: Some(TestSonucu {
                tur: TestTuru::WelchT,
                istatistik: Some(0.5),
                df: Some(8.0),
                p,
                permutasyon: None,
            }),
            eksik_t: 0,
            eksik_c: 0,
        }
    }

    fn rapor(s: RaporSatiri) -> BalanceReport {
        let mut r = BalanceReport::bos();
        r.satirlar.push(s);
        r
    }

    #[test]
    fn kati_modda_ic_hata() {
        let mut r = rapor(satir(Some(f64::NAN), Some(0.5)));
        let mut u = Vec::new();
        let e = temizle_ic(&mut r.satirlar, &mut u, true).unwrap_err();
        assert_eq!(e.kod(), "IC_HATA");
        assert!(u.is_empty());
    }

    #[test]
    fn gevsek_modda_none_uyari() {
        let mut r = rapor(satir(Some(f64::NAN), Some(f64::INFINITY)));
        r.satirlar[0].smd_isareti = true;
        let mut u = Vec::new();
        temizle_ic(&mut r.satirlar, &mut u, false).unwrap();
        let s = &r.satirlar[0];
        assert_eq!(s.smd, None);
        assert!(!s.smd_isareti, "smd temizlenince işaret de kalkmalı");
        assert_eq!(s.test.as_ref().unwrap().p, None);
        assert_eq!(s.test.as_ref().unwrap().istatistik, Some(0.5));
        assert_eq!(s.test.as_ref().unwrap().df, Some(8.0));
        assert_eq!(
            s.deney,
            Ozet::Sayisal {
                n: 5,
                ortalama: Some(1.0),
                ss: Some(2.0)
            }
        );
        assert_eq!(
            u,
            vec![
                Uyari::SonluOlmayanIstatistik {
                    degisken: "Yaş".into(),
                    gosterge: false,
                    alan: "smd".into()
                },
                Uyari::SonluOlmayanIstatistik {
                    degisken: "Yaş".into(),
                    gosterge: false,
                    alan: "p".into()
                },
            ]
        );
    }

    /// Gösterge satırının uyarısı adı dile göre kurmaz: başlığı ve gösterge olduğunu taşır,
    /// metni arayüz kendi dilinde kurar.
    #[test]
    fn gosterge_uyarisi_dile_bagli_ad_tasimaz() {
        let mut s = satir(Some(f64::NAN), Some(0.5));
        s.degisken = "Age".into();
        s.tur = SatirTuru::Gosterge;
        s.gosterge = Some(GostergeSatiri { sutun: 0 });
        let mut r = rapor(s);
        let mut u = Vec::new();
        temizle_ic(&mut r.satirlar, &mut u, false).unwrap();
        assert_eq!(
            serde_json::to_value(&u).unwrap(),
            serde_json::json!([{
                "kod": "SONLU_OLMAYAN_ISTATISTIK",
                "degisken": "Age",
                "gosterge": true,
                "alan": "smd"
            }])
        );
    }

    #[test]
    fn sonlu_degerler_degismez() {
        let mut r = rapor(satir(Some(0.2), Some(0.5)));
        let ilk = r.clone();
        let mut u = Vec::new();
        temizle_ic(&mut r.satirlar, &mut u, true).unwrap();
        assert_eq!(r, ilk);
        assert!(u.is_empty());
    }
}
