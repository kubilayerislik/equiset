//! `Allocator` testleri (sentetik veri).

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::{
    AZAMI_CEKIM, AcceptanceProb, AllocationConfig, AllocationResult, Allocator, ColumnSpec,
    CoreError, Grup, Kriter, MissingMethod, Role, parse_sheet,
};
use proptest::prelude::*;
use rust_xlsxwriter::Workbook;
use std::path::PathBuf;

fn oku(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

#[allow(clippy::too_many_arguments)]
fn yapilandirma(
    bayt: &[u8],
    sayfa: &str,
    roller: &[Role],
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    tohum: u64,
) -> AllocationConfig {
    let p = parse_sheet(bayt, sayfa, 1).unwrap();
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: sayfa.into(),
        header_row: 1,
        columns: p
            .headers
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                index: i as u32,
                header: h.clone(),
                role: *r,
                merges: vec![],
                ondalik_ayirici: Default::default(),
            })
            .collect(),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
    }
}

/// tabakali-600: Kimlik, Yaş, Puan, Gelir, Cinsiyet, Öğrenim düzeyi, İl, Şube.
fn tabakali(n_t: u32, n_c: u32, p_a: AcceptanceProb, tohum: u64) -> Allocator {
    let b = oku("tabakali-600.xlsx");
    let r = [
        Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
    ];
    let c = yapilandirma(&b, "Sheet1", &r, n_t, n_c, p_a, tohum);
    Allocator::new(&b, c).unwrap()
}

/// ornek-kucuk: Kimlik, Yaş, Cinsiyet, Öğrenim düzeyi, İl, Şube (N = 25).
fn kucuk(n_t: u32, n_c: u32, p_a: AcceptanceProb, tohum: u64) -> Allocator {
    let b = oku("ornek-kucuk.xlsx");
    let r = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let c = yapilandirma(&b, "Katılımcılar", &r, n_t, n_c, p_a, tohum);
    Allocator::new(&b, c).unwrap()
}

fn bitir(mut a: Allocator) -> AllocationResult {
    let p = a.step(u32::MAX).unwrap();
    assert!(p.accepted);
    a.finish().unwrap()
}

fn gruplar_say(g: &[Grup], hedef: Grup) -> usize {
    g.iter().filter(|&&x| x == hedef).count()
}

#[test]
fn ayni_tohum_ayni_atama_farkli_tohum_farkli() {
    let a = bitir(tabakali(100, 100, AcceptanceProb::P01, 42));
    let b = bitir(tabakali(100, 100, AcceptanceProb::P01, 42));
    assert_eq!(a.atama.gruplar, b.atama.gruplar);
    assert_eq!(a.atama.cekim, b.atama.cekim);
    assert_eq!(a.atama.m.to_bits(), b.atama.m.to_bits());
    let c = bitir(tabakali(100, 100, AcceptanceProb::P01, 43));
    assert_ne!(a.atama.gruplar, c.atama.gruplar);
}

#[test]
fn tabaka_sayilari_tam() {
    let s = bitir(tabakali(100, 100, AcceptanceProb::P05, 7));
    let g = &s.atama.gruplar;
    assert_eq!(g.len(), s.kodlama.persons.len());
    for t in &s.plan.tabakalar {
        let say = |h: Grup| t.uyeler.iter().filter(|&&p| g[p as usize] == h).count();
        assert_eq!(say(Grup::Deney), t.n_t as usize, "{}", t.etiket);
        assert_eq!(say(Grup::Kontrol), t.n_c as usize, "{}", t.etiket);
    }
    assert_eq!(gruplar_say(g, Grup::Deney), 100);
    assert_eq!(gruplar_say(g, Grup::Kontrol), 100);
    assert_eq!(gruplar_say(g, Grup::Atanmadi), 600 - 200);
    // Karar 1: kabul edilen atamanın M'si eşiği aşmaz; M yeniden hesaplanınca aynıdır.
    let a = s.kriter.a.unwrap();
    assert!(s.atama.m <= a);
    assert!(s.atama.cekim >= 1);
}

#[test]
fn m_kriter_m_ile_uyumlu() {
    let s = bitir(tabakali(100, 100, AcceptanceProb::P05, 11));
    let (kr, _, _) = Kriter::kur(
        s.kodlama.data.clone(),
        s.kodlama.k as usize,
        &s.plan,
        AcceptanceProb::P05.value(),
        &vec![false; s.kodlama.k as usize],
    )
    .unwrap();
    let m = kr.m(&s.atama.gruplar);
    assert!((m - s.atama.m).abs() <= 1e-9 * s.atama.m.abs().max(1.0));
}

#[test]
fn herkes_ataniyorsa_atanmadi_yok() {
    // ornek-kucuk, N = 25: n_t = 12, n_c = 13.
    let s = bitir(kucuk(12, 13, AcceptanceProb::P05, 3));
    assert_eq!(s.kodlama.persons.len(), 25);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Atanmadi), 0);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Deney), 12);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Kontrol), 13);
}

/// `kayit`: (kimlik, X, grup) satırları; sayfa "Sheet1".
fn xlsx(satirlar: &[(&str, f64, &str)]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "X").unwrap();
    ws.write_string(0, 2, "Grup").unwrap();
    for (i, (k, x, g)) in satirlar.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, *k).unwrap();
        ws.write_number(r, 1, *x).unwrap();
        ws.write_string(r, 2, *g).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

#[test]
fn r_sifirsa_ilk_cekim_kabul() {
    // Yalnızca Kimlik + tabaka sütunu: A(15), B(15), küçük tabaka yok; K sütunları
    // tabaka içinde sabit, bu yüzden r = 0.
    let mut v = Vec::new();
    for i in 0..30 {
        v.push((format!("K{i}"), 1.0, if i < 15 { "A" } else { "B" }));
    }
    let satirlar: Vec<(&str, f64, &str)> = v.iter().map(|(a, b, c)| (a.as_str(), *b, *c)).collect();
    let b = xlsx(&satirlar);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &[Id, Unused, Stratum],
        5,
        5,
        AcceptanceProb::P05,
        5,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.uyarilar().iter().any(|u| u.kod() == "OLCUT_YOK"));
    let p = a.step(1).unwrap();
    assert!(p.accepted);
    assert_eq!(p.draws, 1);
    assert_eq!(p.best_m, Some(0.0));
    let s = a.finish().unwrap();
    assert_eq!(s.atama.cekim, 1);
    assert_eq!(s.atama.m, 0.0);
    assert_eq!(s.kriter.r, 0);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Deney), 5);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Kontrol), 5);
}

#[test]
fn tabakalama_kapaliyken_atama() {
    // A(29), B(1), n_t = n_c = 5: B küçük, havuz küçük → A ile birleşir → tek tabaka.
    let mut v = Vec::new();
    for i in 0..29 {
        v.push((format!("K{i}"), f64::from(i * 7 % 11) * 1.5 + 1.0, "A"));
    }
    v.push(("K29".to_string(), 7.0, "B"));
    let satirlar: Vec<(&str, f64, &str)> = v.iter().map(|(a, b, c)| (a.as_str(), *b, *c)).collect();
    let b = xlsx(&satirlar);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &[Id, Numeric, Stratum],
        5,
        5,
        AcceptanceProb::P05,
        9,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.uyarilar().iter().any(|u| u.kod() == "TABAKALAMA_KAPALI"));
    assert!(a.step(u32::MAX).unwrap().accepted);
    let s = a.finish().unwrap();
    assert!(!s.plan.etkin);
    assert_eq!(s.plan.tabakalar.len(), 1);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Deney), 5);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Kontrol), 5);
    assert_eq!(gruplar_say(&s.atama.gruplar, Grup::Atanmadi), 20);
}

#[test]
fn eksik_tabaka_degeri_atanir() {
    // eksik-veri: Cinsiyet tabaka (3 kişide eksik), Yaş ve Gelir sayısal; N = 40.
    let b = oku("eksik-veri.xlsx");
    let r = [Id, Numeric, Numeric, Stratum, Unused, Unused, Unused];
    let eksik_satirlar = [14u32, 27, 40]; // K013, K026, K039
    let mut eksik_atandi = false;
    for tohum in 1..=12u64 {
        let c = yapilandirma(&b, "Sheet1", &r, 5, 5, AcceptanceProb::P05, tohum);
        let s = bitir(Allocator::new(&b, c).unwrap());
        assert_eq!(s.kodlama.persons.len(), 40);
        let degisken = s.kodlama.variables.iter().find(|v| v.source == 3).unwrap();
        let eksik_duzey = degisken
            .levels
            .iter()
            .position(|l| l == equiset_core::DUZEY_EKSIK)
            .expect("Eksik düzeyi yok") as u32;
        for satir in eksik_satirlar {
            let p = s
                .kodlama
                .person_rows
                .iter()
                .position(|&x| x == satir)
                .unwrap();
            assert_eq!(s.kodlama.strata_keys[p], [eksik_duzey]);
            let t = s
                .plan
                .tabakalar
                .iter()
                .find(|t| t.uyeler.contains(&(p as u32)))
                .expect("kişi hiçbir tabakada değil");
            // Tabaka, özgün anahtarı Eksik düzeyi olan bir bileşimi içerir
            // (kendi tabakası ya da birleşmenin kaynağı olarak).
            assert!(t.ozgun.contains(&vec![eksik_duzey]), "{}", t.etiket);
            let g = s.atama.gruplar[p];
            let say = |h: Grup| {
                t.uyeler
                    .iter()
                    .filter(|&&q| s.atama.gruplar[q as usize] == h)
                    .count()
            };
            assert_eq!(say(Grup::Deney), t.n_t as usize);
            assert_eq!(say(Grup::Kontrol), t.n_c as usize);
            assert!(t.n_t + t.n_c <= t.uyeler.len() as u32);
            if g != Grup::Atanmadi {
                eksik_atandi = true;
            }
        }
    }
    // Eksik tabaka değerli kişiler atamaya uygundur: bazı tohumlarda Deney/Kontrol alırlar.
    assert!(eksik_atandi);
}

#[test]
fn kabulden_sonra_step_cekim_yapmaz() {
    let mut a = tabakali(100, 100, AcceptanceProb::P05, 21);
    let p1 = a.step(u32::MAX).unwrap();
    assert!(p1.accepted);
    let p2 = a.step(10).unwrap();
    assert!(p2.accepted);
    assert_eq!(p2.draws, p1.draws);
    assert_eq!(p2.best_m.map(f64::to_bits), p1.best_m.map(f64::to_bits));
}

#[test]
fn kabul_yoksa_finish_hata() {
    let mut a = kucuk(5, 5, AcceptanceProb::P05, 1).esik_ile(Some(-1.0));
    let p = a.step(5).unwrap();
    assert!(!p.accepted);
    assert_eq!(p.draws, 5);
    assert!(p.best_m.unwrap() >= 0.0);
    let e = a.finish().err().unwrap();
    assert_eq!(e.kod(), "KABUL_YOK");
}

#[test]
fn azami_cekim_asilinca_hata() {
    let mut a = kucuk(5, 5, AcceptanceProb::P05, 2).esik_ile(Some(-1.0));
    let mut hata = None;
    for _ in 0..4 {
        match a.step(u32::MAX) {
            Ok(p) => assert!(p.draws <= AZAMI_CEKIM),
            Err(e) => {
                hata = Some(e);
                break;
            }
        }
    }
    let e = hata.expect("azami çekim hatası beklenirdi");
    assert_eq!(e.kod(), "AZAMI_CEKIM_ASILDI");
    match e {
        CoreError::AzamiCekimAsildi { cekim, r, k, n } => {
            assert_eq!(cekim, 1_000_000);
            assert_eq!(r, 2);
            assert_eq!(k, 2);
            assert_eq!(n, 25);
        }
        diger => panic!("{diger:?}"),
    }
    // Hata sonrası tekrar çağrı da hata verir; çekim sayısı artmaz.
    assert!(a.step(1).is_err());
}

#[test]
fn cekim_m_ve_m_dagilimi_uyumlu() {
    // test-helpers: cekim_m kabul denetlemez ve negatif olmayan M döner.
    let mut a = tabakali(100, 100, AcceptanceProb::P05, 8);
    for _ in 0..20 {
        let m = a.cekim_m();
        assert!(m >= 0.0 && m.is_finite());
    }
}

/// P001 ile tohum 36, 554. çekimde kabul alır; böylece bölmelerin hepsi gerçekten bölünür.
const UZUN_TOHUM: u64 = 36;

fn kucuk_m_tek_adim(tohum: u64) -> (Vec<Grup>, u64, u64) {
    let r = bitir(kucuk(5, 5, AcceptanceProb::P001, tohum));
    (r.atama.gruplar, r.atama.cekim, r.atama.m.to_bits())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    #[test]
    fn sonuc_adim_bolunmesinden_bagimsiz(bolmeler in prop::collection::vec(1u32..50, 1..20)) {
        let beklenen = kucuk_m_tek_adim(UZUN_TOHUM);
        prop_assert!(beklenen.1 >= 200, "kabul çok erken: {}", beklenen.1);
        let mut a = kucuk(5, 5, AcceptanceProb::P001, UZUN_TOHUM);
        let mut i = 0usize;
        let mut adim = 0usize;
        loop {
            let p = a.step(bolmeler[i % bolmeler.len()]).unwrap();
            i += 1;
            adim += 1;
            if p.accepted { break; }
            prop_assert!(i < 100_000);
        }
        // Her bölme < 50 < kabul çekimi: en az iki adım atılmıştır.
        prop_assert!(adim >= 2);
        let r = a.finish().unwrap();
        prop_assert_eq!((r.atama.gruplar, r.atama.cekim, r.atama.m.to_bits()), beklenen);
    }
}

#[test]
fn birlesen_tabakada_rank_dusuk_yok() {
    // tabakali-600, İl tabaka: Trabzon + Bursa birleşir, ama bu uyarı doğurmaz.
    let a = tabakali(50, 50, AcceptanceProb::P05, 7);
    assert!(
        a.uyarilar()
            .iter()
            .any(|u| u.kod() == "TABAKA_BIRLESTIRILDI"),
        "{:?}",
        a.uyarilar()
    );
    assert!(
        a.uyarilar().iter().all(|u| u.kod() != "RANK_DUSUK"),
        "{:?}",
        a.uyarilar()
    );
}

#[test]
fn cekimsiz_best_m_yok() {
    let mut a = kucuk(5, 5, AcceptanceProb::P05, 1);
    let p = a.step(0).unwrap();
    assert_eq!(p.draws, 0);
    assert_eq!(p.best_m, None);
    assert!(!p.accepted);
}
