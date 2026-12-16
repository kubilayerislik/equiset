//! APA tablo modelinin ve grafik değerlerinin kurulumu (tasarım §5.3, §6.3).
//!
//! Bütün sayılar `bicim` işlevleriyle yazılır. Boş hücre: satırın türü gereği değer
//! düşmeyen hücre; "—": değer düşmesi gerekirken tanımsız.

use super::bicim::{ApaBicimi, alfa_metni, p_degeri, p_degeri_alfa, sayi, yuzde};
use super::metinler::{
    DIPNOT_KAPALI_EN, DIPNOT_KAPALI_TR, KARAR_ANLAMLI_EN, KARAR_ANLAMLI_TR, KARAR_ANLAMSIZ_EN,
    KARAR_ANLAMSIZ_TR, KARAR_BASLIK_EN, KARAR_BASLIK_TR, NOT_EKSIK_EN, NOT_EKSIK_TR, NOT_KARAR_EN,
    NOT_KARAR_TR,
};
use super::{ApaSatiri, ApaTablosu, GrafikDegeri, Hucre, Parca};
use crate::balance::{Ozet, RaporSatiri, SatirTuru, TestSonucu, TestTuru};
use crate::config::{Alfa, Role};
use crate::encode::{DUZEY_DIGER, DUZEY_EKSIK};
use crate::kriter::Grup;
use crate::rerand::AllocationResult;
use crate::uyari::Uyari;

const TANIMSIZ: &str = "—";

/// Hücreyi parça parça kurar; aynı biçimli komşu parçalar birleşir, boş parça eklenmez.
#[derive(Default)]
struct Kurucu(Hucre);

impl Kurucu {
    fn ekle(mut self, metin: &str, italik: bool, ust_simge: bool) -> Self {
        if metin.is_empty() {
            return self;
        }
        match self.0.last_mut() {
            Some(p) if p.italik == italik && p.ust_simge == ust_simge => p.metin.push_str(metin),
            _ => self.0.push(Parca {
                metin: metin.to_string(),
                italik,
                ust_simge,
            }),
        }
        self
    }

    /// Düz metin (kullanıcı metni de; '*' yorumlanmaz).
    fn duz(self, metin: &str) -> Self {
        self.ekle(metin, false, false)
    }

    fn italik(self, metin: &str) -> Self {
        self.ekle(metin, true, false)
    }

    fn ust(self, metin: &str) -> Self {
        self.ekle(metin, false, true)
    }

    /// Sabit metin: '*' ile çevrili bölümler italiktir. Kullanıcı metni buraya verilmez.
    fn isaretli(mut self, metin: &str) -> Self {
        for (i, bolum) in metin.split('*').enumerate() {
            self = self.ekle(bolum, i % 2 == 1, false);
        }
        self
    }

    fn bitir(self) -> Hucre {
        self.0
    }
}

fn duz(metin: &str) -> Hucre {
    Kurucu::default().duz(metin).bitir()
}

/// Dile göre sabit metinler.
struct Dil {
    en: bool,
}

impl Dil {
    fn sec(&self, tr: &'static str, en: &'static str) -> &'static str {
        if self.en { en } else { tr }
    }

    /// Seçenek adı: çekirdeğin ayırdığı düzey adları (`DUZEY_EKSIK`, `DUZEY_DIGER`)
    /// İngilizcede çevrilir; kullanıcının düzey adları olduğu gibi kalır.
    fn duzey_adi<'a>(&self, ad: &'a str) -> &'a str {
        match ad {
            DUZEY_EKSIK if self.en => "Missing",
            DUZEY_DIGER if self.en => "Other",
            _ => ad,
        }
    }
}

fn tam(x: u32, b: ApaBicimi) -> String {
    sayi(Some(f64::from(x)), 0, b)
}

/// Grup hücresi: sayısalda "M (SD)", oranda "n (%)".
fn ozet_hucresi(o: &Ozet, b: ApaBicimi) -> Hucre {
    match o {
        Ozet::Sayisal { ortalama, ss, .. } => {
            duz(&format!("{} ({})", sayi(*ortalama, 2, b), sayi(*ss, 2, b)))
        }
        Ozet::Oran { sayi: k, oran, .. } => duz(&format!("{} ({})", tam(*k, b), yuzde(*oran, b))),
    }
}

fn ozet_n(o: &Ozet) -> u32 {
    match o {
        Ozet::Sayisal { n, .. } | Ozet::Oran { n, .. } => *n,
    }
}

/// Test hücresi; `n_toplam` ki-karenin *N*'si.
fn test_hucresi(t: Option<&TestSonucu>, n_toplam: u32, b: ApaBicimi, dil: &Dil) -> Hucre {
    let Some(t) = t else {
        return duz(TANIMSIZ);
    };
    let k = Kurucu::default();
    match (t.tur, t.istatistik, t.df) {
        (TestTuru::WelchT, Some(x), Some(df)) => k
            .italik("t")
            .duz(&format!(
                "({}) = {}",
                sayi(Some(df), 2, b),
                sayi(Some(x), 2, b)
            ))
            .bitir(),
        (TestTuru::KiKare, Some(x), Some(df)) => k
            .duz(&format!("χ²({}, ", sayi(Some(df), 0, b)))
            .italik("N")
            .duz(&format!(
                " = {}) = {}",
                tam(n_toplam, b),
                sayi(Some(x), 2, b)
            ))
            .bitir(),
        (TestTuru::FisherKesin, _, _) => duz(dil.sec("Fisher kesin testi", "Fisher's exact test")),
        (TestTuru::Permutasyon, _, Some(df)) => duz(&format!(
            "χ²({}), {}",
            sayi(Some(df), 0, b),
            dil.sec("permütasyon", "permutation")
        )),
        _ => duz(TANIMSIZ),
    }
}

/// *p* hücresi: Karar ile tutarlı yazım (`p_degeri_alfa`, §6.2).
fn p_hucresi(t: Option<&TestSonucu>, alfa: Alfa, b: ApaBicimi) -> Hucre {
    duz(&p_degeri_alfa(t.and_then(|t| t.p), alfa, b))
}

/// Karar hücresi (§6.2): ham *p* < α → anlamlı, aksi anlamlı değil; *p* tanımsızsa "—".
/// Yalnızca testli satırlarda çağrılır.
fn karar_hucresi(t: Option<&TestSonucu>, alfa: Alfa, dil: &Dil) -> Hucre {
    match t.and_then(|t| t.p).filter(|p| p.is_finite() && *p >= 0.0) {
        None => duz(TANIMSIZ),
        Some(p) if p < alfa.value() => duz(dil.sec(KARAR_ANLAMLI_TR, KARAR_ANLAMLI_EN)),
        Some(_) => duz(dil.sec(KARAR_ANLAMSIZ_TR, KARAR_ANLAMSIZ_EN)),
    }
}

/// SMD'nin ondalık sayısı (proje sahibinin kararı, 14 Aralık 2026).
const SMD_BASAMAK: u32 = 3;

fn smd_hucresi(s: &RaporSatiri, b: ApaBicimi) -> Hucre {
    duz(&sayi(s.smd, SMD_BASAMAK, b))
}

/// Tabaka değişkenlerinin adları ve tabakalamanın etkin/çökmüş durumu.
fn tabaka_durumu(r: &AllocationResult) -> (Vec<&str>, bool, bool) {
    let adlar: Vec<&str> = r
        .config
        .columns
        .iter()
        .filter(|c| r.config.kodlama_rolu(c) == Role::Stratum)
        .map(|c| c.header.as_str())
        .collect();
    let kapali = r.uyarilar.contains(&Uyari::TabakalamaKapali);
    let etkin = r.plan.etkin && !kapali;
    // `tabakalari_kur`: istenip etkin olmayan plan her zaman TABAKALAMA_KAPALI üretir.
    let cokmus = kapali;
    (adlar, etkin, cokmus)
}

/// Girdi sayfasında gruplara alınmayan kişi sayısı (Atama sayfasındaki "Atanmadı").
fn atanmayan_sayisi(r: &AllocationResult) -> usize {
    let grupta = r
        .atama
        .gruplar
        .iter()
        .filter(|g| matches!(g, Grup::Deney | Grup::Kontrol))
        .count();
    r.sayfa.rows.len().saturating_sub(grupta)
}

/// Dipnot türleri; harfleri ilk görünüş sırasıyla atanır (§7.4).
#[derive(Clone, Copy, PartialEq)]
enum Dipnot {
    Tabaka,
    Kapali,
}

const DIPNOT_HARFLERI: [&str; 2] = ["a", "b"];

/// Tabloda görünen dipnotlar, görünüş sırasıyla.
#[derive(Default)]
struct Dipnotlar(Vec<Dipnot>);

impl Dipnotlar {
    /// Dipnotun harfi; ilk görünüşte sıradaki harf atanır.
    fn harf(&mut self, d: Dipnot) -> &'static str {
        let i = match self.0.iter().position(|x| *x == d) {
            Some(i) => i,
            None => {
                self.0.push(d);
                self.0.len() - 1
            }
        };
        DIPNOT_HARFLERI[i]
    }
}

/// Rapor satırlarını değişken bloklarına böler: sayısal satır ve ardındaki gösterge satırı; aynı
/// değişkenin ardışık seçenek satırları.
fn bloklar(satirlar: &[RaporSatiri]) -> Vec<&[RaporSatiri]> {
    let mut v = Vec::new();
    let mut bas = 0;
    for i in 1..=satirlar.len() {
        let yeni = i == satirlar.len()
            || match satirlar[i].tur {
                SatirTuru::Sayisal => true,
                SatirTuru::Gosterge => false,
                SatirTuru::Duzey => {
                    let o = &satirlar[i - 1];
                    o.tur != SatirTuru::Duzey || o.degisken != satirlar[i].degisken
                }
            };
        if yeni {
            v.push(&satirlar[bas..i]);
            bas = i;
        }
    }
    v
}

/// Tablonun değişken blokları ve kapalı olup olmadıkları (§7.2 satır sırası). Dengelenen bloklar
/// kendi sıralarıyla kalır; kapalı bloklar (dosya sırasıyla gelir) sütunların `config.columns`
/// içindeki sırasına göre araya girer: bir kapalı blok, dosyada kendisinden sonra gelen ilk
/// dengelenen bloğun önüne yazılır.
fn tablo_bloklari(r: &AllocationResult) -> Vec<(&[RaporSatiri], bool)> {
    let sira = |blok: &[RaporSatiri]| {
        r.config
            .columns
            .iter()
            .position(|c| c.header == blok[0].degisken)
            .unwrap_or(usize::MAX)
    };
    let mut kapali = bloklar(&r.kapali_satirlar).into_iter().peekable();
    let mut v = Vec::new();
    for d in bloklar(&r.rapor.satirlar) {
        let s = sira(d);
        while let Some(k) = kapali.next_if(|k| sira(k) < s) {
            v.push((k, true));
        }
        v.push((d, false));
    }
    v.extend(kapali.map(|k| (k, true)));
    v
}

/// Denge raporundan ve kapalı bilgilerin satırlarından APA 7 tablosu; α `config.alfa`'dan.
pub fn apa_tablosu(r: &AllocationResult, bicim: ApaBicimi) -> ApaTablosu {
    let b = bicim;
    let dil = Dil {
        en: bicim == ApaBicimi::En,
    };
    let (deney, kontrol) = (
        r.config.group_labels.0.as_str(),
        r.config.group_labels.1.as_str(),
    );
    let (tabakalar, tabaka_etkin, tabaka_cokmus) = tabaka_durumu(r);

    let numara = duz(dil.sec("Tablo 1", "Table 1"));
    let baslik_metni = if dil.en {
        format!("Baseline Characteristics of the {deney} and {kontrol} Groups")
    } else {
        format!("{deney} ve {kontrol} Gruplarının Başlangıç Özellikleri")
    };
    let baslik = Kurucu::default().italik(&baslik_metni).bitir();
    let ust_baslik = [
        Vec::new(),
        duz(deney),
        duz(kontrol),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    ];
    let alfa = r.config.alfa;
    let n_hucresi = |n: u32| {
        Kurucu::default()
            .duz("(")
            .italik("n")
            .duz(&format!(" = {})", tam(n, b)))
            .bitir()
    };
    let alt_baslik = [
        duz(dil.sec("Değişken", "Variable")),
        n_hucresi(r.rapor.genel.n_t),
        n_hucresi(r.rapor.genel.n_c),
        duz("Test"),
        Kurucu::default()
            .duz(dil.sec(KARAR_BASLIK_TR, KARAR_BASLIK_EN))
            .duz(" (")
            .italik("α")
            .duz(&format!(" = {})", alfa_metni(alfa, b)))
            .bitir(),
        Kurucu::default().italik("p").bitir(),
        duz("SMD"),
    ];

    let mut satirlar = Vec::new();
    let mut fisher = false;
    let mut permutasyon: Option<u32> = None;
    let mut dipnot = Dipnotlar::default();
    // Tabloda eksik var mı: gösterge satırı ya da "Eksik" seçeneği (§7.3).
    let mut eksik_var = false;
    for (blok, kapali) in tablo_bloklari(r) {
        for (i, s) in blok.iter().enumerate() {
            match s.tur {
                SatirTuru::Sayisal => {
                    let mut ad = Kurucu::default().duz(&s.degisken);
                    if kapali {
                        ad = ad.ust(dipnot.harf(Dipnot::Kapali));
                    }
                    let t = s.test.as_ref();
                    satirlar.push(ApaSatiri {
                        girinti: false,
                        hucreler: [
                            ad.isaretli(", *M* (*SD*)").bitir(),
                            ozet_hucresi(&s.deney, b),
                            ozet_hucresi(&s.kontrol, b),
                            test_hucresi(t, 0, b, &dil),
                            karar_hucresi(t, alfa, &dil),
                            p_hucresi(t, alfa, b),
                            smd_hucresi(s, b),
                        ],
                    });
                }
                SatirTuru::Gosterge => {
                    eksik_var = true;
                    let ad = Kurucu::default()
                        .duz(dil.sec("Eksik", "Missing"))
                        .isaretli(", *n* (%)")
                        .bitir();
                    satirlar.push(ApaSatiri {
                        girinti: true,
                        hucreler: [
                            ad,
                            ozet_hucresi(&s.deney, b),
                            ozet_hucresi(&s.kontrol, b),
                            Vec::new(),
                            Vec::new(),
                            Vec::new(),
                            smd_hucresi(s, b),
                        ],
                    });
                }
                SatirTuru::Duzey => {
                    if s.duzey.as_deref() == Some(DUZEY_EKSIK) {
                        eksik_var = true;
                    }
                    // Blok tek değişkenin seçenekleridir; test ilk seçenek satırındadır.
                    if i == 0 {
                        let mut ad = Kurucu::default().duz(&s.degisken);
                        if tabaka_etkin && tabakalar.contains(&s.degisken.as_str()) {
                            ad = ad.ust(dipnot.harf(Dipnot::Tabaka));
                        }
                        if kapali {
                            ad = ad.ust(dipnot.harf(Dipnot::Kapali));
                        }
                        let t = s.test.as_ref();
                        match t.map(|t| t.tur) {
                            Some(TestTuru::FisherKesin) => fisher = true,
                            Some(TestTuru::Permutasyon) => {
                                permutasyon = permutasyon.or(t.and_then(|t| t.permutasyon));
                            }
                            _ => {}
                        }
                        let n_toplam = ozet_n(&s.deney) + ozet_n(&s.kontrol);
                        satirlar.push(ApaSatiri {
                            girinti: false,
                            hucreler: [
                                ad.bitir(),
                                Vec::new(),
                                Vec::new(),
                                test_hucresi(t, n_toplam, b, &dil),
                                karar_hucresi(t, alfa, &dil),
                                p_hucresi(t, alfa, b),
                                Vec::new(),
                            ],
                        });
                    }
                    let ad = Kurucu::default()
                        .duz(dil.duzey_adi(s.duzey.as_deref().unwrap_or("")))
                        .isaretli(", *n* (%)")
                        .bitir();
                    satirlar.push(ApaSatiri {
                        girinti: true,
                        hucreler: [
                            ad,
                            ozet_hucresi(&s.deney, b),
                            ozet_hucresi(&s.kontrol, b),
                            Vec::new(),
                            Vec::new(),
                            Vec::new(),
                            smd_hucresi(s, b),
                        ],
                    });
                }
            }
        }
    }

    // Not.
    let mut not = Kurucu::default().italik(dil.sec("Not.", "Note.")).duz(" ");
    not = not
        .duz(dil.sec(
            "SMD = standartlaştırılmış ortalama farkı (",
            "SMD = standardized mean difference (",
        ))
        .duz(&format!("{deney} \u{2212} {kontrol})."));
    not = if dil.en {
        not.duz(&format!(
            " SMD > 0 indicates higher values in the {deney} group."
        ))
    } else {
        not.duz(&format!(" SMD > 0: {deney} grubunda daha yüksek."))
    };
    not = not.isaretli(dil.sec(
        " Sürekli değişkenler Welch *t* testiyle, kategorik değişkenler ki-kare testiyle karşılaştırılmıştır.",
        " Continuous variables were compared with Welch's *t* test and categorical variables with the chi-square test.",
    ));
    if fisher {
        not = not.isaretli(dil.sec(
            " Beklenen frekansı 5'in altında hücre bulunan 2 × 2 tablolarda Fisher kesin testi kullanılmıştır.",
            " Fisher's exact test was used for 2 × 2 tables with expected cell frequencies below 5.",
        ));
    }
    if let Some(sayi_b) = permutasyon {
        let bm = tam(sayi_b, b);
        not = if dil.en {
            not.isaretli(&format!(
                " For larger tables, *p* values were computed with {bm} permutations."
            ))
        } else {
            not.isaretli(&format!(
                " Büyük tablolarda *p* değeri {bm} permütasyonla hesaplanmıştır."
            ))
        };
    }
    not = not.isaretli(dil.sec(
        " Gruplar yeniden rastgeleleme ile oluşturulduğundan *p* değerleri betimleyicidir; denge için SMD'ye bakılmalıdır.",
        " Because groups were formed by rerandomization, *p* values are descriptive; balance should be judged by SMD.",
    ));
    // Karar açıklaması (yer tutucu, §7.5) ve eksik cümlesi (yer tutucu, §7.3).
    not = not.duz(" ").isaretli(dil.sec(NOT_KARAR_TR, NOT_KARAR_EN));
    if eksik_var {
        not = not.duz(" ").duz(dil.sec(NOT_EKSIK_TR, NOT_EKSIK_EN));
    }
    if tabaka_cokmus {
        not = not.duz(dil.sec(
            " Birebir eşit dağıtım yapılamadı.",
            " Exact equal allocation was not possible.",
        ));
    }
    let k = atanmayan_sayisi(r);
    if k > 0 {
        let km = sayi(Some(k as f64), 0, b);
        not = if dil.en {
            not.isaretli(&format!(
                " Participants not assigned to a group (*n* = {km}) are not included in the table."
            ))
        } else {
            not.duz(&format!(
                " Gruplara alınmayan {km} kişi tabloya dahil değildir."
            ))
        };
    }

    // Dipnotlar harf sırasıyla (ilk görünüş sırası).
    let dipnotlar = dipnot
        .0
        .iter()
        .zip(DIPNOT_HARFLERI)
        .map(|(d, harf)| {
            let k = Kurucu::default().ust(harf).duz(" ");
            match d {
                Dipnot::Tabaka => k.duz(dil.sec(
                    "Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir).",
                    "These variables were used for stratification; within each stratum, participants were allocated in proportion to group sizes (allowing a difference of at most one participant due to rounding).",
                )),
                Dipnot::Kapali => k.duz(dil.sec(DIPNOT_KAPALI_TR, DIPNOT_KAPALI_EN)),
            }
            .bitir()
        })
        .collect();

    ApaTablosu {
        numara,
        baslik,
        ust_baslik,
        alt_baslik,
        satirlar,
        not: not.bitir(),
        dipnotlar,
    }
}

/// Grafik değeri: oranda "%42,0", sayısalda ortalama; tanımsız "—".
fn grafik_degeri(o: &Ozet) -> String {
    let b = ApaBicimi::TrVirgul;
    match o {
        Ozet::Sayisal { ortalama, .. } => sayi(*ortalama, 2, b),
        Ozet::Oran { oran: Some(x), .. } if x.is_finite() => format!("%{}", yuzde(Some(*x), b)),
        Ozet::Oran { .. } => TANIMSIZ.to_string(),
    }
}

/// Ayrıntılı tablonun grup hücresi: sayısalda "ortalama (SS)", oranda "%42,0";
/// ortalama ya da oran tanımsızsa "—".
fn ayrinti_degeri(o: &Ozet) -> String {
    let b = ApaBicimi::TrVirgul;
    match o {
        Ozet::Sayisal {
            ortalama: Some(m),
            ss,
            ..
        } if m.is_finite() => format!("{} ({})", sayi(Some(*m), 2, b), sayi(*ss, 2, b)),
        Ozet::Sayisal { .. } => TANIMSIZ.to_string(),
        Ozet::Oran { .. } => grafik_degeri(o),
    }
}

/// Denge raporunun her satırı için ekran değerleri (aynı uzunluk ve sıra; Türkçe
/// virgüllü biçim): grafiğin değer sütunları ve ayrıntılı tablonun hücreleri.
pub fn grafik_degerleri(r: &AllocationResult) -> Vec<GrafikDegeri> {
    let b = ApaBicimi::TrVirgul;
    r.rapor
        .satirlar
        .iter()
        .map(|s| GrafikDegeri {
            fark: sayi(s.smd, SMD_BASAMAK, b),
            kontrol: grafik_degeri(&s.kontrol),
            deney: grafik_degeri(&s.deney),
            p: p_degeri(s.test.as_ref().and_then(|t| t.p), b),
            deney_ozet: ayrinti_degeri(&s.deney),
            kontrol_ozet: ayrinti_degeri(&s.kontrol),
        })
        .collect()
}
