//! Analiz modu, Görev 10: kesin aralığın sık ızgarayla denetimi, %95 aralığın kapsama oranı ve
//! işçi sayısından bağımsızlık.
//!
//! Test düzeni (proje sahibi, 21 Aralık 2026; ölçüt normal takımın debug süresi, eşik 10 sn):
//! - `b_ile_tam_b_bitir_ile_ayni` normal takımda koşar (debug'da ~4 sn).
//! - `izgara_karar_kesin_aralikla_ayni`, `isci_sayisi_ayni_sonuc`, `kapsama_sabit_etki` ve
//!   `kapsama_ayrilmali` debug'da 10 saniyeden uzun sürer (`#[ignore]`); CI'da `istatistik` işinde
//!   sürüm derlemesiyle ayrı adımlarda koşar, yerelde `EQUISET_YAVAS=1 pnpm ci:yerel` ile:
//!   `cargo test -p equiset-core --release --test analiz_kapsama -- --ignored --nocapture`.
//!
//! Kapsama tasarımı `kapsama_tasarimi` modülündedir (Görev 10 tasarımı; Görev 8c'nin testi de onu
//! kullanır). Tümü sentetiktir; atama ve sonuç değerleri sabit tohumlardan gelir.

mod analiz_senaryolar;
mod kapsama_tasarimi;

use std::time::Instant;

use analiz_senaryolar::senaryolar::{self, TOHUM, tekduze};
use analiz_senaryolar::{G, gurultu, istek, ornek_kucuk, sonuc_ekle};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::analiz::{
    Analiz, AnalizIstegi, AnalizSonucu, Aralik, BlokSonucu, CekimKaydi, Kaynak, Ornek,
    analiz_dosyasi_oku, analiz_ornegi, epsilon, p_degerleri, sonuc_degerleri, tasarim_kur, tau,
};
use equiset_core::math::clopper_pearson;
use equiset_core::{Allocator, sonuc_yaz};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;

// ---------------------------------------------------------------------------------------------
// Ortak
// ---------------------------------------------------------------------------------------------

/// Kapsama testinde tekrar sayısı (plan, Görev 10 Step 2).
const TEKRAR: u32 = 400;
/// Kapsama testinde referans atama sayısı (`Analiz::b_ile`; yalnızca test modu).
const B_TEST: u32 = 999;
/// Kapsama eşiği: 0,95 − 3·√(0,95·0,05/400) = 0,9173 (plan, Görev 10 Step 2).
const KAPSAMA_ESIGI: f64 = 0.9173;
/// Kapsama üst sınırı: 0,95 + 3·√(0,95·0,05/400) = 0,9827 ≈ 0,983 (proje sahibi, 21 Aralık 2026;
/// Görev 10b). Aralıkları gereksiz genişleten bir hatayı yakalar.
const KAPSAMA_UST_SINIRI: f64 = 0.9827;
/// Izgara nokta sayısı (plan, Görev 10 Step 1).
const IZGARA: usize = 100_000;

/// Kapsama tekrarının atama tohumu: Görev 10 tasarımının tohumu (20261220) + r.
const ATAMA_TOHUMU: u64 = 20_261_220;
/// Sonuç tohumları: birinci senaryoda 100000 + r, ikincide 200000 + r.
const SONUC_TOHUMU_SABIT: u64 = 100_000;
const SONUC_TOHUMU_AYRILMALI: u64 = 200_000;
/// Kapsama tasarımında sonucun standart sapması (Görev 8c'deki Görev 10 satırlarıyla aynı).
const SD: f64 = 4.0;
/// İkinci senaryoda tabaka başına ayrılma olasılığı (A, B); gruptan bağımsız.
const AYRILMA_A: f64 = 0.10;
const AYRILMA_B: f64 = 0.75;

/// Ön çekim bitene kadar ilerletilmiş analiz.
fn kurulu(xlsx: &[u8], ist: AnalizIstegi) -> Analiz {
    let mut a = Analiz::kur(xlsx, ist).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    assert!(a.on_cekim().durum().kabul > 0, "ön çekimde kabul yok");
    a
}

fn json(s: &AnalizSonucu) -> String {
    serde_json::to_string(s).unwrap()
}

/// `tabakali-600`, Görev 8'deki yapılandırmayla (100/100, sabit tohum).
fn tabakali_600() -> Vec<u8> {
    let b = senaryolar::testdata("tabakali-600.xlsx");
    let roller = [
        Id,
        Numeric,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Stratum,
        Unused,
    ];
    let c = senaryolar::yapilandirma(&b, "Sheet1", &roller, 100, 100, TOHUM);
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

/// Sayı sonucu: 50 + 2·gürültü + τ·W; atanmayanlar boş (Görev 8 `etki_bulunur` gibi).
fn sayi_sonucu(xlsx: &[u8], tau_etki: f64, tohum: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    sonuc_ekle(xlsx, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        match g {
            G::Deney => Some(e + tau_etki),
            G::Kontrol => Some(e),
            G::Atanmadi => None,
        }
    })
}

// ---------------------------------------------------------------------------------------------
// Test modu: B = b
// ---------------------------------------------------------------------------------------------

/// `b_ile(10 000)`, ürün akışının (`blok` 0..100 + `bitir`) sonucunu bayt bayt verir; `b_ile(999)`
/// aynı akışın ilk 999 kaydını kullanır.
#[test]
fn b_ile_tam_b_bitir_ile_ayni() {
    let x = sayi_sonucu(&ornek_kucuk(), 1.5, 21);
    let a = kurulu(&x, istek());
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    let ilk_999: Vec<CekimKaydi> = bloklar
        .iter()
        .flat_map(|b| b.kayitlar.iter().cloned())
        .take(999)
        .collect();
    let urun = a.bitir(bloklar, 0.0).unwrap();
    let test = kurulu(&x, istek()).b_ile(10_000).unwrap();
    assert_eq!(json(&urun), json(&test));

    let s = kurulu(&x, istek()).b_ile(B_TEST).unwrap();
    assert_eq!(s.b, B_TEST);
    let e = s.etki.as_ref().unwrap();
    let p = p_degerleri(&ilk_999, e.tau, 0.0, y_epsilon(&x, &istek()));
    assert_eq!(
        e.p, p,
        "b_ile(999) ürün akışının ilk 999 kaydını kullanmalı"
    );
}

// ---------------------------------------------------------------------------------------------
// Step 1: sık ızgara
// ---------------------------------------------------------------------------------------------

/// Analiz örneğinin ε'u, akışla aynı yoldan (τ̂ → analiz örneği → Y'ler).
fn y_epsilon(xlsx: &[u8], ist: &AnalizIstegi) -> f64 {
    let d = analiz_dosyasi_oku(xlsx).unwrap();
    let t = tasarim_kur(&d).unwrap();
    let deg = sonuc_degerleri(&d, &ist.sutun, ist.tur).unwrap();
    let o = Ornek::kur(&t, &deg);
    let th = tau(&o, &t.gozlenen_deney, Kaynak::Y).unwrap();
    let maske = analiz_ornegi(&o, &th);
    let y: Vec<f64> = o
        .sonuclu
        .iter()
        .flatten()
        .filter(|&&(p, _)| maske[p as usize])
        .map(|&(_, y)| y)
        .collect();
    epsilon(&y)
}

/// Görev 8'in iki fikstüründe (ornek-kucuk, tabakali-600; τ = 5 eklenmiş sayı sonucu) gerçek
/// akışın 10 000 kaydıyla, [alt − w, üst + w] (w = üst − alt) aralığında eşit aralıklı 10⁵ τ₀
/// noktasında ve sınırların kendisiyle bir ulp dışında: p(τ₀) > α ⇔ alt ≤ τ₀ ≤ üst.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn izgara_karar_kesin_aralikla_ayni() {
    let baslangic = Instant::now();
    for (ad, taban) in [
        ("ornek-kucuk", ornek_kucuk()),
        ("tabakali-600", tabakali_600()),
    ] {
        let x = sayi_sonucu(&taban, 5.0, 11);
        let ist = istek();
        let a = kurulu(&x, ist.clone());
        let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
        let kayitlar: Vec<CekimKaydi> = bloklar
            .iter()
            .flat_map(|b| b.kayitlar.iter().cloned())
            .collect();
        let s = a.bitir(bloklar, 0.0).unwrap();
        let e = s.etki.as_ref().unwrap();
        let (alt, ust) = match e.aralik {
            Some(Aralik::Sinirli { alt, ust }) => (alt, ust),
            diger => panic!("{ad}: {diger:?}"),
        };
        let eps = y_epsilon(&x, &ist);
        // Akışın p(0)'ı aynı kayıtlarla aynı.
        assert_eq!(p_degerleri(&kayitlar, e.tau, 0.0, eps), e.p, "{ad}");
        let w = ust - alt;
        let (lo, hi) = (alt - w, ust + w);
        let mut noktalar: Vec<f64> = (0..IZGARA)
            .map(|k| lo + (hi - lo) * k as f64 / (IZGARA - 1) as f64)
            .collect();
        noktalar.extend([alt, ust, alt.next_down(), ust.next_up()]);
        let (mut ic, mut dis, mut uyusmaz) = (0u32, 0u32, Vec::new());
        for &t0 in &noktalar {
            let p = p_degerleri(&kayitlar, e.tau, t0, eps).p;
            let aralikta = alt <= t0 && t0 <= ust;
            if aralikta {
                ic += 1;
            } else {
                dis += 1;
            }
            if (p > s.alfa) != aralikta {
                uyusmaz.push((t0, p));
            }
        }
        println!(
            "{ad}: τ̂ = {}, aralık = [{alt}, {ust}], {} nokta (içeride {ic}, dışarıda {dis}), \
             uyuşmayan {}",
            e.tau,
            noktalar.len(),
            uyusmaz.len()
        );
        assert!(ic > 0 && dis > 0, "{ad}");
        assert!(
            uyusmaz.is_empty(),
            "{ad}: ilk uyuşmayanlar {:?}",
            &uyusmaz[..uyusmaz.len().min(5)]
        );
    }
    println!("süre: {:.1} sn", baslangic.elapsed().as_secs_f64());
}

// ---------------------------------------------------------------------------------------------
// Step 2: kapsama
// ---------------------------------------------------------------------------------------------

/// Görev 10 tasarımına sonuç sütunu ekler: Y = 50 + SD·gürültü + 0,5·k + τ·W (k: A'da 0, B'de 1).
/// `ayrilma` verilirse her kişinin sonucu, tabakasının olasılığıyla gruptan bağımsız boş kalır.
fn kapsama_dosyasi(r: u32, sonuc_tohumu: u64, ayrilma: Option<(f64, f64)>) -> Vec<u8> {
    let taban = kapsama_tasarimi::tasarim(ATAMA_TOHUMU + u64::from(r));
    let mut g = ChaCha20Rng::seed_from_u64(sonuc_tohumu + u64::from(r));
    sonuc_ekle(&taban, |_, grup, tabaka| {
        let e = 50.0 + SD * gurultu(&mut g);
        let u = tekduze(&mut g);
        let (k, oran) = match tabaka {
            "A" => (0.0, ayrilma.map_or(0.0, |a| a.0)),
            "B" => (1.0, ayrilma.map_or(0.0, |a| a.1)),
            diger => panic!("beklenmeyen tabaka {diger}"),
        };
        let w = match grup {
            G::Deney => kapsama_tasarimi::TAU,
            G::Kontrol => 0.0,
            G::Atanmadi => panic!("Görev 10 tasarımında herkes atanır"),
        };
        (u >= oran).then_some(e + 0.5 * k + w)
    })
}

/// (kapsanan, tekrar, `TumGercek` aralık, en az bir tabakası düşen tekrar).
fn kapsama(sonuc_tohumu: u64, ayrilma: Option<(f64, f64)>) -> (u32, u32, u32, u32) {
    let (mut kapsanan, mut tum, mut dusen) = (0u32, 0u32, 0u32);
    for r in 0..TEKRAR {
        let x = kapsama_dosyasi(r, sonuc_tohumu, ayrilma);
        let s = kurulu(&x, istek()).b_ile(B_TEST).unwrap();
        assert_eq!(s.b, B_TEST);
        let e = s
            .etki
            .as_ref()
            .unwrap_or_else(|| panic!("tekrar {r}: τ̂ tanımsız"));
        let ic = match e.aralik {
            Some(Aralik::Sinirli { alt, ust }) => {
                alt <= kapsama_tasarimi::TAU && kapsama_tasarimi::TAU <= ust
            }
            Some(Aralik::TumGercek) => {
                tum += 1;
                true
            }
            None => panic!("tekrar {r}: sayı sonucunda aralık yok"),
        };
        kapsanan += u32::from(ic);
        dusen += u32::from(s.tabakalar.iter().any(|t| t.dustu));
    }
    (kapsanan, TEKRAR, tum, dusen)
}

/// Kapsama oranının %95 Clopper–Pearson aralığını yazar; oranın iki sınırın içinde olduğunu
/// denetler: 0,9173 ≤ oran ≤ 0,9827.
fn kapsama_denetle(k: u32, n: u32) {
    let oran = f64::from(k) / f64::from(n);
    let (alt, ust) = clopper_pearson(u64::from(k), u64::from(n));
    println!("  Clopper–Pearson %95: [{alt:.4}; {ust:.4}]");
    assert!(oran >= KAPSAMA_ESIGI, "kapsama {oran} < {KAPSAMA_ESIGI}");
    assert!(
        oran <= KAPSAMA_UST_SINIRI,
        "kapsama {oran} > {KAPSAMA_UST_SINIRI}"
    );
}

/// Sabit etki τ = 2, ayrılma yok: %95 aralığın kapsama oranı 0,9173 ile 0,9827 arasında.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn kapsama_sabit_etki() {
    let baslangic = Instant::now();
    let (k, n, tum, dusen) = kapsama(SONUC_TOHUMU_SABIT, None);
    let oran = f64::from(k) / f64::from(n);
    println!(
        "kapsama (sabit etki): {k}/{n} = {oran:.4}; TumGercek {tum}; düşen tabakalı {dusen}; \
         B = {B_TEST}; süre {:.1} sn",
        baslangic.elapsed().as_secs_f64()
    );
    kapsama_denetle(k, n);
}

/// Aynı tasarım; ayrılma gruptan bağımsız, tabakaya göre değişir (A %10, B %75). Tekrarların bir
/// kısmında gözlenen atamada B tabakası düşer; düşen tabakalı tekrar sayısı ≥ 1 olmalıdır.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn kapsama_ayrilmali() {
    let baslangic = Instant::now();
    let (k, n, tum, dusen) = kapsama(SONUC_TOHUMU_AYRILMALI, Some((AYRILMA_A, AYRILMA_B)));
    let oran = f64::from(k) / f64::from(n);
    println!(
        "kapsama (ayrılmalı, A %{:.0}, B %{:.0}): {k}/{n} = {oran:.4}; TumGercek {tum}; \
         düşen tabakalı tekrar {dusen}; B = {B_TEST}; süre {:.1} sn",
        AYRILMA_A * 100.0,
        AYRILMA_B * 100.0,
        baslangic.elapsed().as_secs_f64()
    );
    assert!(dusen >= 1, "hiçbir tekrarda tabaka düşmedi");
    kapsama_denetle(k, n);
}

// ---------------------------------------------------------------------------------------------
// Step 3: işçi sayısı
// ---------------------------------------------------------------------------------------------

/// 100 blok `std::thread` ile w işçiye dağıtılır (blok i, işçi i mod w); işçiler blokları kendi
/// sıralarıyla döner, bloklar dizine göre yerleştirilip `bitir`'e verilir.
fn isciyle(xlsx: &[u8], ist: AnalizIstegi, w: u32) -> String {
    let a = kurulu(xlsx, ist);
    let mut yer: Vec<Option<BlokSonucu>> = (0..100).map(|_| None).collect();
    std::thread::scope(|kapsam| {
        let a = &a;
        let isciler: Vec<_> = (0..w)
            .map(|j| {
                kapsam.spawn(move || {
                    (0..100u32)
                        .filter(|i| i % w == j)
                        .map(|i| a.blok(i))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        // Sondan başa toplanır: birleştirme sırası işçi sırasına bağlı olmamalı.
        for isci in isciler.into_iter().rev() {
            for b in isci.join().unwrap() {
                let i = b.i as usize;
                assert!(yer[i].is_none(), "blok {i} iki kez");
                yer[i] = Some(b);
            }
        }
    });
    let bloklar: Vec<BlokSonucu> = yer.into_iter().map(Option::unwrap).collect();
    json(&a.bitir(bloklar, 0.0).unwrap())
}

/// `bitir`'in `AnalizSonucu` JSON'u 1, 2, 3 ve 8 işçide bayt bayt aynıdır. Senaryolar: R
/// doğrulamasının `bos_tabaka`'sı (tabakalı, kısmi düşme, ayrılma) ve `kucuk`'u (her zaman uç
/// atamalar, bütün gerçek sayılar aralığı).
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn isci_sayisi_ayni_sonuc() {
    let senaryolar = analiz_senaryolar::tumu();
    for ad in ["bos_tabaka", "kucuk"] {
        let sen = senaryolar.iter().find(|s| s.ad == ad).unwrap();
        let tek = isciyle(&sen.xlsx, sen.istek.clone(), 1);
        for w in [2, 3, 8] {
            let cok = isciyle(&sen.xlsx, sen.istek.clone(), w);
            assert!(
                tek == cok,
                "{ad}: {w} işçinin sonucu tek işçininkinden farklı"
            );
        }
        println!("{ad}: 1, 2, 3 ve 8 işçide JSON aynı ({} bayt)", tek.len());
    }
}
