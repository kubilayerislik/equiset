//! Karar 3: yeniden rastgeleleme (tasarım §5.6). Tabaka içi kısmi Fisher–Yates çekimleri,
//! M ≤ a kabulü, adım adım ilerleme.
//!
//! Çekim akışı 0'dır. d toplamları konum sırasıyla (karıştırılmış dizinin sırası) yapılır.

use rand_chacha::ChaCha20Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::balance::{
    BalanceReport, RaporSatiri, betimleyicileri_temizle, denge_raporu, kapali_raporu,
    satirlari_temizle,
};
use crate::config::{Alfa, AllocationConfig, Role};
use crate::encode::matrix::kullanilan_sutun;
use crate::encode::{EncodedColumn, EncodedMatrix, encode_surumle};
use crate::error::CoreError;
use crate::io::{ParsedSheet, parse_sheet};
use crate::kriter::{Grup, Kriter, KriterOzeti};
use crate::ozet::{VeriOzetleri, girdi_ozeti, veri_ozetleri};
use crate::rng::{Akis, aralikli, uretec};
use crate::sonlu::sonlu_denetle_yapili;
use crate::strata::{StrataPlan, tabakalari_kur};
use crate::uyari::Uyari;

/// Azami çekim sayısı.
pub const AZAMI_CEKIM: u64 = 1_000_000;

/// `step` sonrası ilerleme.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Progress {
    /// Şimdiye dek yapılan çekim sayısı.
    pub draws: u64,
    /// Şimdiye dek görülen en küçük M; çekim yapılmadıysa `None`.
    pub best_m: Option<f64>,
    pub accepted: bool,
}

/// Kabul edilen atama.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Allocation {
    /// `EncodedMatrix::persons` sırasıyla.
    pub gruplar: Vec<Grup>,
    /// Kabul edilen çekimin sırası (1'den başlar).
    pub cekim: u64,
    pub m: f64,
}

/// Tamamlanmış atama ve onu üreten her şey.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllocationResult {
    pub config: AllocationConfig,
    pub kodlama: EncodedMatrix,
    pub plan: StrataPlan,
    pub kriter: KriterOzeti,
    pub atama: Allocation,
    pub uyarilar: Vec<Uyari>,
    /// Ayrıştırılmış girdi sayfası.
    pub sayfa: ParsedSheet,
    /// Girdi dosyası baytlarının SHA-256'sı (hex, küçük harf).
    pub girdi_sha256: String,
    pub veri_ozetleri: VeriOzetleri,
    /// Denge raporu (yalnızca Deney ve Kontrol; yalnızca dengelenen bilgiler).
    pub rapor: BalanceReport,
    /// APA tablosuna dengelenmeden giren (kapalı) bilgilerin satırları, sütunların dosya
    /// sırasıyla; satır biçimi `rapor.satirlar` ile aynı. Denge raporu sayfasına ve grafiğe girmez.
    pub kapali_satirlar: Vec<RaporSatiri>,
}

/// `config.alfa`'sı `alfa` olan kopya (tasarım §6.1). α yalnızca APA tablolarını değiştirir;
/// atama, denge raporu ve kapalı satırlar aynı kalır, yeniden hesaplanmaz.
pub fn alfa_ile(r: &AllocationResult, alfa: Alfa) -> AllocationResult {
    let mut k = r.clone();
    k.config.alfa = alfa;
    k
}

/// `ParsedSheet.warnings`'i sonuç dosyası için hazırlar: kullanılan sütunlara (ve sütunsuz
/// olanlara) ait uyarılar kendi sıralarıyla tam kalır; kullanılmayan sütunlara ait olanlar
/// listenin sonunda tek bir `KullanilmayanSutunUyarilari` satırında sayılır (hiç yoksa eklenmez).
///
/// Kullanılan sütun (`kullanilan_sutun`, veri özetleriyle aynı kural): kimlik + APA tablosuna
/// giren her sütun, dengelenen ya da kapalı. Ondalık ayırıcısı belirsiz/çelişkili olduğu için
/// atlanan kapalı sayı sütunu APA'ya girmez, kullanılmayan sayılır.
///
/// Sütun atfı kuralı (yalnızca `parse_sheet`'in gerçekten ürettiği uyarılar):
/// - `HataliHucre { sutun }`: başlık metniyle eşlenir (başlıklar `parse_sheet`'te benzersizdir).
/// - `YinelenenBaslik { yeni_ad }`: sütunun son başlığı `yeni_ad`'dır.
/// - `HataliBaslik { sutun }`: 1 tabanlı mutlak Excel sütun numarasıdır; tablonun başlangıç
///   sütunu `ParsedSheet`'te tutulmadığından sütun, adından (`Sütun <harf>` = `yeni_ad`) bulunur.
///   `yeni_ad` ya hiçbir başlıkla eşleşmezse ya da bir `YinelenenBaslik` ile çakışıp belirsizleşirse
///   sütun tanımlanamaz sayılır ve uyarı tam yazılır (yanlış sütuna atfetmektense).
/// - `BirlesikHucre`, `BosSatir`: sütunu yoktur, her zaman tam yazılır.
///
/// Config'te yer almayan başlık "kullanılan" sayılır (tam yazılır).
fn okuma_uyarilari(
    sayfa: &ParsedSheet,
    config: &AllocationConfig,
) -> Result<Vec<Uyari>, CoreError> {
    let mut kullanilmayanlar: BTreeSet<&str> = BTreeSet::new();
    for (ci, c) in config.columns.iter().enumerate() {
        if kullanilan_sutun(sayfa, config, c, ci)?.is_none() {
            kullanilmayanlar.insert(c.header.as_str());
        }
    }
    let kullanilmayan = |ad: &str| kullanilmayanlar.contains(ad);
    let mut cikti = Vec::new();
    let mut ozet_sayisi = 0u32;
    let mut ozet_sutunlar: BTreeSet<String> = BTreeSet::new();
    for u in &sayfa.warnings {
        let sutun: Option<&str> = match u {
            Uyari::HataliHucre { sutun, .. } => Some(sutun),
            Uyari::YinelenenBaslik { yeni_ad, .. } => Some(yeni_ad),
            Uyari::HataliBaslik { yeni_ad, .. } => {
                let belirsiz = sayfa.warnings.iter().any(
                    |w| matches!(w, Uyari::YinelenenBaslik { baslik, .. } if baslik == yeni_ad),
                );
                (!belirsiz && sayfa.headers.iter().any(|h| h == yeni_ad)).then_some(yeni_ad)
            }
            _ => None,
        };
        match sutun {
            Some(ad) if kullanilmayan(ad) => {
                ozet_sayisi += 1;
                ozet_sutunlar.insert(ad.to_string());
            }
            _ => cikti.push(u.clone()),
        }
    }
    if ozet_sayisi > 0 {
        cikti.push(Uyari::KullanilmayanSutunUyarilari {
            uyari_sayisi: ozet_sayisi,
            sutun_sayisi: ozet_sutunlar.len() as u32,
        });
    }
    Ok(cikti)
}

/// Adım adım çalışan atayıcı.
pub struct Allocator {
    config: AllocationConfig,
    /// `data` alanı boşaltılmıştır; matris `kriter` içinde durur ve `finish`'te geri konur.
    kodlama: EncodedMatrix,
    plan: StrataPlan,
    kriter: Kriter,
    ozet: KriterOzeti,
    uyarilar: Vec<Uyari>,
    sayfa: ParsedSheet,
    girdi_sha256: String,
    veri_ozetleri: VeriOzetleri,
    rng: ChaCha20Rng,
    /// Tabaka sırasıyla üye dizileri; çekimler arasında karıştırılmış hâliyle sürer.
    diziler: Vec<Vec<u32>>,
    esik: Option<f64>,
    cekim: u64,
    en_iyi_m: f64,
    atama: Option<Allocation>,
    tampon: MTamponu,
    /// Düzey anahtarlarının kuralı (`level_key_surumle`); kapalı bilgiler de bununla okunur.
    bicim_surumu: u32,
}

/// [`m_hesapla`]'nın çekimler arasında yeniden kullanılan ara toplamları (her biri k uzunlukta).
#[derive(Debug, Clone)]
pub(crate) struct MTamponu {
    d: Vec<f64>,
    st: Vec<f64>,
    sc: Vec<f64>,
}

impl MTamponu {
    pub(crate) fn new(k: usize) -> MTamponu {
        MTamponu {
            d: vec![0.0; k],
            st: vec![0.0; k],
            sc: vec![0.0; k],
        }
    }
}

/// Karıştırılmış tabaka dizilerinden M = ‖W d‖². Her tabakada dizinin ilk n_t konumu Deney,
/// sonraki n_c konumu Kontrol'dür. d toplamları tabaka sırasıyla ve konum sırasıyla yapılır;
/// r = 0 ise 0 döner. `cekim_yap` ve analiz (Görev 2–3) aynı işlevi, aynı toplama sırasıyla
/// kullanır.
pub(crate) fn m_hesapla(
    kriter: &Kriter,
    plan: &StrataPlan,
    diziler: &[Vec<u32>],
    tampon: &mut MTamponu,
) -> f64 {
    let (w, r) = kriter.beyazlatma();
    if r == 0 {
        return 0.0;
    }
    let k = tampon.d.len();
    let w_s = kriter.w_s();
    let veri = kriter.veri();
    let MTamponu { d, st, sc } = tampon;
    d.iter_mut().for_each(|x| *x = 0.0);
    for (s, dizi) in diziler.iter().enumerate() {
        let t = &plan.tabakalar[s];
        let (nt, nc) = (t.n_t as usize, t.n_c as usize);
        st.iter_mut().for_each(|x| *x = 0.0);
        sc.iter_mut().for_each(|x| *x = 0.0);
        for (konum, &p) in dizi.iter().take(nt + nc).enumerate() {
            let p = p as usize;
            let hedef = if konum < nt { &mut *st } else { &mut *sc };
            for j in 0..k {
                hedef[j] += veri[p * k + j];
            }
        }
        let (nt_f, nc_f) = (f64::from(t.n_t), f64::from(t.n_c));
        for j in 0..k {
            d[j] += w_s[s] * (st[j] / nt_f - sc[j] / nc_f);
        }
    }
    let mut toplam = 0.0;
    for i in 0..r {
        let mut z = 0.0;
        for j in 0..k {
            z += w[i * k + j] * d[j];
        }
        toplam += z * z;
    }
    toplam
}

impl Allocator {
    /// Dosyayı okur, kodlar, tabakaları ve ölçütü kurar; bugünkü biçim sürümünün
    /// (`BICIM_SURUMU`) kuralıyla. Yeni atamalar bunu kullanır.
    /// Yapılandırma denetimleri dosya okunmadan önce, hücre uzunluğu denetimi ayrıştırmada
    /// (kodlamadan önce) yapılır.
    pub fn new(bytes: &[u8], config: AllocationConfig) -> Result<Allocator, CoreError> {
        Allocator::surumle(bytes, config, crate::io::sonuc::BICIM_SURUMU)
    }

    /// `new`, verilen `bicim_surumu`'nun kuralıyla (`encode_surumle`). Eski sürüm bir sonuç
    /// dosyasının atamasını yeniden üretmek için dosyadaki yapılandırma ve dosyanın
    /// `bicim_surumu`'su verilir (spec §4.3, genel ilke: atamayı etkileyen hiçbir değişiklik
    /// eski sürüm dosyalarının yeniden üretimini değiştiremez).
    pub fn surumle(
        bytes: &[u8],
        config: AllocationConfig,
        bicim_surumu: u32,
    ) -> Result<Allocator, CoreError> {
        config.dogrula_surumle(bicim_surumu)?;
        let sayfa = parse_sheet(bytes, &config.sheet, config.header_row)?;
        Allocator::sayfadan_surumle(sayfa, config, girdi_ozeti(bytes), bicim_surumu)
    }

    /// Ayrıştırılmış sayfadan kurar: kodlar, tabakaları ve ölçütü kurar; bugünkü biçim
    /// sürümünün (`BICIM_SURUMU`) kuralıyla. `girdi_sha256`: girdi dosyası baytlarının
    /// SHA-256'sı (sonuca aynen geçer). Analiz, sonuç dosyasının Atama sayfasından okunan
    /// sayfayla çağırır.
    pub fn sayfadan(
        sayfa: ParsedSheet,
        config: AllocationConfig,
        girdi_sha256: String,
    ) -> Result<Allocator, CoreError> {
        Allocator::sayfadan_surumle(sayfa, config, girdi_sha256, crate::io::sonuc::BICIM_SURUMU)
    }

    /// `sayfadan`, verilen `bicim_surumu`'nun kuralıyla (`encode_surumle`). `surumle` parse'tan
    /// sonra bunu çağırır.
    fn sayfadan_surumle(
        sayfa: ParsedSheet,
        config: AllocationConfig,
        girdi_sha256: String,
        bicim_surumu: u32,
    ) -> Result<Allocator, CoreError> {
        config.dogrula_surumle(bicim_surumu)?;
        let (mut kodlama, mut uyarilar) = encode_surumle(&sayfa, &config, bicim_surumu)?;
        let veri_ozetleri = veri_ozetleri(&sayfa, &config)?;
        let (plan, u2) = tabakalari_kur(&kodlama, config.n_t, config.n_c, config.seed)?;
        uyarilar.extend(u2);
        let veri = std::mem::take(&mut kodlama.data);
        let maske: Vec<bool> = kodlama
            .columns
            .iter()
            .map(|c| {
                let kaynak = match c {
                    EncodedColumn::Numeric { source }
                    | EncodedColumn::MissingIndicator { source }
                    | EncodedColumn::Dummy { source, .. } => *source,
                };
                kodlama
                    .variables
                    .iter()
                    .any(|v| v.source == kaynak && v.role == Role::Stratum)
            })
            .collect();
        let (kriter, ozet, u3) =
            Kriter::kur(veri, kodlama.k as usize, &plan, config.p_a.value(), &maske)?;
        uyarilar.extend(u3);
        // Ulaşılamayan eşik (spec §5): çekilişten önce; rastgele sayı çekmez.
        crate::esik::esik_denetle(&kodlama, &plan, &kriter)?;
        let k = kodlama.k as usize;
        let diziler = plan.tabakalar.iter().map(|t| t.uyeler.clone()).collect();
        let rng = uretec(config.seed, Akis::Cekim);
        Ok(Allocator {
            esik: ozet.a,
            config,
            kodlama,
            plan,
            kriter,
            ozet,
            uyarilar,
            sayfa,
            girdi_sha256,
            veri_ozetleri,
            rng,
            diziler,
            cekim: 0,
            en_iyi_m: f64::INFINITY,
            atama: None,
            tampon: MTamponu::new(k),
            bicim_surumu,
        })
    }

    /// Ölçüt özeti (k, r, a, p_a ...); atama bitmeden de okunabilir.
    pub fn kriter(&self) -> &KriterOzeti {
        &self.ozet
    }

    /// Kurulum uyarıları (kodlama, tabakalama, ölçüt sırasıyla).
    pub fn uyarilar(&self) -> &[Uyari] {
        &self.uyarilar
    }

    /// En çok `max_draws` çekim yapar; kabul gelince durur. Kabul sonrası çekim yapmaz.
    pub fn step(&mut self, max_draws: u32) -> Result<Progress, CoreError> {
        let mut kalan = max_draws;
        while kalan > 0 && self.atama.is_none() {
            if self.cekim >= AZAMI_CEKIM {
                return Err(CoreError::AzamiCekimAsildi {
                    cekim: AZAMI_CEKIM,
                    r: self.ozet.r,
                    k: self.ozet.k,
                    n: self.kodlama.persons.len() as u32,
                });
            }
            kalan -= 1;
            self.cekim += 1;
            let m = self.cekim_yap();
            if m < self.en_iyi_m {
                self.en_iyi_m = m;
            }
            let kabul = match self.esik {
                None => true,
                Some(a) => m <= a,
            };
            if kabul {
                self.atama = Some(Allocation {
                    gruplar: self.gruplari_cikar(),
                    cekim: self.cekim,
                    m,
                });
            }
        }
        Ok(Progress {
            draws: self.cekim,
            best_m: (self.cekim > 0).then_some(self.en_iyi_m),
            accepted: self.atama.is_some(),
        })
    }

    /// Kabul edilen atamayı ve girdilerini döner; kabul yoksa `KabulYok`.
    pub fn finish(self) -> Result<AllocationResult, CoreError> {
        let atama = self.atama.ok_or(CoreError::KabulYok)?;
        let mut kodlama = self.kodlama;
        kodlama.data = self.kriter.into_veri();
        let mut sonuc = AllocationResult {
            config: self.config,
            kodlama,
            plan: self.plan,
            kriter: self.ozet,
            atama,
            uyarilar: self.uyarilar,
            sayfa: self.sayfa,
            girdi_sha256: self.girdi_sha256,
            veri_ozetleri: self.veri_ozetleri,
            rapor: BalanceReport::bos(),
            kapali_satirlar: Vec::new(),
        };
        // Karar 3: okuma uyarıları (kullanılmayan sütunlarınki özetlenmiş) kodlama/atama
        // uyarılarından önce gelir; sonuç dosyası atamanın denetim kaydıdır.
        let mut tum = okuma_uyarilari(&sonuc.sayfa, &sonuc.config)?;
        tum.append(&mut sonuc.uyarilar);
        sonuc.uyarilar = tum;
        // Dengelenenler `Akis::Permutasyon`'dan, her kapalı sütun kendi akışından çeker (§7.2).
        sonuc.rapor = denge_raporu(&sonuc)?;
        betimleyicileri_temizle(&mut sonuc.rapor, &mut sonuc.uyarilar)?;
        let (mut kapali, kapali_uyarilari) = kapali_raporu(&sonuc, self.bicim_surumu)?;
        sonuc.uyarilar.extend(kapali_uyarilari);
        satirlari_temizle(&mut kapali, &mut sonuc.uyarilar)?;
        sonuc.kapali_satirlar = kapali;
        // Kritik değerler (M, a, ölçüt özeti, atama, genel satır) sonlu olmak zorundadır.
        let adli = |ad: &'static str| {
            move |e: crate::sonlu::Hata| {
                CoreError::IcHata(e.ayrinti("sonlu_degil_adli", |m, ileti| {
                    (m.ayrinti.sonlu_degil_adli)(ad, ileti)
                }))
            }
        };
        sonlu_denetle_yapili(&sonuc.kriter).map_err(adli("kriter"))?;
        sonlu_denetle_yapili(&sonuc.atama).map_err(adli("atama"))?;
        sonlu_denetle_yapili(&sonuc.rapor.genel).map_err(adli("rapor.genel"))?;
        Ok(sonuc)
    }

    /// Bir çekim yapar (dizileri bir önceki çekimin sırasından sürdürür) ve M'yi döner.
    fn cekim_yap(&mut self) -> f64 {
        for (dizi, t) in self.diziler.iter_mut().zip(&self.plan.tabakalar) {
            let (nt, nc) = (t.n_t as usize, t.n_c as usize);
            let n_s = dizi.len();
            for i in 0..nt + nc {
                let j = i + aralikli(&mut self.rng, (n_s - i) as u64) as usize;
                dizi.swap(i, j);
            }
        }
        m_hesapla(&self.kriter, &self.plan, &self.diziler, &mut self.tampon)
    }

    /// Ölçüt (crate içi): analiz, atamanın V'sini ve kabul eşiğini yeniden kullanır.
    pub(crate) fn kriter_ic(&self) -> &Kriter {
        &self.kriter
    }

    /// Dizilerin güncel sırasından grup etiketlerini (persons sırasıyla) çıkarır.
    fn gruplari_cikar(&self) -> Vec<Grup> {
        let mut g = vec![Grup::Atanmadi; self.kodlama.persons.len()];
        for (dizi, t) in self.diziler.iter().zip(&self.plan.tabakalar) {
            let (nt, nc) = (t.n_t as usize, t.n_c as usize);
            for (konum, &p) in dizi.iter().take(nt + nc).enumerate() {
                g[p as usize] = if konum < nt {
                    Grup::Deney
                } else {
                    Grup::Kontrol
                };
            }
        }
        g
    }

    /// Yalnızca testler: bir çekim yapar, M'yi döner; kabul denetlemez, sayaçlara dokunmaz.
    #[cfg(feature = "test-helpers")]
    pub fn cekim_m(&mut self) -> f64 {
        self.cekim_yap()
    }

    /// Yalnızca testler: son çekimin bölünmesi (persons sırasıyla), kabulden bağımsız.
    #[cfg(feature = "test-helpers")]
    pub fn cekim_gruplari(&self) -> Vec<Grup> {
        self.gruplari_cikar()
    }

    /// Yalnızca testler: kabul eşiğini değiştirir.
    #[cfg(feature = "test-helpers")]
    pub fn esik_ile(mut self, a: Option<f64>) -> Self {
        self.esik = a;
        self
    }
}
