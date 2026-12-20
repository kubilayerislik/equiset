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

use equiset_core::analiz::wwc::Sinif;
use equiset_core::analiz::{AnalizSonucu, Aralik};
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
        None => panic!("{}: sayı sonucunda aralık yok", c.onek),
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
    }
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
