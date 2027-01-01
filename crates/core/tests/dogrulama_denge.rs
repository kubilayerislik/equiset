//! Denge raporu istatistiklerinin R ile doğrulaması (R gerektirmez): `validation/beklenen/denge.json`.
//! Senaryolar `tests/senaryolar` içinde sabit tohumdan kurulur; R betiği (`validation/denge.R`) aynı
//! kişilerin ham değerlerini (`girdiler/<ad>-ham.csv`) bağımsız olarak hesaplar.

mod senaryolar;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::OnceLock;

use equiset_core::{Dil, Duzey, Ozet, PERMUTASYON_SAYISI, RaporSatiri, SatirTuru, TestTuru};
use serde_json::Value;
use sha2::{Digest, Sha256};

const ESKI: &str =
    "validation/ altındaki beklenen değerler eski: README.md'deki adımlarla yeniden üretin";

fn kok() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation")
}

fn json_oku() -> Value {
    let metin = std::fs::read_to_string(kok().join("beklenen/denge.json"))
        .unwrap_or_else(|e| panic!("denge.json okunamadı ({e}); {ESKI}"));
    serde_json::from_str(&metin).unwrap()
}

fn sha256_hex(bayt: &[u8]) -> String {
    Sha256::digest(bayt)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn senaryolar() -> &'static Vec<senaryolar::Sen> {
    static S: OnceLock<Vec<senaryolar::Sen>> = OnceLock::new();
    S.get_or_init(senaryolar::tumu)
}

fn degerler() -> BTreeMap<String, f64> {
    json_oku()["degerler"]
        .as_object()
        .expect("degerler nesnesi yok")
        .iter()
        .map(|(a, v)| (a.clone(), v.as_f64().expect("sayı bekleniyordu")))
        .collect()
}

fn yakin(x: f64, y: f64, tol: f64) -> bool {
    (x - y).abs() <= tol * y.abs()
}

/// İstatistikler: |Δ| ≤ 1e-9·max(|y|, 1e-6).
fn istatistik_yakin(x: f64, y: f64) -> bool {
    (x - y).abs() <= 1e-9 * y.abs().max(1e-6)
}

fn olasilik_yakin(x: f64, y: f64) -> bool {
    if y < 1e-12 {
        x < 1e-12
    } else {
        yakin(x, y, 1e-9)
    }
}

/// Permütasyon p'si için Monte Carlo payı.
fn permutasyon_yakin(x: f64, y: f64) -> bool {
    (x - y).abs() <= 4.0 * (y * (1.0 - y) / f64::from(PERMUTASYON_SAYISI)).sqrt() + 1e-4
}

fn goreli(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        x.abs()
    } else {
        (x - y).abs() / y.abs()
    }
}

struct Denetci {
    d: BTreeMap<String, f64>,
    onek: String,
    kullanilan: RefCell<BTreeSet<String>>,
    hatalar: RefCell<Vec<String>>,
    en_buyuk: RefCell<BTreeMap<&'static str, (f64, String)>>,
}

impl Denetci {
    fn al(&self, anahtar: &str) -> Option<f64> {
        let tam = format!("{}|{anahtar}", self.onek);
        let v = self.d.get(&tam).copied();
        if v.is_some() {
            self.kullanilan.borrow_mut().insert(tam);
        }
        v
    }

    fn hata(&self, anahtar: &str, m: String) {
        self.hatalar
            .borrow_mut()
            .push(format!("{}|{anahtar}: {m}", self.onek));
    }

    /// Rust değeri `x` (yoksa `None`) ile R değerini karşılaştırır. `tur`: istatistik/olasilik/df/perm/tam.
    fn kontrol(&self, anahtar: &str, x: Option<f64>, tur: &'static str) {
        let y = self.al(anahtar);
        match (x, y) {
            (None, None) => {}
            (Some(x), Some(y)) => {
                let tamam = match tur {
                    "tam" => x == y,
                    "df" => yakin(x, y, 1e-9),
                    "olasilik" => olasilik_yakin(x, y),
                    "perm" => permutasyon_yakin(x, y),
                    _ => istatistik_yakin(x, y),
                };
                if !(tur == "olasilik" && y < 1e-12) {
                    let g = if tur == "istatistik" {
                        (x - y).abs() / y.abs().max(1e-6)
                    } else if tur == "perm" {
                        (x - y).abs()
                    } else {
                        goreli(x, y)
                    };
                    let mut e = self.en_buyuk.borrow_mut();
                    let g_eski = e.entry(tur).or_insert((0.0, String::new()));
                    if g > g_eski.0 {
                        *g_eski = (g, format!("{}|{anahtar}", self.onek));
                    }
                }
                if !tamam {
                    self.hata(anahtar, format!("rust {x:.17e} R {y:.17e} ({tur})"));
                }
            }
            (x, y) => self.hata(anahtar, format!("varlık farkı: rust {x:?} R {y:?}")),
        }
    }

    fn satir(&self, r: &RaporSatiri) {
        // R anahtarları v0.3.1'in Türkçe adlarıdır ("Eksik: <başlık>", "Eksik" düzeyi).
        let duzey = r.duzey.as_ref().map(|d| d.goster(Dil::Tr));
        let taban = format!(
            "{}|{}",
            r.gorunen_ad(Dil::Tr),
            duzey.as_deref().unwrap_or("-")
        );
        let k = |alan: &str| format!("{taban}|{alan}");
        let u = |v: u32| Some(f64::from(v));
        match (&r.deney, &r.kontrol) {
            (
                Ozet::Sayisal {
                    n: nt,
                    ortalama: ot,
                    ss: st,
                },
                Ozet::Sayisal {
                    n: nc,
                    ortalama: oc,
                    ss: sc,
                },
            ) => {
                self.kontrol(&k("n_t"), u(*nt), "tam");
                self.kontrol(&k("n_c"), u(*nc), "tam");
                self.kontrol(&k("ort_t"), *ot, "istatistik");
                self.kontrol(&k("ort_c"), *oc, "istatistik");
                self.kontrol(&k("ss_t"), *st, "istatistik");
                self.kontrol(&k("ss_c"), *sc, "istatistik");
                self.kontrol(&k("eksik_t"), u(r.eksik_t), "tam");
                self.kontrol(&k("eksik_c"), u(r.eksik_c), "tam");
            }
            (
                Ozet::Oran {
                    n: nt, sayi: st, ..
                },
                Ozet::Oran {
                    n: nc, sayi: sc, ..
                },
            ) => {
                self.kontrol(&k("n_t"), u(*nt), "tam");
                self.kontrol(&k("n_c"), u(*nc), "tam");
                self.kontrol(&k("sayi_t"), u(*st), "tam");
                self.kontrol(&k("sayi_c"), u(*sc), "tam");
            }
            _ => panic!("{taban}: karışık özet türleri"),
        }
        self.kontrol(&k("smd"), r.smd, "istatistik");
        if let Some(t) = &r.test {
            let kt = |alan: &str| format!("{}|-|{alan}", r.gorunen_ad(Dil::Tr));
            let kod = match t.tur {
                TestTuru::WelchT => 1.0,
                TestTuru::KiKare => 2.0,
                TestTuru::FisherKesin => 3.0,
                TestTuru::Permutasyon => 4.0,
            };
            self.kontrol(&kt("test"), Some(kod), "tam");
            self.kontrol(&kt("istatistik"), t.istatistik, "istatistik");
            self.kontrol(&kt("df"), t.df, "df");
            let p_turu = if t.tur == TestTuru::Permutasyon {
                "perm"
            } else {
                "olasilik"
            };
            self.kontrol(&kt("p"), t.p, p_turu);
            assert_eq!(
                t.permutasyon,
                (t.tur == TestTuru::Permutasyon).then_some(PERMUTASYON_SAYISI),
                "{taban}: permütasyon sayısı"
            );
        }
        // Testsiz satır: R'de test anahtarı varsa "kullanılmayan anahtar" denetimi yakalar.
    }
}

fn senaryo_denetle(ad: &str) {
    let sen = senaryolar().iter().find(|s| s.ad == ad).unwrap();
    let c = Denetci {
        d: degerler(),
        onek: ad.to_owned(),
        kullanilan: RefCell::default(),
        hatalar: RefCell::default(),
        en_buyuk: RefCell::default(),
    };
    // Dengelenen bilgiler ve kapalı bilgiler (APA tablosuna dengelenmeden girenler) aynı formüllerle.
    for r in sen
        .sonuc
        .rapor
        .satirlar
        .iter()
        .chain(&sen.sonuc.kapali_satirlar)
    {
        c.satir(r);
    }
    let tum: BTreeSet<String> =
        c.d.keys()
            .filter(|a| a.starts_with(&format!("{ad}|")))
            .cloned()
            .collect();
    let eksik: Vec<_> = tum.difference(&c.kullanilan.borrow()).cloned().collect();
    assert!(
        eksik.is_empty(),
        "{ad}: R'de olup Rust satırlarında karşılığı olmayan anahtarlar: {eksik:?}"
    );
    for (tur, (g, nerede)) in c.en_buyuk.borrow().iter() {
        eprintln!("{ad} {tur}: en büyük fark = {g:e} ({nerede})");
    }
    let hatalar = c.hatalar.borrow();
    assert!(
        hatalar.is_empty(),
        "{ad}: {} değer toleransı aştı:\n{}",
        hatalar.len(),
        hatalar.join("\n")
    );
    assert!(!c.kullanilan.borrow().is_empty(), "{ad}: hiç anahtar yok");
}

#[test]
fn denge_ozet_denetimi() {
    let j = json_oku();
    let ozetler = j["ozetler"].as_object().expect("ozetler nesnesi yok");
    assert!(!ozetler.is_empty(), "ozetler boş");
    for (yol, beklenen) in ozetler {
        let bayt = std::fs::read(kok().join(yol))
            .unwrap_or_else(|e| panic!("{yol} okunamadı ({e}); {ESKI}"));
        assert_eq!(
            sha256_hex(&bayt),
            beklenen.as_str().unwrap(),
            "{yol} değişmiş. {ESKI}"
        );
    }
}

#[test]
fn denge_tabakasiz_r_ile_ayni() {
    senaryo_denetle("tabakasiz");
}

#[test]
fn denge_tabakali_r_ile_ayni() {
    senaryo_denetle("tabakali");
}

#[test]
fn denge_tabakali_birlesik_r_ile_ayni() {
    senaryo_denetle("tabakali_birlesik");
}

#[test]
fn denge_kotu_kosullu_r_ile_ayni() {
    senaryo_denetle("kotu_kosullu");
}

#[test]
fn denge_seyrek_r_ile_ayni() {
    senaryo_denetle("denge_seyrek");
}

#[test]
fn denge_haric_r_ile_ayni() {
    senaryo_denetle("denge_haric");
}

#[test]
fn denge_kapali_r_ile_ayni() {
    senaryo_denetle("denge_kapali");
}

/// Kapsama: kapalı senaryo kapalı satırları ve istenen test yollarını (Welch, ki-kare, Fisher)
/// gerçekten çalıştırır; ExcludeRows yalnızca dengelenen sütunları etkiler.
#[test]
fn denge_kapali_kapsami() {
    let sen = senaryolar()
        .iter()
        .find(|s| s.ad == "denge_kapali")
        .unwrap();
    let kap = &sen.sonuc.kapali_satirlar;
    let test = |d: &str| {
        kap.iter()
            .filter(|r| r.degisken == d)
            .find_map(|r| r.test.as_ref().map(|t| t.tur))
    };
    assert_eq!(test("Boy"), Some(TestTuru::WelchT));
    assert_eq!(test("Bolge"), Some(TestTuru::KiKare));
    assert_eq!(test("Ikili"), Some(TestTuru::FisherKesin));
    // Kapalı sayıda eksik var: gösterge satırı çıkar ve "Eksik" düzeyi bölgede teste girer.
    assert!(
        kap.iter()
            .any(|r| r.tur == SatirTuru::Gosterge && r.degisken == "Boy")
    );
    assert!(
        kap.iter()
            .any(|r| r.degisken == "Bolge" && r.duzey == Some(Duzey::Eksik))
    );
    // Dengelenen satırlarda kapalılar yok; Yas eksikleri düşürülmüş (gösterge/Eksik düzeyi yok).
    let d = &sen.sonuc.rapor.satirlar;
    assert!(
        d.iter()
            .all(|r| !["Boy", "Bolge", "Ikili"].contains(&r.degisken.as_str()))
    );
    assert!(d.iter().all(|r| r.tur != SatirTuru::Gosterge));
    assert!(!sen.sonuc.kodlama.excluded.is_empty());
}

/// Kapsama: seyrek senaryolar istenen test yollarını gerçekten çalıştırır.
#[test]
fn denge_senaryo_kapsami() {
    let sen = |ad: &str| senaryolar().iter().find(|s| s.ad == ad).unwrap();
    let satir = |ad: &str, degisken: &str| -> Vec<RaporSatiri> {
        sen(ad)
            .sonuc
            .rapor
            .satirlar
            .iter()
            .filter(|r| r.gorunen_ad(Dil::Tr) == degisken)
            .cloned()
            .collect()
    };
    let tur = |ad: &str, degisken: &str| {
        satir(ad, degisken)
            .iter()
            .find_map(|r| r.test.clone())
            .map(|t| (t.tur, t.df, t.p))
    };
    let s = "denge_seyrek";
    // Fisher (2×2 seyrek), permütasyon (L' > 2 seyrek).
    assert_eq!(tur(s, "Ikili").unwrap().0, TestTuru::FisherKesin);
    assert_eq!(tur(s, "Uclu").unwrap().0, TestTuru::Permutasyon);
    // Sıfır toplamlı düzey düşmüş: 4 düzey, df = 2.
    let dortlu = satir(s, "Dortlu");
    assert_eq!(dortlu.len(), 4);
    let (t, df, _) = tur(s, "Dortlu").unwrap();
    assert_eq!((t, df), (TestTuru::KiKare, Some(2.0)));
    // MeanIndicator: kategorikte "Eksik" düzeyi; göstergeli sayısal için "Eksik: ..." satırı + testi.
    assert!(
        satir(s, "Kayip")
            .iter()
            .any(|r| r.duzey == Some(Duzey::Eksik))
    );
    assert!(tur(s, "Eksik: Sayisal").is_some());
    // Her iki grupta sıfır varyans: Welch testi türü var, istatistik/df/p yok.
    let (t, df, p) = tur(s, "Sabit").unwrap();
    assert_eq!((t, df, p), (TestTuru::WelchT, None, None));
    // ExcludeRows: gösterge satırı ve "Eksik" düzeyi yok.
    let h = &sen("denge_haric").sonuc.rapor.satirlar;
    assert!(h.iter().all(|r| r.tur != SatirTuru::Gosterge));
    assert!(h.iter().all(|r| r.duzey != Some(Duzey::Eksik)));
    assert_eq!(sen("denge_haric").sonuc.kodlama.excluded.len(), 10);
    // Büyük senaryolarda ki-kare yolu.
    assert!(
        sen("tabakali")
            .sonuc
            .rapor
            .satirlar
            .iter()
            .any(|r| r.test.as_ref().is_some_and(|t| t.tur == TestTuru::KiKare))
    );
}
