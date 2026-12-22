//! Analiz çıkarımının R ile doğrulaması (Görev 9; R gerektirmez): `validation/beklenen/analiz.json`.
//!
//! Senaryolar `tests/analiz_senaryolar` içinde sabit tohumlardan kurulur. Örnek
//! (`analiz_girdileri`) aynı senaryoların kişilerini ve çekirdeğin çektiği B = 10.000 referans
//! atamasını `validation/girdiler/analiz_<ad>-*.csv`'ye yazar; R betiği (`validation/analiz.R`)
//! bunlardan çıkarımı bağımsız olarak hesaplar. Bu test aynı senaryoları uçtan uca `Analiz` ile
//! çalıştırır ve sonucu R'ın değerleriyle karşılaştırır.
//!
//! Toleranslar (validation/README.md):
//! - birebir: sayımlar, p₊, p₋, p (sayım / (B + 1)), en küçük p, ayrılma p'leri, bayraklar, WWC
//!   sınıfları, varlık alanları, histogram sıklıkları;
//! - göreli `1e-9` (y = 0 ise x = 0): τ̂, aralık sınırları, g, grup ortalamaları ve SS'leri, MC SE,
//!   ayrılma oranı ve farkı, tasarım ağırlıkları;
//! - histogram sınırları: |Δ| ≤ 1e-9 · max(|y|, son sınır − ilk sınır).

mod analiz_senaryolar;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use equiset_core::analiz::akis::k3d_gizle;
use equiset_core::analiz::wwc::{Sinif, wwc_siniflandir};
use equiset_core::analiz::{AnalizSonucu, Aralik, FarkTuru, GrupSayilari};
use serde_json::Value;
use sha2::{Digest, Sha256};

const ESKI: &str =
    "validation/ altındaki beklenen değerler eski: README.md'deki adımlarla yeniden üretin";

fn kok() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation")
}

fn json_oku() -> Value {
    let metin = std::fs::read_to_string(kok().join("beklenen/analiz.json"))
        .unwrap_or_else(|e| panic!("analiz.json okunamadı ({e}); {ESKI}"));
    serde_json::from_str(&metin).unwrap()
}

fn sha256_hex(bayt: &[u8]) -> String {
    Sha256::digest(bayt)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn degerler() -> BTreeMap<String, f64> {
    json_oku()["degerler"]
        .as_object()
        .expect("degerler nesnesi yok")
        .iter()
        .map(|(a, v)| (a.clone(), v.as_f64().expect("sayı bekleniyordu")))
        .collect()
}

#[derive(Clone, Copy)]
enum Tur {
    /// Birebir.
    Tam,
    /// Göreli 1e-9 (y = 0 ise x = 0).
    Goreli,
    /// Histogram sınırı: |Δ| ≤ 1e-9 · max(|y|, genişlik).
    Sinir(f64),
}

struct Denetci {
    d: BTreeMap<String, f64>,
    onek: String,
    kullanilan: RefCell<BTreeSet<String>>,
    hatalar: RefCell<Vec<String>>,
    en_buyuk: RefCell<f64>,
}

impl Denetci {
    fn kontrol(&self, anahtar: &str, x: Option<f64>, tur: Tur) {
        let tam = format!("{}|{anahtar}", self.onek);
        let y = self.d.get(&tam).copied();
        if y.is_some() {
            self.kullanilan.borrow_mut().insert(tam.clone());
        }
        match (x, y) {
            (None, None) => {}
            (Some(x), Some(y)) => {
                let tamam = match tur {
                    Tur::Tam => x == y,
                    Tur::Goreli => {
                        let g = if y == 0.0 {
                            x.abs()
                        } else {
                            (x - y).abs() / y.abs()
                        };
                        let mut e = self.en_buyuk.borrow_mut();
                        *e = e.max(g);
                        if y == 0.0 {
                            x == 0.0
                        } else {
                            (x - y).abs() <= 1e-9 * y.abs()
                        }
                    }
                    Tur::Sinir(genislik) => (x - y).abs() <= 1e-9 * y.abs().max(genislik),
                };
                if !tamam {
                    self.hatalar
                        .borrow_mut()
                        .push(format!("{tam}: rust {x:.17e} R {y:.17e}"));
                }
            }
            (x, y) => self
                .hatalar
                .borrow_mut()
                .push(format!("{tam}: varlık farkı: rust {x:?} R {y:?}")),
        }
    }

    fn tam(&self, anahtar: &str, x: impl Into<f64>) {
        self.kontrol(anahtar, Some(x.into()), Tur::Tam);
    }

    /// R'daki değer; karşılaştırılmadan kullanılmış sayılır (K3d'nin gizlediği sayılar).
    fn r_degeri(&self, anahtar: &str) -> Option<f64> {
        let tam = format!("{}|{anahtar}", self.onek);
        let y = self.d.get(&tam).copied();
        if y.is_some() {
            self.kullanilan.borrow_mut().insert(tam);
        }
        y
    }

    fn bayrak(&self, anahtar: &str, b: bool) {
        self.tam(anahtar, u8::from(b));
    }

    fn goreli(&self, anahtar: &str, x: Option<f64>) {
        self.kontrol(anahtar, x, Tur::Goreli);
    }
}

fn sinif(s: Sinif) -> u8 {
    match s {
        Sinif::Dusuk => 0,
        Sinif::Yuksek => 1,
    }
}

fn denetle(c: &Denetci, s: &AnalizSonucu) {
    c.tam("b", s.b);
    c.tam("alfa", s.alfa);
    c.tam(
        "fark_turu",
        match s.fark_turu {
            FarkTuru::OrtalamaFarki => 1,
            FarkTuru::OranFarki => 2,
        },
    );
    let sy = s.sayimlar;
    c.tam("atanan_deney", sy.atanan.deney);
    c.tam("atanan_kontrol", sy.atanan.kontrol);
    c.tam("sonuclu_deney", sy.sonuclu.deney);
    c.tam("sonuclu_kontrol", sy.sonuclu.kontrol);
    c.tam("analize_giren_deney", sy.analize_giren.deney);
    c.tam("analize_giren_kontrol", sy.analize_giren.kontrol);
    c.tam("her_zaman_uc_tanimsiz", s.her_zaman_uc.tanimsiz);
    c.tam("her_zaman_uc_ayni_bolunme", s.her_zaman_uc.ayni_bolunme);
    c.tam("en_kucuk_p", s.en_kucuk_p);
    c.tam("dusen_cekilis", s.dusen_cekilis);
    c.tam("farkli_atama", s.farkli_atama);
    c.bayrak("kucuk_ornek_uyarisi", s.kucuk_ornek_uyarisi);
    for (i, t) in s.tabakalar.iter().enumerate() {
        c.tam(&format!("tabaka_{i}_m_s"), t.m_s);
        c.goreli(&format!("tabaka_{i}_w_s"), Some(t.w_s));
        c.bayrak(&format!("tabaka_{i}_dustu"), t.dustu);
        c.tam(&format!("tabaka_{i}_atanan_deney"), t.atanan.deney);
        c.tam(&format!("tabaka_{i}_atanan_kontrol"), t.atanan.kontrol);
        // K3d: küçük tabakaların "Sonucu olan" sayıları sonuçta yoktur; yalnızca gösterilenler
        // R'ınkilerle karşılaştırılır. Gizlenenlerin R'daki değerleri tüketilir; hangi
        // tabakaların gizleneceği aşağıda R'ın atanan sayılarından ayrıca denetlenir.
        if let Some(so) = t.sonuclu {
            c.tam(&format!("tabaka_{i}_sonuclu_deney"), so.deney);
            c.tam(&format!("tabaka_{i}_sonuclu_kontrol"), so.kontrol);
        } else {
            c.r_degeri(&format!("tabaka_{i}_sonuclu_deney"));
            c.r_degeri(&format!("tabaka_{i}_sonuclu_kontrol"));
        }
    }
    // K3d gizleme deseni, R'ın atanan sayılarına çekirdeğin kuralı uygulanarak.
    let r_atanan: Vec<GrupSayilari> = (0..s.tabakalar.len())
        .map(|i| {
            let deger = |g: &str| {
                c.r_degeri(&format!("tabaka_{i}_atanan_{g}"))
                    .unwrap_or_else(|| panic!("R'da tabaka_{i}_atanan_{g} yok"))
                    as u32
            };
            GrupSayilari {
                deney: deger("deney"),
                kontrol: deger("kontrol"),
            }
        })
        .collect();
    let r_dustu: Vec<bool> = (0..s.tabakalar.len())
        .map(|i| {
            c.r_degeri(&format!("tabaka_{i}_dustu"))
                .unwrap_or_else(|| panic!("R'da tabaka_{i}_dustu yok"))
                != 0.0
        })
        .collect();
    let gizli: Vec<bool> = s.tabakalar.iter().map(|t| t.sonuclu.is_none()).collect();
    if gizli != k3d_gizle(&r_atanan, &r_dustu) {
        c.hatalar.borrow_mut().push(format!(
            "K3d gizleme deseni R'ın sayılarıyla uyuşmuyor: {gizli:?}"
        ));
    }

    let a = s.ayrilma;
    c.goreli("ayrilma_genel", Some(a.genel));
    c.goreli("ayrilma_fark", Some(a.fark));
    c.tam("ayrilma_p_arti", a.p.arti);
    c.tam("ayrilma_p_eksi", a.p.eksi);
    c.tam("ayrilma_p", a.p.p);
    c.tam("wwc_temkinli", sinif(a.wwc_temkinli));
    c.tam("wwc_iyimser", sinif(a.wwc_iyimser));

    c.bayrak("tau_var", s.etki.is_some());
    let Some(e) = &s.etki else { return };
    c.goreli("tau", Some(e.tau));
    c.tam("p_arti", e.p.arti);
    c.tam("p_eksi", e.p.eksi);
    c.tam("p", e.p.p);
    c.bayrak("anlamli", e.anlamli);
    c.goreli("mc_se", Some(e.mc_se));
    c.bayrak("duyarli", e.duyarli);
    match e.aralik {
        Some(Aralik::Sinirli { alt, ust }) => {
            c.tam("aralik_tur", 1);
            for (ek, x) in [("alt", alt), ("ust", ust)] {
                c.goreli(&format!("aralik_{ek}"), Some(x));
                c.goreli(&format!("aralik_{ek}_sayim"), Some(x));
            }
        }
        Some(Aralik::TumGercek) => c.tam("aralik_tur", 2),
        // Evet/hayır sonuçta aralık verilmez; R de anahtar yazmaz (yazarsa varlık farkıdır).
        None => c.kontrol("aralik_tur", None, Tur::Tam),
    }
    c.bayrak("gruplar_var", e.gruplar.is_some());
    if let Some(g) = &e.gruplar {
        c.tam("deney_n", g.deney.n);
        c.tam("kontrol_n", g.kontrol.n);
        c.goreli("deney_ortalama", g.deney.ortalama);
        c.goreli("kontrol_ortalama", g.kontrol.ortalama);
        c.goreli("deney_ss", g.deney.ss);
        c.goreli("kontrol_ss", g.kontrol.ss);
        c.bayrak("g_var", g.g.is_some());
        c.goreli("g", g.g);
    }
    c.bayrak("histogram_var", e.histogram.is_some());
    if let Some(h) = &e.histogram {
        let genislik = h.sinirlar[h.sinirlar.len() - 1] - h.sinirlar[0];
        for (j, &x) in h.sinirlar.iter().enumerate() {
            c.kontrol(
                &format!("histogram_sinir_{j:02}"),
                Some(x),
                Tur::Sinir(genislik),
            );
        }
        for (j, &n) in h.sikliklar.iter().enumerate() {
            c.tam(&format!("histogram_siklik_{j:02}"), n);
        }
        c.tam("histogram_tanimsiz", h.tanimsiz);
        c.goreli("histogram_gozlenen", Some(h.gozlenen));
    }
}

/// Senaryonun girdi CSV'lerinden eski tanımın "gözlenenle aynı bölünme" sayısı: sonucu olan
/// herkesin (bütün tabakalarda) gözlenen grubunda olduğu referans atamaları. R'dan bağımsız olarak
/// burada sayılır.
fn eski_tanim_ayni_bolunme(ad: &str) -> u32 {
    let g = kok().join("girdiler");
    let oku = |ad: String| {
        std::fs::read_to_string(g.join(&ad)).unwrap_or_else(|e| panic!("{ad}: {e}; {ESKI}"))
    };
    let ozet = oku(format!("analiz_{ad}-ozet.csv"));
    let atama = ozet
        .lines()
        .find_map(|l| l.strip_prefix("atama,"))
        .expect("ozet.csv'de atama yok")
        .to_owned();
    // (gözlenen Deney mi) sonucu olan kişiler için, -kisi.csv sırasıyla konumlarıyla.
    let sonuclu: Vec<(usize, bool)> = oku(format!("analiz_{ad}-kisi.csv"))
        .lines()
        .skip(1)
        .enumerate()
        .filter_map(|(i, l)| {
            let alan: Vec<&str> = l.split(',').collect();
            (alan[2] != "NA").then_some((i, alan[1] == "T"))
        })
        .collect();
    let satirlar = oku(format!("analiz_{atama}-atama.csv"));
    let mut n = 0u32;
    for l in satirlar.lines().skip(1) {
        let b = l.as_bytes();
        if sonuclu.iter().all(|&(i, t)| (b[i] == b'1') == t) {
            n += 1;
        }
    }
    n
}

fn senaryo_denetle(ad: &str) {
    let sen = analiz_senaryolar::tumu()
        .into_iter()
        .find(|s| s.ad == ad)
        .unwrap();
    let s = analiz_senaryolar::calistir(&sen.xlsx, sen.istek.clone());
    let c = Denetci {
        d: degerler(),
        onek: ad.to_owned(),
        kullanilan: RefCell::default(),
        hatalar: RefCell::default(),
        en_buyuk: RefCell::new(0.0),
    };
    denetle(&c, &s);
    // Eski tanımın A'sı (düzeltme turu 1, a): tanımsız + gözlenenle aynı bölünme. Gözlenen istatistik
    // tanımlı olduğundan aynı bölünme her zaman tanımlıdır. Yeni A (çekirdek) ondan küçük olamaz.
    assert!(s.etki.is_some(), "{ad}: τ̂ tanımsız");
    let eski_a = s.her_zaman_uc.tanimsiz + eski_tanim_ayni_bolunme(ad);
    let yeni_a = s.her_zaman_uc.tanimsiz + s.her_zaman_uc.ayni_bolunme;
    assert!(eski_a <= yeni_a, "{ad}: eski A {eski_a} > yeni A {yeni_a}");
    c.tam("eski_tanim_a", eski_a);
    eprintln!("{ad}: eski tanım A = {eski_a}, yeni (çekirdek) A = {yeni_a}");
    if ad == "genis_uc" {
        assert!(
            eski_a < yeni_a,
            "genis_uc: genişletilmiş tanım eskisinden ayrılmıyor (A = {yeni_a})"
        );
    }
    let tum: BTreeSet<String> =
        c.d.keys()
            .filter(|a| a.starts_with(&format!("{ad}|")))
            .cloned()
            .collect();
    for a in tum.difference(&c.kullanilan.borrow()) {
        c.hatalar
            .borrow_mut()
            .push(format!("{a}: R'de var, çekirdek sonucunda karşılığı yok"));
    }
    eprintln!(
        "{ad}: {} anahtar; en büyük göreli fark = {:e}",
        tum.len(),
        *c.en_buyuk.borrow()
    );
    let hatalar = c.hatalar.borrow();
    assert!(
        hatalar.is_empty(),
        "{ad}: {} değer tutmadı:\n{}",
        hatalar.len(),
        hatalar.join("\n")
    );
}

#[test]
fn analiz_ozet_denetimi() {
    let j = json_oku();
    let ozetler = j["ozetler"].as_object().expect("ozetler nesnesi yok");
    assert!(!ozetler.is_empty(), "ozetler boş");
    for (yol, beklenen) in ozetler {
        let bayt = std::fs::read(kok().join(yol))
            .unwrap_or_else(|e| panic!("{yol} okunamadı ({e}); {ESKI}"));
        assert_eq!(
            sha256_hex(&bayt),
            beklenen.as_str().unwrap(),
            "{yol}: SHA-256 tutmuyor; {ESKI}"
        );
    }
    for ad in ["analiz.R", "ortak.R"] {
        assert!(ozetler.contains_key(ad), "{ad} özeti yok");
    }
}

#[test]
fn analiz_tabakasiz() {
    senaryo_denetle("tabakasiz");
}

#[test]
fn analiz_tabakali() {
    senaryo_denetle("tabakali");
}

#[test]
fn analiz_bos_tabaka() {
    senaryo_denetle("bos_tabaka");
}

#[test]
fn analiz_kucuk() {
    senaryo_denetle("kucuk");
}

#[test]
fn analiz_genis_uc() {
    senaryo_denetle("genis_uc");
}

#[test]
fn analiz_evet_hayir() {
    senaryo_denetle("evet_hayir");
}

/// WWC sınır satırları (düzeltme turu 1, c): R'ın `wwc|NN|*` noktaları, aynı tam sayılardan aynı
/// biçimde (tek bölme) hesaplanan yüzdelerle çekirdeğin `wwc_siniflandir`'ına verilir; iki sınıf
/// birebir aynı olmalıdır.
#[test]
fn analiz_wwc_sinirlari() {
    let d = degerler();
    let al = |k: &str| *d.get(k).unwrap_or_else(|| panic!("{k} yok; {ESKI}"));
    let mut genel_satirlari = BTreeSet::new();
    let mut hatalar = Vec::new();
    let mut i = 0;
    while d.contains_key(&format!("wwc|{i:02}|e_t")) {
        let k = |alan: &str| format!("wwc|{i:02}|{alan}");
        let (e_t, e_c, n_t, n_c) = (
            al(&k("e_t")) as u64,
            al(&k("e_c")) as u64,
            al(&k("n_t")) as u64,
            al(&k("n_c")) as u64,
        );
        let genel = (100 * (e_t + e_c)) as f64 / (n_t + n_c) as f64;
        let fark = (100 * (e_t * n_c).abs_diff(e_c * n_t)) as f64 / (n_t * n_c) as f64;
        let (t, iy) = wwc_siniflandir(genel, fark).unwrap();
        let beklenen = (al(&k("temkinli")), al(&k("iyimser")));
        if (f64::from(sinif(t)), f64::from(sinif(iy))) != beklenen {
            hatalar.push(format!(
                "genel {genel}, fark {fark}: çekirdek ({t:?}, {iy:?}), R {beklenen:?}"
            ));
        }
        genel_satirlari.insert(genel as u32);
        i += 1;
    }
    assert_eq!(
        genel_satirlari.into_iter().collect::<Vec<_>>(),
        vec![22, 23, 44, 45, 57, 58, 65, 66]
    );
    assert!(i >= 40, "yalnızca {i} sınır noktası");
    eprintln!("wwc: {i} sınır noktası");
    assert!(hatalar.is_empty(), "{}", hatalar.join("\n"));
}
