//! R ile doğrulama (R gerektirmez): `validation/beklenen/*.json` değerleri Rust sonuçlarıyla
//! karşılaştırılır. Önce özet denetimi: girdi ya da betik değiştiyse JSON eskidir.

use std::collections::BTreeMap;
use std::path::PathBuf;

use equiset_core::math::{
    beta_inc, gamma_p, gamma_q, hipergeometrik_olasilik, ki_kare_dagilim, ki_kare_ust,
    ki_kare_yuzdelik, ln_gamma, t_iki_yonlu_p,
};
use equiset_core::strata::{StrataPlan, Tabaka};
use equiset_core::{Grup, Kriter};
use serde_json::Value;
use sha2::{Digest, Sha256};

const ESKI: &str =
    "validation/ altındaki beklenen değerler eski: README.md'deki adımlarla yeniden üretin";

fn kok() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation")
}

fn json_oku(ad: &str) -> Value {
    let metin = std::fs::read_to_string(kok().join("beklenen").join(ad))
        .unwrap_or_else(|e| panic!("{ad} okunamadı ({e}); {ESKI}"));
    serde_json::from_str(&metin).unwrap()
}

fn sha256_hex(bayt: &[u8]) -> String {
    Sha256::digest(bayt)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn ozetleri_denetle(j: &Value) {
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

fn degerler(j: &Value) -> BTreeMap<String, f64> {
    j["degerler"]
        .as_object()
        .expect("degerler nesnesi yok")
        .iter()
        .map(|(a, v)| (a.clone(), v.as_f64().expect("sayı bekleniyordu")))
        .collect()
}

/// Saf göreli tolerans: |x − y| ≤ tol·|y|; y = 0 ise x = 0.
fn yakin(x: f64, y: f64, tol: f64) -> bool {
    (x - y).abs() <= tol * y.abs()
}

/// M için: |ΔM| ≤ tol·max(|M|, 1e-6·a) (a: senaryonun en küçük eşiği).
fn m_yakin(x: f64, y: f64, a_en_kucuk: f64, tol: f64) -> bool {
    (x - y).abs() <= tol * y.abs().max(1e-6 * a_en_kucuk)
}

/// Olasılıklarda R değeri 1e-12'den küçükse Rust'ın 1e-12'den küçük olması yeter.
fn olasilik_yakin(x: f64, y: f64) -> bool {
    if y < 1e-12 {
        x < 1e-12
    } else {
        yakin(x, y, 1e-9)
    }
}

/// Saf göreli fark (rapor için).
fn goreli(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        x.abs()
    } else {
        (x - y).abs() / y.abs()
    }
}

fn csv_satirlari(ad: &str) -> Vec<String> {
    let metin = std::fs::read_to_string(kok().join("girdiler").join(ad)).unwrap();
    metin.lines().skip(1).map(str::to_owned).collect()
}

struct Senaryo {
    veri: Vec<f64>,
    k: usize,
    plan: StrataPlan,
    gruplar: Vec<Grup>,
    p_a: Vec<f64>,
    maske: Vec<bool>,
    bosluk: bool,
}

fn senaryo_oku(ad: &str) -> Senaryo {
    let mut k = 0;
    let mut veri = Vec::new();
    for s in csv_satirlari(&format!("{ad}-matris.csv")) {
        let satir: Vec<f64> = s.split(',').map(|x| x.parse().unwrap()).collect();
        k = satir.len();
        veri.extend(satir);
    }
    let n = veri.len() / k;
    let tab: Vec<usize> = csv_satirlari(&format!("{ad}-tabaka.csv"))
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
    let gruplar: Vec<Grup> = csv_satirlari(&format!("{ad}-atama.csv"))
        .iter()
        .map(|s| match s.as_str() {
            "T" => Grup::Deney,
            "C" => Grup::Kontrol,
            "U" => Grup::Atanmadi,
            x => panic!("bilinmeyen atama: {x}"),
        })
        .collect();
    assert_eq!(tab.len(), n);
    assert_eq!(gruplar.len(), n);
    let tabaka_say = tab.iter().max().unwrap() + 1;
    let mut tabakalar: Vec<Tabaka> = (0..tabaka_say)
        .map(|s| Tabaka {
            etiket: equiset_core::TabakaEtiketi::Degerler(vec![equiset_core::Duzey::Deger(
                format!("t{s}"),
            )]),
            ozgun: vec![],
            uyeler: vec![],
            n_s: 0,
            m_s: 0,
            n_t: 0,
            n_c: 0,
        })
        .collect();
    for (p, &s) in tab.iter().enumerate() {
        let t = &mut tabakalar[s];
        t.uyeler.push(p as u32);
        t.n_s += 1;
        match gruplar[p] {
            Grup::Deney => t.n_t += 1,
            Grup::Kontrol => t.n_c += 1,
            Grup::Atanmadi => {}
        }
    }
    for t in &mut tabakalar {
        t.m_s = t.n_t + t.n_c;
    }
    let mut p_a = Vec::new();
    let mut maske = vec![false; k];
    let mut bosluk = false;
    for s in csv_satirlari(&format!("{ad}-ozet.csv")) {
        let (a, d) = s.split_once(',').unwrap();
        match a {
            "p_a" => p_a.push(d.parse().unwrap()),
            "tabaka_sutunu" => maske[d.parse::<usize>().unwrap() - 1] = true,
            "bosluk_denetimi" => bosluk = d == "1",
            x => panic!("bilinmeyen özet anahtarı: {x}"),
        }
    }
    Senaryo {
        veri,
        k,
        plan: StrataPlan {
            etkin: tabakalar.len() > 1,
            istendi: tabakalar.len() > 1,
            tabakalar,
            birlesmeler: vec![],
        },
        gruplar,
        p_a,
        maske,
        bosluk,
    }
}

fn al(d: &BTreeMap<String, f64>, anahtar: &str) -> f64 {
    *d.get(anahtar)
        .unwrap_or_else(|| panic!("{anahtar} JSON'da yok. {ESKI}"))
}

#[test]
fn kriter_ozet_denetimi() {
    ozetleri_denetle(&json_oku("kriter.json"));
}

#[test]
fn matematik_ozet_denetimi() {
    ozetleri_denetle(&json_oku("matematik.json"));
}

fn kriter_senaryosu(ad: &str, m_tol: f64) {
    let j = json_oku("kriter.json");
    let d = degerler(&j);
    let s = senaryo_oku(ad);
    // Rank kararı sınırda olmasın: 1e-9 senaryolarında R boşluk koşulunu sağlamalı.
    if s.bosluk {
        assert_eq!(
            al(&d, &format!("{ad}.bosluk_tamam")),
            1.0,
            "{ad}: özdeğer boşluğu koşulu sağlanmıyor; senaryoyu değiştirin"
        );
    }
    let (kriter, ozet, _) = Kriter::kur(s.veri.clone(), s.k, &s.plan, s.p_a[0], &s.maske).unwrap();
    assert_eq!(f64::from(ozet.r), al(&d, &format!("{ad}.r")), "{ad}: r");
    assert_eq!(
        f64::from(ozet.k_etkin),
        al(&d, &format!("{ad}.k_etkin")),
        "{ad}: k_etkin"
    );
    assert_eq!(
        f64::from(ozet.r_denge),
        al(&d, &format!("{ad}.r_denge")),
        "{ad}: r_denge"
    );
    assert_eq!(
        f64::from(ozet.k_etkin_denge),
        al(&d, &format!("{ad}.k_etkin_denge")),
        "{ad}: k_etkin_denge"
    );
    let a_en_kucuk = s
        .p_a
        .iter()
        .filter_map(|p| d.get(&format!("{ad}.a_{p}")).copied())
        .fold(f64::INFINITY, f64::min);
    assert!(a_en_kucuk.is_finite(), "{ad}: a değerleri yok");
    let m = kriter.m(&s.gruplar);
    let m_r = al(&d, &format!("{ad}.M"));
    eprintln!(
        "{ad}: M rust = {m:.17e} R = {m_r:.17e} saf göreli = {:e}",
        goreli(m, m_r)
    );
    assert!(
        m_yakin(m, m_r, a_en_kucuk, m_tol),
        "{ad}: M rust {m} R {m_r}"
    );
    if let Some(&mm) = d.get(&format!("{ad}.M_mahalanobis")) {
        eprintln!(
            "{ad}: M mahalanobis() = {mm:.17e} saf göreli = {:e}",
            goreli(m, mm)
        );
        assert!(
            m_yakin(m, mm, a_en_kucuk, m_tol),
            "{ad}: M mahalanobis() {mm} rust {m}"
        );
    }
    for &p in &s.p_a {
        let (_, o, _) = Kriter::kur(s.veri.clone(), s.k, &s.plan, p, &s.maske).unwrap();
        let a = o.a.unwrap();
        let a_r = al(&d, &format!("{ad}.a_{p}"));
        eprintln!(
            "{ad}: a(p_a = {p}) rust = {a:.17e} R = {a_r:.17e} saf göreli = {:e}",
            goreli(a, a_r)
        );
        assert!(yakin(a, a_r, 1e-9), "{ad}: a(p_a = {p}) rust {a} R {a_r}");
    }
}

#[test]
fn kriter_tabakasiz_r_ile_ayni() {
    kriter_senaryosu("tabakasiz", 1e-9);
}

#[test]
fn kriter_tabakali_r_ile_ayni() {
    kriter_senaryosu("tabakali", 1e-9);
}

#[test]
fn kriter_tabakali_birlesik_r_ile_ayni() {
    // n_t = n_c = 50: Trabzon birleşir; birleşik tabaka kuklaları yapısal olarak bağımlıdır.
    kriter_senaryosu("tabakali_birlesik", 1e-9);
}

#[test]
fn kriter_kotu_kosullu_r_ile_ayni() {
    kriter_senaryosu("kotu_kosullu", 1e-6);
    // Senaryo eşikten uzaklaşmasın: sayılan en küçük özdeğer oranı eşiğin hemen üstünde,
    // sıfır sayılanlar çok altında.
    let d = degerler(&json_oku("kriter.json"));
    let say = al(&d, "kotu_kosullu.bosluk_oran_say");
    let sifir = al(&d, "kotu_kosullu.bosluk_oran_sifir");
    assert!((1e-9..=1e-8).contains(&say), "oran_say = {say:e}");
    assert!(sifir <= 1e-12, "oran_sifir = {sifir:e}");
}

fn sayilar(arg: &str) -> Vec<f64> {
    arg.split(',').map(|x| x.parse().unwrap()).collect()
}

#[test]
fn matematik_r_ile_ayni() {
    let d = degerler(&json_oku("matematik.json"));
    assert!(d.len() > 500);
    let mut hatalar = Vec::new();
    let mut en_buyuk: BTreeMap<String, (f64, String)> = BTreeMap::new();
    for (anahtar, &y) in &d {
        let (islev, arg) = anahtar.split_once(':').unwrap();
        let a = sayilar(arg);
        let (x, olasilik) = match (islev, a.as_slice()) {
            ("pchisq", &[x, df]) => (ki_kare_dagilim(x, df), true),
            ("pchisq_ust", &[x, df]) => (ki_kare_ust(x, df), true),
            ("qchisq", &[p, df]) => (ki_kare_yuzdelik(p, df), false),
            ("pt2", &[t, df]) => (t_iki_yonlu_p(t, df), true),
            ("pbeta", &[x, aa, bb]) => (beta_inc(aa, bb, x), true),
            ("pgamma", &[x, aa]) => (gamma_p(aa, x), true),
            ("pgamma_ust", &[x, aa]) => (gamma_q(aa, x), true),
            ("lgamma", &[x]) => (ln_gamma(x), false),
            ("dhyper", &[k, m, n, kk]) => (
                hipergeometrik_olasilik(k as u64, m as u64, n as u64, kk as u64),
                true,
            ),
            _ => panic!("bilinmeyen anahtar: {anahtar}"),
        };
        let tamam = if olasilik {
            olasilik_yakin(x, y)
        } else {
            yakin(x, y, 1e-9)
        };
        if y >= 1e-12 || !olasilik {
            let g = goreli(x, y);
            let e = en_buyuk
                .entry(islev.to_owned())
                .or_insert((0.0, String::new()));
            if g > e.0 {
                *e = (g, anahtar.clone());
            }
        }
        if !tamam {
            hatalar.push(format!("{anahtar}: rust {x:.17e} R {y:.17e}"));
        }
    }
    for (islev, (g, nerede)) in &en_buyuk {
        eprintln!("matematik {islev}: en büyük saf göreli fark = {g:e} ({nerede})");
    }
    assert!(
        hatalar.is_empty(),
        "{} değer toleransı aştı:\n{}",
        hatalar.len(),
        hatalar.join("\n")
    );
}
