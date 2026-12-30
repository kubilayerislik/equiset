//! Denge raporu testleri (sentetik veri).

mod ortak;

use equiset_core::Role::{Categorical, Id, Numeric};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, Grup, MissingMethod, Ozet,
    PERMUTASYON_SAYISI, RaporSatiri, Role, SatirTuru, TestTuru, denge_raporu, smd_isaretli,
};
use ortak::sutun;
use rust_xlsxwriter::Workbook;
use statrs::distribution::{ContinuousCDF, StudentsT};

enum S {
    N(Vec<Option<f64>>),
    K(Vec<Option<&'static str>>),
}

/// Çalışma kitabı kurar, atamayı çalıştırır, grupları `gruplar` ('T', 'C', '.') ile değiştirir.
fn kur(sutunlar: Vec<(&str, Role, S)>, gruplar: &str, tohum: u64) -> AllocationResult {
    let n = gruplar.len();
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("S").unwrap();
    ws.write_string(0, 0, "Kimlik").unwrap();
    // Yardımcı sayısal sütun: atayıcının her zaman çalışması için.
    ws.write_string(0, 1, "Yardim").unwrap();
    for i in 0..n {
        ws.write_number(i as u32 + 1, 0, i as f64).unwrap();
        ws.write_number(i as u32 + 1, 1, ((i * 7919) % 13) as f64)
            .unwrap();
    }
    let mut spec = vec![
        (0u32, "Kimlik".to_string(), Id),
        (1, "Yardim".to_string(), Numeric),
    ];
    for (j, (ad, rol, s)) in sutunlar.iter().enumerate() {
        let c = j as u16 + 2;
        ws.write_string(0, c, *ad).unwrap();
        for i in 0..n {
            match s {
                S::N(v) => {
                    if let Some(x) = v[i] {
                        ws.write_number(i as u32 + 1, c, x).unwrap();
                    }
                }
                S::K(v) => {
                    if let Some(x) = v[i] {
                        ws.write_string(i as u32 + 1, c, x).unwrap();
                    }
                }
            }
        }
        spec.push((u32::from(c), ad.to_string(), *rol));
    }
    let bytes = wb.save_to_buffer().unwrap();
    let config = AllocationConfig {
        input_name: "t.xlsx".into(),
        sheet: "S".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns: spec
            .into_iter()
            .map(|(index, header, rol)| sutun(index, header, rol))
            .collect(),
        n_t: 2,
        n_c: 2,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    };
    let mut a = Allocator::new(&bytes, config).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let mut r = a.finish().unwrap();
    assert_eq!(r.kodlama.persons.len(), n);
    r.atama.gruplar = gruplar
        .chars()
        .map(|c| match c {
            'T' => Grup::Deney,
            'C' => Grup::Kontrol,
            _ => Grup::Atanmadi,
        })
        .collect();
    r.rapor = denge_raporu(&r).unwrap();
    r
}

fn sat<'a>(r: &'a AllocationResult, ad: &str) -> Vec<&'a RaporSatiri> {
    r.rapor
        .satirlar
        .iter()
        .filter(|s| s.degisken == ad)
        .collect()
}

fn yakin(x: f64, y: f64, tol: f64) -> bool {
    (x - y).abs() <= tol * y.abs().max(1e-6)
}

fn kat(spec: &[(&'static str, usize, usize)]) -> Vec<Option<&'static str>> {
    // (düzey, T sayısı, C sayısı) sırasıyla T'ler, sonra C'ler.
    let mut t = Vec::new();
    let mut c = Vec::new();
    for (d, nt, nc) in spec {
        t.extend(std::iter::repeat_n(Some(*d), *nt));
        c.extend(std::iter::repeat_n(Some(*d), *nc));
    }
    t.extend(c);
    t
}

fn gr(nt: usize, nc: usize, atanmayan: usize) -> String {
    format!(
        "{}{}{}",
        "T".repeat(nt),
        "C".repeat(nc),
        ".".repeat(atanmayan)
    )
}

fn sayisal_ozet(o: &Ozet) -> (u32, Option<f64>, Option<f64>) {
    match o {
        Ozet::Sayisal { n, ortalama, ss } => (*n, *ortalama, *ss),
        _ => panic!("sayısal bekleniyordu"),
    }
}

fn oran_ozet(o: &Ozet) -> (u32, u32, Option<f64>) {
    match o {
        Ozet::Oran { n, sayi, oran } => (*n, *sayi, *oran),
        _ => panic!("oran bekleniyordu"),
    }
}

fn p_of(s: &RaporSatiri) -> Option<f64> {
    s.test.as_ref().and_then(|t| t.p)
}

#[test]
fn sayisal_satir_elle_hesap() {
    let x = vec![
        Some(1.0),
        Some(2.0),
        Some(6.0),
        Some(2.0),
        Some(4.0),
        Some(9.0),
        Some(100.0),
        Some(-5.0),
    ];
    let r = kur(vec![("X", Numeric, S::N(x))], "TTTCCC..", 1);
    let s = sat(&r, "X");
    assert_eq!(s.len(), 1);
    let s = s[0];
    assert_eq!(s.tur, SatirTuru::Sayisal);
    let (nt, mt, st) = sayisal_ozet(&s.deney);
    let (nc, mc, sc) = sayisal_ozet(&s.kontrol);
    assert_eq!((nt, nc), (3, 3));
    assert!(yakin(mt.unwrap(), 3.0, 1e-12) && yakin(mc.unwrap(), 5.0, 1e-12));
    assert!(yakin(st.unwrap(), 7.0_f64.sqrt(), 1e-12));
    assert!(yakin(sc.unwrap(), 13.0_f64.sqrt(), 1e-12));
    let smd = (3.0 - 5.0) / (10.0_f64).sqrt();
    assert!(yakin(s.smd.unwrap(), smd, 1e-12));
    assert!(s.smd_isareti);
    let t = (3.0 - 5.0) / (20.0_f64 / 3.0).sqrt();
    let (at, ac) = (7.0 / 3.0, 13.0 / 3.0);
    let df = (at + ac) * (at + ac) / (at * at / 2.0 + ac * ac / 2.0);
    let p = 2.0 * StudentsT::new(0.0, 1.0, df).unwrap().cdf(-t.abs());
    let ts = s.test.as_ref().unwrap();
    assert_eq!(ts.tur, TestTuru::WelchT);
    assert!(yakin(ts.istatistik.unwrap(), t, 1e-12));
    assert!(yakin(ts.df.unwrap(), df, 1e-12));
    assert!(yakin(ts.p.unwrap(), p, 1e-9));
    assert_eq!((s.eksik_t, s.eksik_c), (0, 0));
    assert_eq!(r.rapor.genel.n_t, 3);
    assert_eq!(r.rapor.genel.n_c, 3);
}

#[test]
fn gozlenen_degerler_kullanilir_doldurma_degil() {
    // T: 2, _, 4, _  C: 10, 12, _, 14  atanmamış: 99, _
    let x = vec![
        Some(2.0),
        None,
        Some(4.0),
        None,
        Some(10.0),
        Some(12.0),
        None,
        Some(14.0),
        Some(99.0),
        None,
    ];
    let r = kur(vec![("Yaş", Numeric, S::N(x))], "TTTTCCCC..", 3);
    let s = sat(&r, "Yaş");
    let s = s[0];
    let (nt, mt, st) = sayisal_ozet(&s.deney);
    let (nc, mc, _) = sayisal_ozet(&s.kontrol);
    assert_eq!((nt, nc), (2, 3));
    assert!(yakin(mt.unwrap(), 3.0, 1e-12));
    assert!(yakin(mc.unwrap(), 12.0, 1e-12));
    assert!(yakin(st.unwrap(), 2.0_f64.sqrt(), 1e-12));
    assert_eq!((s.eksik_t, s.eksik_c), (2, 1));
    assert_eq!(s.eksik_t + s.eksik_c, 3);
}

#[test]
fn eksik_gostergesi_satiri() {
    let x = vec![
        Some(2.0),
        None,
        Some(4.0),
        None,
        Some(10.0),
        Some(12.0),
        None,
        Some(14.0),
        Some(99.0),
        None,
    ];
    let r = kur(vec![("Yaş", Numeric, S::N(x))], "TTTTCCCC..", 3);
    let g: Vec<_> = sat(&r, "Yaş")
        .into_iter()
        .filter(|s| s.tur == SatirTuru::Gosterge)
        .collect();
    assert_eq!(g.len(), 1);
    let g = g[0];
    assert_eq!(g.gorunen_ad(equiset_core::Dil::Tr), "Eksik: Yaş");
    // Sütun dizini: Kimlik (0), Yardim (1), Yaş (2).
    assert_eq!(g.gosterge, Some(equiset_core::GostergeSatiri { sutun: 2 }));
    assert_eq!(g.duzey, None);
    assert_eq!(oran_ozet(&g.deney), (4, 2, Some(0.5)));
    assert_eq!(oran_ozet(&g.kontrol), (4, 1, Some(0.25)));
    let smd = 0.25 / ((0.25 + 0.1875) / 2.0_f64).sqrt();
    assert!(yakin(g.smd.unwrap(), smd, 1e-12));
    // Gösterge satırı sayısal satırdan hemen sonra gelir.
    let sira: Vec<_> = r.rapor.satirlar.iter().map(|s| s.tur).collect();
    assert_eq!(
        sira,
        vec![SatirTuru::Sayisal, SatirTuru::Sayisal, SatirTuru::Gosterge]
    );
}

#[test]
fn kategorik_ki_kare_ve_duzey_smd() {
    // Düzeyler (T, C): a (20, 30), b (30, 20), c (25, 25): beklenen ≥ 5.
    let k = kat(&[("a", 20, 30), ("b", 30, 20), ("c", 25, 25)]);
    let n = k.len();
    let mut tum = k;
    tum.push(Some("a"));
    tum.push(Some("a"));
    let r = kur(vec![("Kat", Categorical, S::K(tum))], &gr(75, 75, 2), 5);
    let _ = n;
    let s = sat(&r, "Kat");
    assert_eq!(s.len(), 3);
    assert!(s.iter().all(|x| x.tur == SatirTuru::Duzey));
    assert_eq!(s[0].duzey, Some("a".into()));
    let (bt, bc) = (25.0_f64, 25.0_f64);
    let x2 = [(20.0, 30.0), (30.0, 20.0), (25.0, 25.0)]
        .iter()
        .map(|&(t, c)| {
            let e = (t + c) / 2.0;
            let _ = (bt, bc);
            (t - e) * (t - e) / e + (c - e) * (c - e) / e
        })
        .sum::<f64>();
    let t = s[0].test.as_ref().unwrap();
    assert_eq!(t.tur, TestTuru::KiKare);
    assert_eq!(t.df, Some(2.0));
    assert!(yakin(t.istatistik.unwrap(), x2, 1e-12));
    assert!(yakin(
        t.p.unwrap(),
        equiset_core::math::ki_kare_ust(x2, 2.0),
        1e-12
    ));
    assert!(s[1].test.is_none() && s[2].test.is_none());
    // Düzey SMD: a düzeyi p_T = 20/75, p_C = 30/75.
    let (pt, pc) = (20.0_f64 / 75.0, 30.0_f64 / 75.0);
    let smd = (pt - pc) / ((pt * (1.0 - pt) + pc * (1.0 - pc)) / 2.0).sqrt();
    assert!(yakin(s[0].smd.unwrap(), smd, 1e-12));
    assert_eq!(oran_ozet(&s[0].deney), (75, 20, Some(pt)));
    assert!(s[2].smd.is_some());
}

#[test]
fn iki_kare_seyrek_fisher() {
    // R: fisher.test(matrix(c(1,5,6,2),2))$p.value = 0.10256410256410256
    let k = kat(&[("A", 1, 6), ("B", 5, 2)]);
    let r = kur(vec![("Kat", Categorical, S::K(k))], &gr(6, 8, 0), 9);
    let s = sat(&r, "Kat");
    let t = s[0].test.as_ref().unwrap();
    assert_eq!(t.tur, TestTuru::FisherKesin);
    assert!(t.istatistik.is_none() && t.df.is_none() && t.permutasyon.is_none());
    let beklenen = 0.102_564_102_564_102_56_f64;
    assert!((t.p.unwrap() - beklenen).abs() <= 1e-9 * beklenen);
}

fn seyrek3() -> Vec<Option<&'static str>> {
    kat(&[("A", 4, 1), ("B", 1, 4), ("C", 1, 2)])
}

#[test]
fn buyuk_seyrek_tablo_permutasyon_belirlenimci() {
    let r = kur(
        vec![("Kat", Categorical, S::K(seyrek3()))],
        &gr(6, 7, 0),
        11,
    );
    let t = sat(&r, "Kat")[0].test.clone().unwrap();
    assert_eq!(t.tur, TestTuru::Permutasyon);
    assert_eq!(t.permutasyon, Some(PERMUTASYON_SAYISI));
    assert_eq!(t.df, Some(2.0));
    let p = t.p.unwrap();
    assert!(p > 0.0 && p <= 1.0);
    let r2 = kur(
        vec![("Kat", Categorical, S::K(seyrek3()))],
        &gr(6, 7, 0),
        11,
    );
    assert_eq!(r.rapor, r2.rapor);
    assert_eq!(
        p.to_bits(),
        sat(&r2, "Kat")[0]
            .test
            .as_ref()
            .unwrap()
            .p
            .unwrap()
            .to_bits()
    );
}

#[test]
fn atanmamislarda_kalan_duzey_testten_cikar() {
    // C düzeyi yalnızca atanmamışlarda: tablo 2 düzeyli (Fisher), C satırı yine raporlanır.
    let mut k = kat(&[("A", 1, 6), ("B", 5, 2)]);
    k.push(Some("C"));
    k.push(Some("C"));
    let r = kur(vec![("Kat", Categorical, S::K(k))], &gr(6, 8, 2), 9);
    let s = sat(&r, "Kat");
    assert_eq!(s.len(), 3);
    let t = s[0].test.as_ref().unwrap();
    assert_eq!(t.tur, TestTuru::FisherKesin);
    assert!((t.p.unwrap() - 0.102_564_102_564_102_56).abs() <= 1e-9 * 0.11);
    assert_eq!(oran_ozet(&s[2].deney), (6, 0, Some(0.0)));
    assert_eq!(oran_ozet(&s[2].kontrol), (8, 0, Some(0.0)));
    assert!(s[2].smd.is_none());
    // Tek düzey kalırsa test yok.
    let k = vec![Some("A"); 14];
    let r = kur(vec![("Kat", Categorical, S::K(k))], &gr(6, 8, 0), 9);
    assert!(sat(&r, "Kat")[0].test.is_none());
}

#[test]
fn bir_grupta_tum_degerler_eksik() {
    let x = vec![
        None,
        None,
        None,
        Some(1.0),
        Some(2.0),
        Some(4.0),
        Some(3.0),
        Some(5.0),
    ];
    let r = kur(vec![("X", Numeric, S::N(x))], "TTTCCC..", 2);
    let s = sat(&r, "X")[0];
    let (nt, mt, st) = sayisal_ozet(&s.deney);
    assert_eq!((nt, mt, st), (0, None, None));
    assert!(s.smd.is_none() && !s.smd_isareti);
    let t = s.test.as_ref().unwrap();
    assert!(t.p.is_none() && t.istatistik.is_none() && t.df.is_none());
    assert_eq!((s.eksik_t, s.eksik_c), (3, 0));
}

#[test]
fn iki_grupta_sifir_varyans_p_yok() {
    let x = vec![
        Some(5.0),
        Some(5.0),
        Some(5.0),
        Some(7.0),
        Some(7.0),
        Some(7.0),
        Some(1.0),
        Some(2.0),
    ];
    let r = kur(vec![("X", Numeric, S::N(x))], "TTTCCC..", 2);
    let s = sat(&r, "X")[0];
    let t = s.test.as_ref().unwrap();
    assert!(t.p.is_none() && t.istatistik.is_none());
    assert!(s.smd.is_none());
    // Yalnız bir grupta sıfır varyans: test tanımlı.
    let x = vec![
        Some(5.0),
        Some(5.0),
        Some(5.0),
        Some(1.0),
        Some(2.0),
        Some(4.0),
        Some(1.0),
        Some(2.0),
    ];
    let r = kur(vec![("X", Numeric, S::N(x))], "TTTCCC..", 2);
    assert!(p_of(sat(&r, "X")[0]).is_some());
}

#[test]
fn permutasyon_p_hic_sifir_olmaz() {
    // Aşırı uç tablo: T yalnız A ve B, C yalnız C düzeyi ve B.
    let k = kat(&[("A", 8, 0), ("B", 0, 4), ("C", 0, 4)]);
    let r = kur(vec![("Kat", Categorical, S::K(k))], &gr(8, 8, 0), 4);
    let t = sat(&r, "Kat")[0].test.clone().unwrap();
    assert_eq!(t.tur, TestTuru::Permutasyon);
    let p = t.p.unwrap();
    let alt = 1.0 / (1.0 + f64::from(PERMUTASYON_SAYISI));
    assert!(p > 0.0 && p >= alt * (1.0 - 1e-12));
}

#[test]
fn genel_satir_atama_m_kullanir() {
    let x = (0..12).map(|i| Some(f64::from(i * i % 7))).collect();
    let r = kur(vec![("X", Numeric, S::N(x))], "TTTTTCCCCC..", 8);
    let g = &r.rapor.genel;
    assert_eq!(g.m.to_bits(), r.atama.m.to_bits());
    assert_eq!(g.cekim, r.atama.cekim);
    assert_eq!(g.r, r.kriter.r);
    assert_eq!(g.k, r.kriter.k);
    assert_eq!(g.a.map(f64::to_bits), r.kriter.a.map(f64::to_bits));
    assert_eq!((g.n_t, g.n_c), (5, 5));
}

#[test]
fn smd_isareti_esik() {
    assert!(smd_isaretli(Some(0.1)));
    assert!(smd_isaretli(Some(-0.1)));
    assert!(!smd_isaretli(Some(0.0999)));
    assert!(!smd_isaretli(None));
}
