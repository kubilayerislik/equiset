//! Koşullu referans çekici, ön çekim ve süre tahmini (Görev 3; spec Karar 3 madde 1 ve 3,
//! Karar 5 madde 2, 4 ve 5, §5.6, §5.7).
//!
//! **Referans dağılımı kuralı.** Kimin atandığı gözlenen hâliyle sabittir. Her çekimde yalnızca
//! atanan kişiler, kendi tabakalarında ve gözlenen grup sayılarıyla (n_T,s, n_C,s) Deney ve
//! Kontrol arasında yeniden bölünür. Atanmayan kimse bir gruba girmez.
//!
//! **Çekim.** Her tabakada atananların dizisi, atamadaki çekimle (`Allocator::cekim_yap`) aynı
//! kısmi Fisher–Yates döngüsüyle karıştırılır: konum i = 0 … n_T,s + n_C,s − 1 için
//! `j = i + aralikli(rng, n − i)`. Dizi bir önceki çekimin sırasından sürer. İlk n_T,s konum
//! Deney'dir.
//!
//! **M ve kabul** (spec §5.7; proje sahibi, 20 Aralık 2026, seçenek B). M, atamanın işleviyle
//! (`m_hesapla`), aynı ölçütle (V, eşik a, tabaka ağırlıkları; `Tasarim::kriter`) ve atamadaki
//! gibi karıştırma sırasıyla (konum sırası) hesaplanır. M ≤ a ise ya da r = 0 ise çekim kabul
//! edilir.
//!
//! Gerekçe: atananlar sabitken tasarımdaki karıştırma sırası, onların eşit olasılıklı rastgele
//! bir sırasıdır. Bu yüzden referans dağılımı, kayan nokta dahil, tasarımın dağılımının
//! aynısıdır. Kayan noktada toplama birleşmeli olmadığından, a'ya kayan nokta hatası kadar yakın
//! bir bölünmenin kabulü sıraya bağlı olabilir; tasarımda da böyledir.
//!
//! m = N bir tasarımda çekici, tasarımın kendi akışıyla çalıştırılınca atamanın çekimleriyle aynı
//! kabul sırasını, aynı bölünmeleri ve aynı M bitlerini verir. İlk kabul gözlenen atamadır ve
//! M'si Parametreler'dekiyle bit düzeyinde aynıdır (`cekici_tasarimla_denk_*` testleri,
//! ondalıklı veriyle).
//!
//! **Akışlar.** Blok i, `analiz_uretec(analiz_tohumu, Blok, i)` ile çeker; ön çekim
//! `analiz_uretec(analiz_tohumu, OnCekim, 0)` ile. Ön çekim en çok 100 kabulde durduğu için
//! (bir blok) yalnızca ön çekim bloğu 0 kullanılır.

use std::sync::Arc;

use rand_chacha::ChaCha20Rng;

use crate::analiz::hata::AnalizHatasi;
use crate::analiz::istatistik::atama_ozeti;
use crate::analiz::tasarim::Tasarim;
use crate::analiz::{B, ON_CEKIM_DENEME, ON_CEKIM_KABUL, SURE_ONAY_SN};
use crate::math::clopper_pearson;
use crate::rerand::{MTamponu, m_hesapla};
use crate::rng::{AnalizAkisi, analiz_uretec, aralikli};

/// Çekicinin tasarıma erişimi: ödünç (bloklar, testler) ya da paylaşılan (`Analiz`'in kendi
/// içinde tuttuğu ön çekim; Görev 8). Çekim ikisinde de aynıdır.
enum TasarimErisimi<'a> {
    Odunc(&'a Tasarim),
    Paylasilan(Arc<Tasarim>),
}

impl TasarimErisimi<'_> {
    fn tasarim(&self) -> &Tasarim {
        match self {
            TasarimErisimi::Odunc(t) => t,
            TasarimErisimi::Paylasilan(t) => t,
        }
    }
}

/// Koşullu referans çekici: atananlar sabitken tabaka içi yeniden bölünme ve M ≤ a kabulü.
pub struct KosulluCekici<'a> {
    t: TasarimErisimi<'a>,
    rng: ChaCha20Rng,
    /// Tabaka sırasıyla atananların dizisi; çekimler arasında karıştırılmış hâliyle sürer.
    diziler: Vec<Vec<u32>>,
    /// Persons sırasıyla: son çekimde Deney mi.
    deney: Vec<bool>,
    tampon: MTamponu,
    son_m: f64,
}

impl<'a> KosulluCekici<'a> {
    /// `rng` ile çeken bir çekici kurar. Akışı çağıran seçer: bloklar için [`Self::blok`].
    pub fn new(t: &'a Tasarim, rng: ChaCha20Rng) -> KosulluCekici<'a> {
        KosulluCekici::kur(TasarimErisimi::Odunc(t), rng)
    }

    fn kur(erisim: TasarimErisimi<'a>, rng: ChaCha20Rng) -> KosulluCekici<'a> {
        let t = erisim.tasarim();
        debug_assert_eq!(t.atanan.len(), t.sonuc.plan.tabakalar.len());
        debug_assert!(
            t.atanan
                .iter()
                .zip(&t.sonuc.plan.tabakalar)
                .all(|(a, tb)| a.len() == (tb.n_t + tb.n_c) as usize)
        );
        let diziler = t.atanan.clone();
        let deney = vec![false; t.gozlenen_deney.len()];
        let tampon = MTamponu::new(t.sonuc.kodlama.k as usize);
        KosulluCekici {
            t: erisim,
            rng,
            diziler,
            deney,
            tampon,
            son_m: f64::NAN,
        }
    }

    /// Referans çekimlerinin i. bloğunun çekicisi: akış `(1 << 32) | i`, anahtar analiz tohumu.
    pub fn blok(t: &'a Tasarim, analiz_tohumu: u64, i: u32) -> KosulluCekici<'a> {
        KosulluCekici::new(t, analiz_uretec(analiz_tohumu, AnalizAkisi::Blok, i))
    }

    /// Bir çekim yapar; M ≤ a ise ya da r = 0 ise `true`.
    pub fn dene(&mut self) -> bool {
        let t = self.t.tasarim();
        let plan = &t.sonuc.plan;
        for (s, tb) in plan.tabakalar.iter().enumerate() {
            let dizi = &mut self.diziler[s];
            let (nt, nc) = (tb.n_t as usize, tb.n_c as usize);
            let n_s = dizi.len();
            for i in 0..nt + nc {
                let j = i + aralikli(&mut self.rng, (n_s - i) as u64) as usize;
                dizi.swap(i, j);
            }
            for (konum, &p) in dizi.iter().enumerate() {
                self.deney[p as usize] = konum < nt;
            }
        }
        let m = m_hesapla(&t.kriter, plan, &self.diziler, &mut self.tampon);
        self.son_m = m;
        let (_, r) = t.kriter.beyazlatma();
        r == 0 || t.sonuc.kriter.a.is_none_or(|a| m <= a)
    }

    /// Persons sırasıyla: son çekimde Deney mi. Atanan ve Deney olmayan kişi Kontrol'dür;
    /// atanmayan kişi hep `false`'tur. Yalnızca son kabulden sonra anlamlıdır.
    pub fn deney_mi(&self) -> &[bool] {
        &self.deney
    }

    /// Son çekimin M'si (çekim yapılmadıysa NaN).
    pub fn son_m(&self) -> f64 {
        self.son_m
    }

    /// Yalnızca testler: tasarımın kendi akışıyla (atama tohumu, `Akis::Cekim`) çeken çekici;
    /// m = N tasarımda atamanın çekimleriyle denkliği sınamak için.
    #[cfg(feature = "test-helpers")]
    pub fn tasarim_akisiyla(t: &'a Tasarim) -> KosulluCekici<'a> {
        KosulluCekici::new(
            t,
            crate::rng::uretec(t.sonuc.config.seed, crate::rng::Akis::Cekim),
        )
    }

    /// Yalnızca testler: tabaka sırasıyla atananların güncel (karıştırılmış) dizileri.
    #[cfg(feature = "test-helpers")]
    pub fn diziler(&self) -> &[Vec<u32>] {
        &self.diziler
    }
}

/// Yalnızca testler: verilen tabaka dizilerinin M'si (her tabakada ilk n_T,s konum Deney);
/// yeni bir tamponla, `m_hesapla`'nın bağımsız bir çağrısı.
#[cfg(feature = "test-helpers")]
pub fn m_dizilerden(t: &Tasarim, diziler: &[Vec<u32>]) -> f64 {
    let mut tampon = MTamponu::new(t.sonuc.kodlama.k as usize);
    m_hesapla(&t.kriter, &t.sonuc.plan, diziler, &mut tampon)
}

/// Yalnızca testler: bölünmenin (persons sırasıyla Deney mi) dosya sırasıyla M'si: her tabakada
/// önce Deney'dekiler, sonra Kontrol'dekiler, ikisi de `Tasarim::atanan` sırasıyla; yeni bir
/// tamponla, `m_hesapla`'nın bağımsız bir çağrısı. Diyadik veride çekicinin M'sine eşittir.
#[cfg(feature = "test-helpers")]
pub fn m_bolunme(t: &Tasarim, deney_mi: &[bool]) -> f64 {
    let diziler: Vec<Vec<u32>> = t
        .atanan
        .iter()
        .map(|uyeler| {
            let mut d: Vec<u32> = Vec::new();
            for &p in uyeler {
                if deney_mi[p as usize] {
                    d.push(p);
                }
            }
            for &p in uyeler {
                if !deney_mi[p as usize] {
                    d.push(p);
                }
            }
            d
        })
        .collect();
    let mut tampon = MTamponu::new(t.sonuc.kodlama.k as usize);
    m_hesapla(&t.kriter, &t.sonuc.plan, &diziler, &mut tampon)
}

/// Ön çekimin durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnCekimDurumu {
    pub deneme: u64,
    pub kabul: u64,
    /// Kabul ≥ 100 ya da deneme ≥ 100.000. 60 saniyelik sınırı çağıran uygular.
    pub bitti: bool,
}

/// Ön çekim (spec §5.6): kendi akışıyla çeker; kabulleri B'ye sayılmaz.
pub struct OnCekim<'a> {
    cekici: KosulluCekici<'a>,
    durum: OnCekimDurumu,
    /// Persons sırasıyla bütün atananlar (atama özeti için; `CekimKaydi::ozet` ile aynı bayt dizisi).
    atananlar: Vec<u32>,
    /// Kabul edilen ön çekim atamalarının 64 bitlik özetleri, kabul sırasıyla (Görev 8: ön çekimdeki
    /// farklı atama sayısı).
    ozetler: Vec<u64>,
}

impl<'a> OnCekim<'a> {
    /// Ön çekim bloğu 0'ın akışıyla (`(2 << 32) | 0`, anahtar analiz tohumu) kurar.
    pub fn new(t: &'a Tasarim, analiz_tohumu: u64) -> OnCekim<'a> {
        OnCekim::kur(TasarimErisimi::Odunc(t), analiz_tohumu)
    }

    fn kur(erisim: TasarimErisimi<'a>, analiz_tohumu: u64) -> OnCekim<'a> {
        let mut atananlar: Vec<u32> = erisim.tasarim().atanan.concat();
        atananlar.sort_unstable();
        OnCekim {
            cekici: KosulluCekici::kur(
                erisim,
                analiz_uretec(analiz_tohumu, AnalizAkisi::OnCekim, 0),
            ),
            durum: OnCekimDurumu {
                deneme: 0,
                kabul: 0,
                bitti: false,
            },
            atananlar,
            ozetler: Vec::new(),
        }
    }

    /// Paylaşılan tasarımla kurar (`Analiz` ön çekimi kendi içinde tutar); çekim `new` ile aynıdır.
    pub(crate) fn paylasilan(t: Arc<Tasarim>, analiz_tohumu: u64) -> OnCekim<'static> {
        OnCekim::kur(TasarimErisimi::Paylasilan(t), analiz_tohumu)
    }

    /// En çok `azami_deneme` deneme yapar; bitince durur ve sonra çekim yapmaz.
    pub fn step(&mut self, azami_deneme: u32) -> OnCekimDurumu {
        let mut kalan = azami_deneme;
        while kalan > 0 && !self.durum.bitti {
            kalan -= 1;
            self.durum.deneme += 1;
            if self.cekici.dene() {
                self.durum.kabul += 1;
                self.ozetler.push(atama_ozeti(
                    self.atananlar.iter().copied(),
                    self.cekici.deney_mi(),
                ));
            }
            self.durum.bitti =
                self.durum.kabul >= ON_CEKIM_KABUL || self.durum.deneme >= ON_CEKIM_DENEME;
        }
        self.durum
    }

    /// Şimdiye kadarki durum (çekim yapmaz).
    pub fn durum(&self) -> OnCekimDurumu {
        self.durum
    }

    /// Kabul edilen ön çekim atamalarının 64 bitlik özetleri, kabul sırasıyla.
    pub fn ozetler(&self) -> &[u64] {
        &self.ozetler
    }
}

/// Süre aralığı (saniye). Nokta tahminde `alt_sn = ust_sn = nokta_sn`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SureAraligi {
    pub alt_sn: f64,
    pub ust_sn: f64,
    /// 100'den az kabulde `None` (aralık Clopper–Pearson'dan).
    pub nokta_sn: Option<f64>,
}

/// Ön çekimden süre tahmini.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SureTahmini {
    /// Ön çekimdeki kabul oranı: kabul / deneme.
    pub kabul_orani: f64,
    /// Tek çekirdekte tahmin; raporda kalır.
    pub tek_cekirdek: SureAraligi,
    /// Tek çekirdek tahmininin işçi sayısına bölümü.
    pub paralel: SureAraligi,
    /// Paralel üst tahmin 600 sn'yi aşarsa `true`.
    pub onay_gerekir: bool,
}

/// Süre tahmini (spec Karar 5.5, §5.6; plan Görev 3). Deneme başına süre `gecen_sn / deneme`'dir
/// (ön çekim tek işçide yapılır); gereken deneme B / oran. 100 ve üstü kabulde nokta tahmin,
/// 100'den az kabulde oranın %95 Clopper–Pearson aralığından türeyen aralık verilir. Paralel
/// tahmin tek çekirdek tahmininin `isci`'ye bölümüdür; onay paralel üst tahmine göre verilir.
/// Kabul 0 ise `AnalizOnCekimKabulYok`; `isci` 0 ise ya da `gecen_sn` NaN veya negatifse
/// `IcHata`.
pub fn sure_tahmini(
    d: &OnCekimDurumu,
    gecen_sn: f64,
    isci: u32,
) -> Result<SureTahmini, AnalizHatasi> {
    if d.kabul == 0 {
        return Err(AnalizHatasi::AnalizOnCekimKabulYok { deneme: d.deneme });
    }
    if isci == 0 {
        return Err(AnalizHatasi::ic("sure_isci_yok", |t| {
            t.sure_isci_yok.to_string()
        }));
    }
    if gecen_sn.is_nan() || gecen_sn < 0.0 {
        return Err(AnalizHatasi::ic("sure_gecersiz", |t| {
            (t.sure_gecersiz)(gecen_sn)
        }));
    }
    let deneme = d.deneme as f64;
    let oran = d.kabul as f64 / deneme;
    let deneme_basina = gecen_sn / deneme;
    let b = f64::from(B);
    let tek_cekirdek = if d.kabul >= ON_CEKIM_KABUL {
        let n = deneme_basina * (b / oran);
        SureAraligi {
            alt_sn: n,
            ust_sn: n,
            nokta_sn: Some(n),
        }
    } else {
        let (alt_oran, ust_oran) = clopper_pearson(d.kabul, d.deneme);
        SureAraligi {
            alt_sn: deneme_basina * (b / ust_oran),
            ust_sn: deneme_basina * (b / alt_oran),
            nokta_sn: None,
        }
    };
    let w = f64::from(isci);
    let paralel = SureAraligi {
        alt_sn: tek_cekirdek.alt_sn / w,
        ust_sn: tek_cekirdek.ust_sn / w,
        nokta_sn: tek_cekirdek.nokta_sn.map(|n| n / w),
    };
    Ok(SureTahmini {
        kabul_orani: oran,
        tek_cekirdek,
        paralel,
        onay_gerekir: paralel.ust_sn > SURE_ONAY_SN,
    })
}
