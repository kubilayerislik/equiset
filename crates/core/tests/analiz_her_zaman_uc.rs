//! "Her zaman uç" tanımının eski ve genişletilmiş hâlinin karşılaştırması (Görev 8c).
//!
//! Yavaş test (`#[ignore]`); CI'da `istatistik` işinde `--ignored` ile koşar:
//! `cargo test -p equiset-core --release --test analiz_her_zaman_uc -- --ignored --nocapture`.
//!
//! Beş senaryoda (aynı tohumlarla) A_eski ve A_yeni sayılır; her birinde
//! `|A_yeni − A_eski| ≤ 0,01·B` olmalıdır. Değerler çıktıya yazılır.
//! - A_yeni: çekirdeğin bayrağı (`CekimKaydi::her_zaman_uc`, genişletilmiş tanım).
//! - A_eski: çekirdeğin bayrağından bağımsız, eski tanımla: sonucu olan herkes (bütün tabakalarda)
//!   gözlenen grubunda ya da d_y tanımsız. `dogrulama_analiz::eski_tanim_ayni_bolunme` ile aynı
//!   mantık; orada CSV'den, burada çekilen atamalardan sayılır.
//! - Çekilen atamaların her biri resmi `Analiz` akışının kaydıyla bire bir karşılaştırılır.
//!
//! TODO(Görev 10): Görev 10 yapılınca `gorev10_tasarimi` oradaki tasarım tanımına bağlanır ve bu
//! kopya silinir.

mod analiz_senaryolar;

use analiz_senaryolar::senaryolar::{TOHUM, tekduze, yapilandirma};
use analiz_senaryolar::{G, SUTUN, gurultu, istek, ornek_kucuk, sonuc_ekle, tabakali_60};
use equiset_core::Role::{Id, Numeric, Stratum};
use equiset_core::analiz::{
    Analiz, BlokSonucu, CekimKaydi, KosulluCekici, Ornek, analiz_dosyasi_oku, analiz_tohumu,
    en_kucuk_p, kaydet, sonuc_degerleri, tasarim_kur,
};
use equiset_core::{Allocator, sonuc_yaz};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use rust_xlsxwriter::Workbook;

/// (ad, taban dosya, ayrılma alt/üst, τ, sd, sonuç tohumu).
type Senaryo<'a> = (&'a str, &'a [u8], f64, f64, f64, f64, u64);

/// İzin verilen en büyük |A_yeni − A_eski| / B.
const TOLERANS: f64 = 0.01;

/// Görev 10 tasarımı: n = 60, iki tabaka (A 36, B 24), hepsi atanır (30/30).
// Görev 10 tanımına bağlanacak
fn gorev10_tasarimi(atama_tohumu: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(atama_tohumu ^ 0x5eed);
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "Ön test").unwrap();
    ws.write_string(0, 2, "Tabaka").unwrap();
    for i in 0..60u32 {
        ws.write_string(i + 1, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_number(
            i + 1,
            1,
            ((50.0 + 10.0 * gurultu(&mut r)) * 10.0).round() / 10.0,
        )
        .unwrap();
        ws.write_string(i + 1, 2, if i < 36 { "A" } else { "B" })
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = yapilandirma(&b, "Sheet1", &[Id, Numeric, Stratum], 30, 30, atama_tohumu);
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

/// Sonuç sütunu: Y = 50 + sd·gürültü + 0,5·k + τ·W (k: tabakanın büyüklük sırası). Tabaka başına
/// atananların tam round(oran·m_s)'i, sonuç tohumlu karıştırmayla seçilip boş bırakılır (gruptan
/// bağımsız). Oranlar tabakalara büyükten küçüğe `lo`'dan `hi`'ye doğrusal dağıtılır.
fn sonuclu_dosya(
    taban: &[u8],
    lo: f64,
    hi: f64,
    tau_etki: f64,
    sd: f64,
    sonuc_tohumu: u64,
) -> Vec<u8> {
    let mut satirlar: Vec<(usize, G, String)> = Vec::new();
    sonuc_ekle(taban, |i, g, t| {
        satirlar.push((i, g, t.to_string()));
        None
    });
    let mut etiketler: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, g, t) in &satirlar {
        if *g == G::Atanmadi {
            continue;
        }
        match etiketler.iter_mut().find(|(e, _)| e == t) {
            Some((_, v)) => v.push(*i),
            None => etiketler.push((t.clone(), vec![*i])),
        }
    }
    // Büyükten küçüğe (eşitlikte etiket sırası).
    etiketler.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    let k = etiketler.len();
    let mut r = ChaCha20Rng::seed_from_u64(sonuc_tohumu);
    let mut eksik = vec![false; satirlar.len()];
    for (s, (_, uyeler)) in etiketler.iter().enumerate() {
        let oran = if k == 1 {
            lo
        } else {
            lo + (hi - lo) * s as f64 / (k - 1) as f64
        };
        let n_eksik = (oran * uyeler.len() as f64).round() as usize;
        let mut v = uyeler.clone();
        for a in 0..n_eksik {
            let b = a + ((tekduze(&mut r) * (v.len() - a) as f64) as usize).min(v.len() - a - 1);
            v.swap(a, b);
        }
        for &i in &v[..n_eksik] {
            eksik[i] = true;
        }
    }
    let sira: Vec<String> = etiketler.iter().map(|(e, _)| e.clone()).collect();
    sonuc_ekle(taban, |i, g, t| {
        let e = 50.0 + sd * gurultu(&mut r);
        if g == G::Atanmadi || eksik[i] {
            return None;
        }
        let ks = sira.iter().position(|x| x == t).unwrap() as f64;
        Some(e + 0.5 * ks + if g == G::Deney { tau_etki } else { 0.0 })
    })
}

/// (B, A_eski, A_yeni).
fn say(xlsx: &[u8]) -> (u32, u32, u32) {
    let ist = istek();
    // Resmi akış.
    let mut a = Analiz::kur(xlsx, ist.clone()).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    // Aynı atamaları yeniden çek: `Analiz::kur` ile aynı adımlar.
    let d = analiz_dosyasi_oku(xlsx).unwrap();
    let t = tasarim_kur(&d).unwrap();
    let deg = sonuc_degerleri(&d, &ist.sutun, ist.tur).unwrap();
    let o = Ornek::kur(&t, &deg);
    let tohum = analiz_tohumu(t.sonuc.config.seed);
    let gz = &t.gozlenen_deney;
    let mut yeni: Vec<CekimKaydi> = Vec::with_capacity(10_000);
    let mut eski_sayi = 0u32;
    for (i, bl) in bloklar.iter().enumerate() {
        let mut c = KosulluCekici::blok(&t, tohum, i as u32);
        let mut j = 0;
        while j < 100 {
            if c.dene() {
                let dn = c.deney_mi();
                let k = kaydet(&o, dn);
                assert_eq!(
                    k, bl.kayitlar[j],
                    "blok {i} kayıt {j}: yeniden çekim resmi akıştan farklı"
                );
                // Eski tanım: tanımsız ya da sonucu olan herkes (bütün tabakalar) gözlenen grubunda.
                let eski_uc = k.d_y.is_none()
                    || o.sonuclu
                        .iter()
                        .flatten()
                        .all(|&(p, _)| dn[p as usize] == gz[p as usize]);
                assert!(!eski_uc || k.her_zaman_uc, "eski ⊄ yeni");
                eski_sayi += u32::from(eski_uc);
                yeni.push(k);
                j += 1;
            }
        }
    }
    let sonuc = a.bitir(bloklar, 0.0).unwrap();
    let b = sonuc.b;
    assert_eq!(b as usize, yeni.len());
    let a_yeni = yeni.iter().filter(|k| k.her_zaman_uc).count() as u32;
    assert_eq!(
        a_yeni,
        sonuc.her_zaman_uc.tanimsiz + sonuc.her_zaman_uc.ayni_bolunme
    );
    assert_eq!(en_kucuk_p(a_yeni, b), sonuc.en_kucuk_p);
    (b, eski_sayi, a_yeni)
}

#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn her_zaman_uc_eski_ve_genisletilmis_tanim_ayni() {
    let t60 = tabakali_60();
    let g10_tohum = 20_261_220u64;
    let g10 = gorev10_tasarimi(g10_tohum);
    let kucuk = ornek_kucuk();
    // (ad, taban dosya, ayrılma alt/üst, τ, sd, sonuç tohumu). Atama tohumları: tabakali-600 için
    // TOHUM, Görev 10 tasarımı için 20261220, ornek-kucuk için dosyadaki tohum.
    let senaryolar: [Senaryo; 5] = [
        ("tabakali-600 %10", &t60, 0.05, 0.15, 1.0, 2.0, 9_101),
        ("tabakali-600 %20", &t60, 0.10, 0.30, 1.0, 2.0, 9_102),
        ("Görev 10 n=60 %10", &g10, 0.05, 0.15, 2.0, 4.0, 9_201),
        ("Görev 10 n=60 %20", &g10, 0.10, 0.30, 2.0, 4.0, 9_202),
        ("ornek-kucuk %20", &kucuk, 0.20, 0.20, 1.5, 2.0, 9_301),
    ];
    println!(
        "(atama tohumu tabakali-600: {TOHUM}; Görev 10 tasarımı: {g10_tohum}; sütun: {SUTUN})"
    );
    let mut ihlal = Vec::new();
    for (ad, taban, lo, hi, tau_etki, sd, st) in senaryolar {
        let (b, a_eski, a_yeni) = say(&sonuclu_dosya(taban, lo, hi, tau_etki, sd, st));
        let fark = a_yeni.abs_diff(a_eski);
        let oran = f64::from(fark) / f64::from(b);
        println!(
            "{ad}: B = {b}, A_eski = {a_eski}, A_yeni = {a_yeni}, |ΔA| = {fark} ({:.4}%), sonuç tohumu {st}",
            oran * 100.0
        );
        if oran > TOLERANS {
            ihlal.push(format!("{ad}: |ΔA|/B = {oran:.6}"));
        }
    }
    assert!(
        ihlal.is_empty(),
        "|A_yeni − A_eski| ≤ {TOLERANS}·B ihlal edildi: {ihlal:?}"
    );
}
