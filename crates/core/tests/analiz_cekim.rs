//! Analiz modu, Görev 3: koşullu referans çekici, ön çekim ve süre tahmini (sentetik veri).
//!
//! Tasarımlar test içinde kurulur: sentetik girdi atanır, sonuç dosyası yazılır, Görev 2'nin
//! `tasarim_kur`'uyla yeniden üretilir. Çekici tasarımı yalnızca okur.
//!
//! Bir bölünme (split), atananların Deney ve Kontrol arasındaki bir dağılımıdır; tabaka başına
//! Deney sayısı gözlenen n_T,s'dir. Çekicinin çıktısı `deney_mi()`'dir (persons sırası): atanan
//! ve Deney olmayan kişi Kontrol'dür, atanmayan kişi hiçbir gruba girmez.

mod ortak;

use std::collections::{HashMap, HashSet};

use equiset_core::Role::{Id, Numeric, Stratum, Unused};
use equiset_core::analiz::cekim::{m_bolunme, m_dizilerden};
use equiset_core::analiz::{
    AnalizDosyasi, AnalizHatasi, KosulluCekici, ON_CEKIM_DENEME, ON_CEKIM_KABUL, OnCekim,
    OnCekimDurumu, Tasarim, analiz_dosyasi_oku, analiz_tohumu, sure_tahmini, tasarim_kur,
};
use equiset_core::math::ki_kare_ust;
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, Dil, Grup, MissingMethod, Role, sonuc_yaz,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::Workbook;

/// Sentetik bir kişi: iki sayı (X, Z) ve isteğe bağlı tabaka etiketi.
struct Kisi {
    x: f64,
    z: f64,
    tabaka: Option<&'static str>,
}

fn kisi(x: f64, z: f64) -> Kisi {
    Kisi { x, z, tabaka: None }
}

fn tabakali(x: f64, z: f64, t: &'static str) -> Kisi {
    Kisi {
        x,
        z,
        tabaka: Some(t),
    }
}

/// Girdiyi yazar, atar, sonuç dosyasını yazar ve tasarımı yeniden üretir. `dengelensin` yanlışsa
/// X ve Z kullanılmaz (k = 0, r = 0).
fn tasarim_kur_kisiler(
    kisiler: &[Kisi],
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    tohum: u64,
    dengelensin: bool,
) -> Tasarim {
    let (girdi, config) = girdi_ve_yapilandirma(kisiler, n_t, n_c, p_a, tohum, dengelensin);
    tasarim_ve_dosya(&girdi, config).0
}

/// Atar, sonuç dosyasını yazar, okur ve tasarımı yeniden üretir.
fn tasarim_ve_dosya(girdi: &[u8], config: AllocationConfig) -> (Tasarim, AnalizDosyasi) {
    let mut a = Allocator::new(girdi, config).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let xlsx = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let d = analiz_dosyasi_oku(&xlsx).unwrap_or_else(|e| panic!("{e}"));
    let t = tasarim_kur(&d).unwrap_or_else(|e| panic!("{e}"));
    (t, d)
}

/// Sentetik girdi dosyası ve yapılandırması.
fn girdi_ve_yapilandirma(
    kisiler: &[Kisi],
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    tohum: u64,
    dengelensin: bool,
) -> (Vec<u8>, AllocationConfig) {
    let tabakali = kisiler.iter().any(|k| k.tabaka.is_some());
    let mut basliklar = vec!["Kimlik", "X", "Z"];
    let sayi = if dengelensin { Numeric } else { Unused };
    let mut roller: Vec<Role> = vec![Id, sayi, sayi];
    if tabakali {
        basliklar.push("Tabaka");
        roller.push(Stratum);
    }
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Veri").unwrap();
    for (c, h) in basliklar.iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for (i, k) in kisiler.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_number(r, 1, k.x).unwrap();
        ws.write_number(r, 2, k.z).unwrap();
        if let Some(t) = k.tabaka {
            ws.write_string(r, 3, t).unwrap();
        }
    }
    let girdi = wb.save_to_buffer().unwrap();
    let adlar: Vec<String> = basliklar.iter().map(|s| s.to_string()).collect();
    let config = AllocationConfig {
        input_name: "cekim.xlsx".into(),
        sheet: "Veri".into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&adlar, &roller),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        alfa: Alfa::A05,
        missing: MissingMethod::ExcludeRows,
        seed: tohum,
        created_at_unix_ms: 0,
        dil: Dil::Tr,
    };
    (girdi, config)
}

// Senaryolar. Değerler sentetiktir; |K| ≥ 15 olacak biçimde seçildi (proje sahibi, 20 Aralık 2026).

/// Senaryo A: 10 kişi, tek tabaka, 5 deney, 5 kontrol, hepsi atanır; C(10, 5) = 252 bölünme.
fn senaryo_a() -> Tasarim {
    let k = [
        kisi(1.0, 0.0),
        kisi(2.0, 1.0),
        kisi(2.0, 0.0),
        kisi(3.0, 1.0),
        kisi(3.0, 0.0),
        kisi(3.0, 1.0),
        kisi(4.0, 0.0),
        kisi(4.0, 1.0),
        kisi(5.0, 0.0),
        kisi(7.0, 0.0),
    ];
    tasarim_kur_kisiler(&k, 5, 5, P_A_A, TOHUM_A, true)
}
const P_A_A: AcceptanceProb = AcceptanceProb::P05;
const TOHUM_A: u64 = 20_261_220;

/// Senaryo B: liste 12 kişi, atanan 10 (5 deney, 5 kontrol), 2 kişi "Atanmadı"; atananların
/// C(10, 5) = 252 bölünmesi.
fn senaryo_b() -> Tasarim {
    let k = [
        kisi(1.0, 1.0),
        kisi(2.0, 0.0),
        kisi(2.0, 1.0),
        kisi(3.0, 0.0),
        kisi(3.0, 1.0),
        kisi(3.0, 0.0),
        kisi(4.0, 1.0),
        kisi(4.0, 0.0),
        kisi(4.0, 1.0),
        kisi(5.0, 0.0),
        kisi(5.0, 1.0),
        kisi(6.0, 0.0),
    ];
    tasarim_kur_kisiler(&k, 5, 5, P_A_B, TOHUM_B, true)
}
const P_A_B: AcceptanceProb = AcceptanceProb::P05;
const TOHUM_B: u64 = 7_031;

/// Senaryo C: iki tabaka (her biri 6 kişi), 6 deney, 6 kontrol; tabaka başına 3 + 3;
/// C(6, 3)² = 400 bölünme.
fn senaryo_c() -> Tasarim {
    let k = [
        tabakali(20.0, 3.0, "Sabah"),
        tabakali(26.0, 8.0, "Sabah"),
        tabakali(33.0, 1.5, "Sabah"),
        tabakali(39.0, 6.5, "Sabah"),
        tabakali(47.0, 2.0, "Sabah"),
        tabakali(58.0, 9.0, "Sabah"),
        tabakali(22.0, 7.0, "Akşam"),
        tabakali(29.0, 2.5, "Akşam"),
        tabakali(35.0, 5.0, "Akşam"),
        tabakali(43.0, 9.5, "Akşam"),
        tabakali(50.0, 4.0, "Akşam"),
        tabakali(61.0, 1.0, "Akşam"),
    ];
    tasarim_kur_kisiler(&k, 6, 6, P_A_C, TOHUM_C, true)
}
const P_A_C: AcceptanceProb = AcceptanceProb::P05;
const TOHUM_C: u64 = 4_242;

/// Bölünmenin persons sırasıyla Deney bit maskesi (≤ 64 kişi).
fn maske(deney: &[bool]) -> u64 {
    assert!(deney.len() <= 64);
    deney
        .iter()
        .enumerate()
        .filter(|(_, d)| **d)
        .fold(0u64, |m, (i, _)| m | (1u64 << i))
}

/// Tabakaların n_T,s'sine uyan bütün bölünmeler (tabaka başına kombinasyonların çarpımı).
fn butun_bolunmeler(t: &Tasarim) -> Vec<Vec<bool>> {
    let n = t.gozlenen_deney.len();
    let mut sonuc = vec![vec![false; n]];
    for (s, atanan) in t.atanan.iter().enumerate() {
        let n_t = t.sonuc.plan.tabakalar[s].n_t as usize;
        let mut kombinasyonlar: Vec<Vec<u32>> = Vec::new();
        fn sec(havuz: &[u32], k: usize, bas: usize, an: &mut Vec<u32>, cikti: &mut Vec<Vec<u32>>) {
            if an.len() == k {
                cikti.push(an.clone());
                return;
            }
            for i in bas..havuz.len() {
                an.push(havuz[i]);
                sec(havuz, k, i + 1, an, cikti);
                an.pop();
            }
        }
        sec(atanan, n_t, 0, &mut Vec::new(), &mut kombinasyonlar);
        let mut yeni = Vec::new();
        for b in &sonuc {
            for kom in &kombinasyonlar {
                let mut d = b.clone();
                for &p in kom {
                    d[p as usize] = true;
                }
                yeni.push(d);
            }
        }
        sonuc = yeni;
    }
    sonuc
}

/// Kabul edilebilir küme K: M ≤ a olan bölünmeler. M, `m_hesapla` ile, bölünmenin dosya
/// sırasıyla hesaplanır (`m_bolunme`). Çekici M'yi karıştırma sırasıyla hesaplar (spec §5.7). A, B
/// ve C'nin verisi diyadiktir (tam sayılar, 0/1, x,5): toplamlar kesin olduğundan M sıraya bağlı
/// değildir ve K bölünme kümesi olarak iyi tanımlıdır. `esit_olasilikli` bunu her denemede
/// doğrular.
fn kabul_edilebilir(t: &Tasarim) -> HashSet<u64> {
    let a = t.sonuc.kriter.a.expect("r > 0 tasarımı");
    butun_bolunmeler(t)
        .iter()
        .filter(|d| m_bolunme(t, d) <= a)
        .map(|d| maske(d))
        .collect()
}

/// Kabulün yapısal denetimi: atanmayan Deney'e girmez; tabaka başına Deney sayısı n_T,s'dir.
fn yapisal_denetim(t: &Tasarim, deney: &[bool]) {
    assert_eq!(deney.len(), t.gozlenen_deney.len());
    let atanan: HashSet<u32> = t.atanan.iter().flatten().copied().collect();
    for (p, &d) in deney.iter().enumerate() {
        if d {
            assert!(atanan.contains(&(p as u32)), "atanmayan {p} gruba girdi");
        }
    }
    for (s, uyeler) in t.atanan.iter().enumerate() {
        let n = uyeler.iter().filter(|&&p| deney[p as usize]).count();
        assert_eq!(n as u32, t.sonuc.plan.tabakalar[s].n_t, "tabaka {s}");
        let gozlenen = uyeler
            .iter()
            .filter(|&&p| t.gozlenen_deney[p as usize])
            .count();
        assert_eq!(n, gozlenen, "tabaka {s}: n_T,s gözlenenden farklı");
    }
}

/// Eşit olasılık ve denklik testlerinin çekici arayüzü: `KosulluCekici` ve negatif kontrol
/// varyantları (Görev 3b) aynı denetimden geçer.
trait Cekici {
    fn dene(&mut self) -> bool;
    fn deney_mi(&self) -> &[bool];
    fn son_m(&self) -> f64;
}

impl Cekici for KosulluCekici<'_> {
    fn dene(&mut self) -> bool {
        KosulluCekici::dene(self)
    }
    fn deney_mi(&self) -> &[bool] {
        KosulluCekici::deney_mi(self)
    }
    fn son_m(&self) -> f64 {
        KosulluCekici::son_m(self)
    }
}

/// Plan Görev 3, `cekici_esit_olasilikli` (proje sahibi, 20 Aralık 2026). |K| × 200 kabul;
/// Denetim 1: K dışında bölünme çıkmaz; Denetim 2: ki-kare uyumu, df = |K| − 1, p ≥ 0,001.
fn esit_olasilikli(ad: &str, t: &Tasarim, beklenen_k: usize, beklenen_bolunme: usize) {
    let mut cekici = KosulluCekici::blok(t, analiz_tohumu(t.sonuc.config.seed), 0);
    let (_, _, p) = ki_kare(ad, t, &mut cekici, beklenen_k, beklenen_bolunme);
    assert!(p >= KI_KARE_ESIGI, "{ad}: p = {p}");
}

/// `esit_olasilikli`'nin sayımı ve ki-kare uyumu, verilen çekiciyle: |K| × 200 kabul; K dışında
/// bölünme çıkmadığı ve yapısal kurallar her kabulde denetlenir. `(ki-kare, df, p)` döner.
fn ki_kare(
    ad: &str,
    t: &Tasarim,
    cekici: &mut impl Cekici,
    beklenen_k: usize,
    beklenen_bolunme: usize,
) -> (f64, f64, f64) {
    let tum = butun_bolunmeler(t);
    assert_eq!(tum.len(), beklenen_bolunme, "{ad}: bölünme sayısı");
    let k_kumesi = kabul_edilebilir(t);
    assert_eq!(k_kumesi.len(), beklenen_k, "{ad}: |K|");
    assert_eq!(t.sonuc.kriter.r, 2, "{ad}: r");
    assert_eq!(t.sonuc.kriter.a, Some(ESIK_A), "{ad}: a");
    assert!(k_kumesi.len() >= 15, "{ad}: |K| < 15");
    let kabul = k_kumesi.len() * KABUL_BASINA;
    let mut sayac: HashMap<u64, u64> = HashMap::new();
    let mut deneme = 0u64;
    let mut alinan = 0usize;
    while alinan < kabul {
        deneme += 1;
        let kabul_edildi = cekici.dene();
        // Bu senaryolarda M sıraya bağlı değil: karıştırma sırasıyla M = dosya sırasıyla M.
        assert_eq!(
            cekici.son_m().to_bits(),
            m_bolunme(t, cekici.deney_mi()).to_bits(),
            "{ad}: M toplama sırasına bağlı"
        );
        if kabul_edildi {
            alinan += 1;
            let d = cekici.deney_mi();
            yapisal_denetim(t, d);
            let m = maske(d);
            assert!(k_kumesi.contains(&m), "{ad}: K dışında bölünme");
            *sayac.entry(m).or_default() += 1;
        }
    }
    let e = kabul as f64 / k_kumesi.len() as f64;
    let ki: f64 = k_kumesi
        .iter()
        .map(|m| {
            let o = *sayac.get(m).unwrap_or(&0) as f64;
            (o - e) * (o - e) / e
        })
        .sum();
    let df = (k_kumesi.len() - 1) as f64;
    let p = ki_kare_ust(ki, df);
    println!(
        "{ad}: a = {}, |K| = {}, kabul = {kabul}, deneme = {deneme}, ki-kare = {ki:.4}, df = {df}, p = {p:.6}",
        t.sonuc.kriter.a.unwrap(),
        k_kumesi.len()
    );
    (ki, df, p)
}

/// Bölünme başına ortalama kabul sayısı.
const KABUL_BASINA: usize = 200;
/// Ki-kare uyum testinin kabul eşiği.
const KI_KARE_ESIGI: f64 = 0.001;

#[test]
fn cekici_esit_olasilikli() {
    // A: p_a = 0,05; a ve |K| aşağıda; kabul = |K| × 200.
    esit_olasilikli("A (10 kişi, tek tabaka)", &senaryo_a(), K_A, 252);
}

#[test]
fn cekici_esit_olasilikli_atanmayanli() {
    esit_olasilikli("B (12 kişi, 10 atanan)", &senaryo_b(), K_B, 252);
}

#[test]
fn cekici_esit_olasilikli_tabakali() {
    esit_olasilikli("C (iki tabaka)", &senaryo_c(), K_C, 400);
}

// Boyutlandırma (proje sahibi, 20 Aralık 2026; ilk çalıştırmada bulundu ve sabitlendi). Üç
// senaryoda da p_a = 0,05, r = 2 (X ve Z), eşik a = χ²₀,₀₅(2) = 0.10258658877510107. Kabul
// sayısı |K| × 200; bölünme başına ortalama 200. Sonuçlar (sabit tohum, belirlenimci):
// - A: 252 bölünme, |K| = 16, kabul 3.200, deneme 51.667; ki-kare 13.29, df 15, p = 0.5799.
// - B: 252 bölünme, |K| = 38, kabul 7.600, deneme 50.142; ki-kare 27.55, df 37, p = 0.8707.
// - C: 400 bölünme, |K| = 18, kabul 3.600, deneme 80.165; ki-kare 11.16, df 17, p = 0.8481.
/// Senaryo A'nın kabul edilebilir bölünme sayısı.
const K_A: usize = 16;
/// Senaryo B'nin kabul edilebilir bölünme sayısı.
const K_B: usize = 38;
/// Senaryo C'nin kabul edilebilir bölünme sayısı.
const K_C: usize = 18;
/// Üç senaryonun eşiği a (p_a = 0,05, r = 2).
const ESIK_A: f64 = 0.102_586_588_775_101_07;

#[test]
fn senaryo_b_iki_kisi_atanmadi() {
    let t = senaryo_b();
    let atanmadi = t
        .sonuc
        .atama
        .gruplar
        .iter()
        .filter(|&&g| g == Grup::Atanmadi)
        .count();
    assert_eq!(atanmadi, 2);
    assert_eq!(t.sonuc.plan.tabakalar.len(), 1);
    let c = senaryo_c();
    assert_eq!(c.sonuc.plan.tabakalar.len(), 2);
    for tb in &c.sonuc.plan.tabakalar {
        assert_eq!((tb.n_t, tb.n_c), (3, 3));
    }
}

#[test]
fn cekici_atananlari_degistirmez() {
    for t in [senaryo_b(), senaryo_c()] {
        let mut c = KosulluCekici::blok(&t, analiz_tohumu(1), 3);
        let mut kabul = 0;
        for _ in 0..2_000 {
            if c.dene() {
                kabul += 1;
                yapisal_denetim(&t, c.deney_mi());
            }
        }
        assert!(kabul > 10, "{kabul}");
    }
}

#[test]
fn cekici_m_tasarimla_ayni() {
    for t in [senaryo_a(), senaryo_b(), senaryo_c()] {
        let a = t.sonuc.kriter.a.unwrap();
        let mut c = KosulluCekici::blok(&t, analiz_tohumu(9), 0);
        let mut kabul = 0;
        for _ in 0..2_000 {
            let k = c.dene();
            // Bağımsız `m_hesapla` çağrısı, çekicinin karıştırma sırasıyla (yeni tampon).
            let diziler = c.diziler().to_vec();
            let m = m_dizilerden(&t, &diziler);
            assert_eq!(c.son_m().to_bits(), m.to_bits());
            assert_eq!(k, m <= a);
            // `deney_mi` dizilerle tutarlı: her tabakada ilk n_T,s konum Deney.
            for (s, dizi) in diziler.iter().enumerate() {
                let nt = t.sonuc.plan.tabakalar[s].n_t as usize;
                for (konum, &p) in dizi.iter().enumerate() {
                    assert_eq!(c.deney_mi()[p as usize], konum < nt);
                }
            }
            kabul += u32::from(k);
        }
        assert!(kabul > 10, "{kabul}");
    }
}

/// Sabit tohumlu sentetik üreteç (SplitMix64) ile diyadik olmayan, 4 ondalıklı değerler
/// (ör. 37,1234): toplamları kayan noktada kesin değildir, M toplama sırasına bağlıdır.
fn ondalikli_kisiler(n: usize, tohum: u64, tabakalar: &[&'static str]) -> Vec<Kisi> {
    let mut durum = tohum;
    let mut sonraki = move || {
        durum = durum.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = durum;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let dort = |v: f64| (v * 1e4).round() / 1e4;
    (0..n)
        .map(|i| Kisi {
            x: dort(20.0 + 45.0 * sonraki()),
            z: dort(0.1 + 9.8 * sonraki()),
            tabaka: (!tabakalar.is_empty()).then(|| tabakalar[i % tabakalar.len()]),
        })
        .collect()
}

/// Plan Görev 3 düzeltme turu 1, denklik testi: m = N bir tasarımda çekici, tasarımın kendi
/// akışıyla (atama tohumu, `Akis::Cekim`) çalıştırılınca `Allocator`'ın çekimleriyle aynı kabul
/// sırasını, aynı bölünmeleri ve aynı M bitlerini verir. İlk kabul, gözlenen atamadır: çekim
/// sırası ve M Parametreler'dekiyle bit düzeyinde aynı. Veri ondalıklıdır (diyadik değil).
fn denklik(ad: &str, kisiler: &[Kisi], n_t: u32, n_c: u32, tohum: u64) {
    let f = denklik_karsilastir(ad, kisiler, n_t, n_c, tohum, false);
    assert_eq!(
        f.kabul_farki, 0,
        "{ad}: kabul farklı (ilk: {:?})",
        f.ilk_fark
    );
    assert_eq!(f.m_farki, 0, "{ad}: M farklı (ilk: {:?})", f.ilk_fark);
    assert_eq!(
        f.bolunme_farki, 0,
        "{ad}: bölünme farklı (ilk: {:?})",
        f.ilk_fark
    );
    assert!(f.ilk_kabul_gozlenen, "{ad}: gözlenen");
    assert!(f.ilk_kabul_m_parametreler, "{ad}: gözlenen M, Parametreler");
    assert_eq!(f.ilk_kabul, Some(f.parametre_cekim), "{ad}: ilk kabul");
    assert!(f.kabul > 10, "{ad}: {}", f.kabul);
    // Veri toplama sırasını gerçekten sınıyor: dosya sırasıyla M bazı çekimlerde farklı.
    assert!(f.sira_farki > 0, "{ad}: veri sıraya duyarsız");
}

/// Denklik karşılaştırmasının sayımları (her çekimde çekici ile `Allocator` karşılaştırılır).
struct Farklar {
    /// Kabul kararı farklı çekim sayısı.
    kabul_farki: u32,
    /// M bitleri farklı çekim sayısı.
    m_farki: u32,
    /// Bölünmesi farklı çekim sayısı.
    bolunme_farki: u32,
    /// İlk farklı çekim (kabul, M ya da bölünme).
    ilk_fark: Option<u64>,
    /// Bölünmenin dosya sırasıyla M'si tasarımın M'sinden farklı çekim sayısı.
    sira_farki: u32,
    /// Çekicinin kabul sayısı.
    kabul: u32,
    /// Çekicinin ilk kabulünün çekim sırası.
    ilk_kabul: Option<u64>,
    /// İlk kabulde bölünme gözlenen atama mı.
    ilk_kabul_gozlenen: bool,
    /// İlk kabulde M, Parametreler'deki M ile bit düzeyinde aynı mı.
    ilk_kabul_m_parametreler: bool,
    /// Parametreler'deki çekim sırası.
    parametre_cekim: u64,
}

/// Denklik karşılaştırması: `dosya_sirasi` ise çekici, M'yi eski dosya sırasıyla toplayan
/// negatif kontrol varyantıdır ([`DosyaSirasiCekici`]).
fn denklik_karsilastir(
    ad: &str,
    kisiler: &[Kisi],
    n_t: u32,
    n_c: u32,
    tohum: u64,
    dosya_sirasi: bool,
) -> Farklar {
    let (girdi, config) =
        girdi_ve_yapilandirma(kisiler, n_t, n_c, AcceptanceProb::P05, tohum, true);
    let (t, d) = tasarim_ve_dosya(&girdi, config.clone());
    let atanan: usize = t.atanan.iter().map(Vec::len).sum();
    assert_eq!(atanan, t.gozlenen_deney.len(), "{ad}: m = N değil");
    let mut a = Allocator::new(&girdi, config).unwrap();
    let esik = a.kriter().a;
    assert!(esik.is_some(), "{ad}: r > 0 olmalı");
    let dogru = KosulluCekici::tasarim_akisiyla(&t);
    let mut c: Box<dyn Cekici + '_> = if dosya_sirasi {
        Box::new(DosyaSirasiCekici {
            c: dogru,
            t: &t,
            son_m: f64::NAN,
        })
    } else {
        Box::new(dogru)
    };
    let mut f = Farklar {
        kabul_farki: 0,
        m_farki: 0,
        bolunme_farki: 0,
        ilk_fark: None,
        sira_farki: 0,
        kabul: 0,
        ilk_kabul: None,
        ilk_kabul_gozlenen: false,
        ilk_kabul_m_parametreler: false,
        parametre_cekim: d.parametreler.atama.cekim,
    };
    for cekim in 1..=DENKLIK_CEKIM {
        let m_tasarim = a.cekim_m();
        let gruplar = a.cekim_gruplari();
        let k_tasarim = esik.is_none_or(|e| m_tasarim <= e);
        let k = c.dene();
        let deney: Vec<bool> = gruplar.iter().map(|&g| g == Grup::Deney).collect();
        let farklar = [
            (k != k_tasarim, &mut f.kabul_farki),
            (c.son_m().to_bits() != m_tasarim.to_bits(), &mut f.m_farki),
            (c.deney_mi() != &deney[..], &mut f.bolunme_farki),
        ];
        let mut fark = false;
        for (var, sayac) in farklar {
            if var {
                *sayac += 1;
                fark = true;
            }
        }
        if fark && f.ilk_fark.is_none() {
            f.ilk_fark = Some(cekim);
        }
        if m_bolunme(&t, c.deney_mi()).to_bits() != m_tasarim.to_bits() {
            f.sira_farki += 1;
        }
        if k {
            f.kabul += 1;
            if f.ilk_kabul.is_none() {
                f.ilk_kabul = Some(cekim);
                f.ilk_kabul_gozlenen = c.deney_mi() == &t.gozlenen_deney[..];
                f.ilk_kabul_m_parametreler =
                    c.son_m().to_bits() == d.parametreler.atama.m.to_bits();
            }
        }
    }
    println!(
        "{ad}{}: {DENKLIK_CEKIM} çekim, {} kabul, ilk kabul {:?} (Parametreler {}), M'si farklı çekim {}, kabulü farklı çekim {}, bölünmesi farklı çekim {}, dosya sırasıyla M'si farklı çekim {}",
        if dosya_sirasi {
            " [dosya sırası varyantı]"
        } else {
            ""
        },
        f.kabul,
        f.ilk_kabul,
        f.parametre_cekim,
        f.m_farki,
        f.kabul_farki,
        f.bolunme_farki,
        f.sira_farki
    );
    f
}

/// Denklik testindeki çekim sayısı.
const DENKLIK_CEKIM: u64 = 3_000;

#[test]
fn cekici_tasarimla_denk_tabakasiz() {
    denklik(
        "tabakasız (16 kişi, 8/8)",
        &ondalikli_kisiler(16, 0x5EED_0001, &[]),
        8,
        8,
        TOHUM_DENKLIK,
    );
}

#[test]
fn cekici_tasarimla_denk_tabakali() {
    denklik(
        "tabakalı (2 × 10 kişi, 5/5)",
        &ondalikli_kisiler(20, 0x5EED_0002, &["Sabah", "Akşam"]),
        10,
        10,
        TOHUM_DENKLIK,
    );
}

/// Denklik testlerinin atama tohumu.
const TOHUM_DENKLIK: u64 = 31_415;

// --- Negatif kontroller (Görev 3b; proje sahibi, 20 Aralık 2026) ---
//
// Bozulmuş çekici varyantları yalnızca bu test dosyasındadır (test-helpers ile derlenen
// `KosulluCekici::tasarim_akisiyla` ve `m_bolunme`'yi kullanır); ürün kodu değişmez. Her biri,
// doğru çekiciyle geçen testin bu kusuru gerçekten yakaladığını gösterir.

/// Bilerek yanlı çekici: gözlenen bölünmeyi (K'de) iki kat sık verir. Doğru çekici gözlenen
/// bölünmeyi kabul ettiğinde, bir sonraki `dene` çekim yapmadan aynı bölünmeyi bir kez daha
/// kabul eder.
struct YanliCekici<'a> {
    c: KosulluCekici<'a>,
    hedef: &'a [bool],
    tekrar: bool,
}

impl Cekici for YanliCekici<'_> {
    fn dene(&mut self) -> bool {
        if self.tekrar {
            self.tekrar = false;
            return true;
        }
        let k = self.c.dene();
        if k && self.c.deney_mi() == self.hedef {
            self.tekrar = true;
        }
        k
    }
    fn deney_mi(&self) -> &[bool] {
        self.c.deney_mi()
    }
    fn son_m(&self) -> f64 {
        self.c.son_m()
    }
}

/// M'yi eski sabit dosya sırasıyla toplayan çekici: karıştırma doğru çekicininkiyle aynıdır;
/// M, her tabakada önce Deney'dekiler, sonra Kontrol'dekiler, ikisi de dosya sırasıyla toplanarak
/// hesaplanır (`m_bolunme`) ve kabul bu M'ye göre verilir.
struct DosyaSirasiCekici<'a> {
    c: KosulluCekici<'a>,
    t: &'a Tasarim,
    son_m: f64,
}

impl Cekici for DosyaSirasiCekici<'_> {
    fn dene(&mut self) -> bool {
        self.c.dene();
        let m = m_bolunme(self.t, self.c.deney_mi());
        self.son_m = m;
        self.t.sonuc.kriter.r == 0 || self.t.sonuc.kriter.a.is_none_or(|a| m <= a)
    }
    fn deney_mi(&self) -> &[bool] {
        self.c.deney_mi()
    }
    fn son_m(&self) -> f64 {
        self.son_m
    }
}

/// Negatif kontrol 1: yanlı çekiciyle eşit olasılık testinin üç senaryosu (aynı tohumlar, aynı
/// kabul sayıları) p < 0,001 verir.
#[test]
fn negatif_kontrol_yanli_cekici_esit_olasilik() {
    let senaryolar: [(&str, Tasarim, usize, usize); 3] = [
        ("A (10 kişi, tek tabaka) [yanlı]", senaryo_a(), K_A, 252),
        ("B (12 kişi, 10 atanan) [yanlı]", senaryo_b(), K_B, 252),
        ("C (iki tabaka) [yanlı]", senaryo_c(), K_C, 400),
    ];
    for (ad, t, k, bolunme) in &senaryolar {
        let mut c = YanliCekici {
            c: KosulluCekici::blok(t, analiz_tohumu(t.sonuc.config.seed), 0),
            hedef: &t.gozlenen_deney,
            tekrar: false,
        };
        let (ki, df, p) = ki_kare(ad, t, &mut c, *k, *bolunme);
        println!("{ad}: negatif kontrol ki-kare = {ki:.4}, df = {df}, p = {p:.3e}");
        assert!(
            p < NEGATIF_KONTROL_ESIGI,
            "{ad}: yanlılık yakalanmadı, p = {p}"
        );
    }
}

/// Negatif kontrolün eşiği: yanlı çekicide p bunun altında kalmalı.
const NEGATIF_KONTROL_ESIGI: f64 = 0.001;

/// Negatif kontrol 2: M'yi dosya sırasıyla toplayan çekiciyle denklik karşılaştırması M farkını
/// yakalar. Bölünmeler aynı kalır (karıştırma aynı); farklı M veren çekim sayısı plandaki
/// değerdir.
#[test]
fn negatif_kontrol_dosya_sirasi_denklik() {
    let durumlar: [(&str, Vec<Kisi>, u32, u32, u32); 2] = [
        (
            "tabakasız (16 kişi, 8/8)",
            ondalikli_kisiler(16, 0x5EED_0001, &[]),
            8,
            8,
            2_391,
        ),
        (
            "tabakalı (2 × 10 kişi, 5/5)",
            ondalikli_kisiler(20, 0x5EED_0002, &["Sabah", "Akşam"]),
            10,
            10,
            2_476,
        ),
    ];
    for (ad, kisiler, n_t, n_c, beklenen) in &durumlar {
        let f = denklik_karsilastir(ad, kisiler, *n_t, *n_c, TOHUM_DENKLIK, true);
        assert_eq!(f.bolunme_farki, 0, "{ad}: bölünmeler aynı olmalı");
        assert_eq!(f.m_farki, *beklenen, "{ad}: M'si farklı çekim sayısı");
    }
}

fn senaryo_r_sifir() -> Tasarim {
    let k: Vec<Kisi> = (0..10).map(|i| kisi(f64::from(i), 1.0)).collect();
    tasarim_kur_kisiler(&k, 4, 4, AcceptanceProb::P001, 11, false)
}

#[test]
fn r_sifir_hep_kabul() {
    let t = senaryo_r_sifir();
    assert_eq!(t.sonuc.kriter.r, 0);
    assert_eq!(t.sonuc.kriter.a, None);
    let mut c = KosulluCekici::blok(&t, analiz_tohumu(5), 0);
    let mut farkli = HashSet::new();
    for _ in 0..1_000 {
        assert!(c.dene());
        yapisal_denetim(&t, c.deney_mi());
        farkli.insert(maske(c.deney_mi()));
    }
    assert!(farkli.len() > 1);
}

/// Bir bloğun ilk `n` denemesinin kabul dizisi ve kabul edilen bölünmeler.
fn dizi(t: &Tasarim, tohum: u64, blok: u32, n: usize) -> Vec<(bool, u64)> {
    let mut c = KosulluCekici::blok(t, tohum, blok);
    (0..n)
        .map(|_| {
            let k = c.dene();
            (k, if k { maske(c.deney_mi()) } else { 0 })
        })
        .collect()
}

#[test]
fn belirlenimci() {
    let t = senaryo_a();
    let s = analiz_tohumu(t.sonuc.config.seed);
    let a = dizi(&t, s, 0, 500);
    assert_eq!(a, dizi(&t, s, 0, 500));
    assert!(a.iter().any(|x| x.0));
    assert_ne!(a, dizi(&t, s, 1, 500));
    assert_ne!(a, dizi(&t, s ^ 1, 0, 500));
}

#[test]
fn on_cekim_durur() {
    // r = 0: her deneme kabul; 100 kabulde durur. Adımlar azami deneme sayısına uyar.
    let t = senaryo_r_sifir();
    let mut o = OnCekim::new(&t, analiz_tohumu(5));
    let d = o.step(30);
    assert_eq!(
        d,
        OnCekimDurumu {
            deneme: 30,
            kabul: 30,
            bitti: false
        }
    );
    let d = o.step(u32::MAX);
    assert_eq!(
        d,
        OnCekimDurumu {
            deneme: ON_CEKIM_KABUL,
            kabul: ON_CEKIM_KABUL,
            bitti: true
        }
    );
    assert_eq!(o.step(10), d, "bittikten sonra çekim yapılmaz");

    // Hiç kabul yok: 100.000 denemede durur; süre tahmini `AnalizOnCekimKabulYok` verir.
    let mut hic = senaryo_a();
    hic.sonuc.kriter.a = Some(-1.0);
    let mut o = OnCekim::new(&hic, analiz_tohumu(5));
    let mut d = o.step(40_000);
    assert!(!d.bitti);
    while !d.bitti {
        d = o.step(40_000);
    }
    assert_eq!(
        d,
        OnCekimDurumu {
            deneme: ON_CEKIM_DENEME,
            kabul: 0,
            bitti: true
        }
    );
    assert!(matches!(
        sure_tahmini(&d, 4.4, 1),
        Err(AnalizHatasi::AnalizOnCekimKabulYok {
            deneme: ON_CEKIM_DENEME
        })
    ));
}

#[test]
fn on_cekim_belirlenimci_ve_blok_akisindan_ayri() {
    let t = senaryo_a();
    let s = analiz_tohumu(t.sonuc.config.seed);
    let calistir = || {
        let mut o = OnCekim::new(&t, s);
        o.step(u32::MAX)
    };
    let d = calistir();
    assert!(d.bitti);
    assert_eq!(d, calistir());
    // Ön çekim kendi akışıyla çeker: ilk 500 denemedeki birikimli kabul dizisi blok 0'ınkinden
    // farklıdır.
    let mut on = OnCekim::new(&t, s);
    let mut ilk = Vec::new();
    for _ in 0..500 {
        ilk.push(on.step(1).kabul);
    }
    let mut b = KosulluCekici::blok(&t, s, 0);
    let mut blok_ilk = Vec::new();
    let mut k = 0;
    for _ in 0..500 {
        k += u64::from(b.dene());
        blok_ilk.push(k);
    }
    assert_ne!(ilk, blok_ilk);
}

fn durum(deneme: u64, kabul: u64) -> OnCekimDurumu {
    OnCekimDurumu {
        deneme,
        kabul,
        bitti: true,
    }
}

#[test]
fn sure_aralik() {
    // 40 kabul / 100.000 deneme, 4,4 sn: nokta yok, aralık Clopper–Pearson'dan.
    let s = sure_tahmini(&durum(100_000, 40), 4.4, 1).unwrap();
    assert_eq!(s.kabul_orani, 40.0 / 100_000.0);
    assert_eq!(s.tek_cekirdek.nokta_sn, None);
    assert!(s.tek_cekirdek.alt_sn < s.tek_cekirdek.ust_sn);
    // R: binom.test(40, 100000)$conf.int = 0.00028578075975967463, 0.00054464706339974855.
    let deneme_basina = 4.4 / 100_000.0;
    let goreli = |x: f64, y: f64| (x - y).abs() <= 1e-9 * y;
    assert!(goreli(
        s.tek_cekirdek.alt_sn,
        deneme_basina * 10_000.0 / 0.000_544_647_063_399_748_6
    ));
    assert!(goreli(
        s.tek_cekirdek.ust_sn,
        deneme_basina * 10_000.0 / 0.000_285_780_759_759_674_6
    ));
    // Tek işçide paralel tahmin tek çekirdek tahminidir.
    assert_eq!(s.paralel, s.tek_cekirdek);
    // 100 kabulde nokta tahmin; alt = üst = nokta.
    let s = sure_tahmini(&durum(1_000, 100), 2.0, 1).unwrap();
    let n = s.tek_cekirdek.nokta_sn.unwrap();
    assert!(goreli(n, 2.0 / 1_000.0 * 10_000.0 / 0.1));
    assert_eq!((s.tek_cekirdek.alt_sn, s.tek_cekirdek.ust_sn), (n, n));
}

#[test]
fn sure_paralel() {
    // Tek çekirdekte 900 sn: 100 kabul / 1.000 deneme, 9 sn → (9/1000) · (10.000/0,1).
    let d = durum(1_000, 100);
    let tek = sure_tahmini(&d, 9.0, 1).unwrap();
    let dort = sure_tahmini(&d, 9.0, 4).unwrap();
    let n = tek.tek_cekirdek.nokta_sn.unwrap();
    assert!((n - 900.0).abs() < 1e-9, "{n}");
    assert!(tek.onay_gerekir, "tek çekirdekte 900 sn > 600 sn");
    assert_eq!(dort.tek_cekirdek, tek.tek_cekirdek);
    assert_eq!(dort.paralel.nokta_sn, Some(n / 4.0));
    assert_eq!(dort.paralel.alt_sn, n / 4.0);
    assert_eq!(dort.paralel.ust_sn, n / 4.0);
    assert!(!dort.onay_gerekir, "4 işçide 225 sn ≤ 600 sn");
    // Aralıkta da paralel = tek / işçi; onay paralel üst sınıra göre.
    let a1 = sure_tahmini(&durum(100_000, 40), 60.0, 1).unwrap();
    let a8 = sure_tahmini(&durum(100_000, 40), 60.0, 8).unwrap();
    assert_eq!(a8.paralel.alt_sn, a1.tek_cekirdek.alt_sn / 8.0);
    assert_eq!(a8.paralel.ust_sn, a1.tek_cekirdek.ust_sn / 8.0);
    assert_eq!(a1.onay_gerekir, a1.tek_cekirdek.ust_sn > 600.0);
    assert_eq!(a8.onay_gerekir, a8.paralel.ust_sn > 600.0);
}

#[test]
fn sure_gecen_sn_gecersiz_ic_hata() {
    for g in [f64::NAN, -1.0, -f64::MIN_POSITIVE] {
        assert!(
            matches!(
                sure_tahmini(&durum(1_000, 100), g, 1),
                Err(AnalizHatasi::IcHata(_))
            ),
            "{g}"
        );
    }
    assert!(sure_tahmini(&durum(1_000, 100), 0.0, 1).is_ok());
}

#[test]
fn sure_isci_sifir_ic_hata() {
    assert!(matches!(
        sure_tahmini(&durum(1_000, 100), 9.0, 0),
        Err(AnalizHatasi::IcHata(_))
    ));
}
