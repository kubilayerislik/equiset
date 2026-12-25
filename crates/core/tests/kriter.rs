//! `Kriter` testleri (sentetik veri; tasarım §5.6).

use equiset_core::math::ki_kare_yuzdelik;
use equiset_core::{
    AZAMI_DEGISKEN, CoreError, Grup, Kriter, KriterOzeti, StrataPlan, Tabaka, Uyari,
};

/// Deterministik [0, 1) dizisi (yalnızca testte; çekirdeğin RNG'sinden bağımsız).
struct Lcg(u64);
impl Lcg {
    fn sonraki(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// Ardışık konumlu tabakalardan plan: (n_s, n_t, n_c).
fn plan_kur(tabakalar: &[(usize, u32, u32)]) -> StrataPlan {
    let mut bas = 0usize;
    let mut v = Vec::new();
    for (i, &(n_s, n_t, n_c)) in tabakalar.iter().enumerate() {
        v.push(Tabaka {
            etiket: equiset_core::TabakaEtiketi::Degerler(vec![equiset_core::Duzey::Deger(
                format!("T{i}"),
            )]),
            ozgun: vec![vec![i as u32]],
            uyeler: (bas as u32..(bas + n_s) as u32).collect(),
            n_s: n_s as u32,
            m_s: n_t + n_c,
            n_t,
            n_c,
        });
        bas += n_s;
    }
    let etkin = v.len() > 1;
    StrataPlan {
        etkin,
        tabakalar: v,
        birlesmeler: vec![],
        istendi: etkin,
    }
}

/// Tabaka başına ilk n_t üye Deney, sonraki n_c Kontrol, kalanı Atanmadı.
fn gruplar_kur(plan: &StrataPlan) -> Vec<Grup> {
    let n: usize = plan.tabakalar.iter().map(|t| t.uyeler.len()).sum();
    let mut g = vec![Grup::Atanmadi; n];
    for t in &plan.tabakalar {
        for (i, &p) in t.uyeler.iter().enumerate() {
            if i < t.n_t as usize {
                g[p as usize] = Grup::Deney;
            } else if i < (t.n_t + t.n_c) as usize {
                g[p as usize] = Grup::Kontrol;
            }
        }
    }
    g
}

/// N×K rastgele matris (satır öncelikli).
fn rastgele(n: usize, k: usize, tohum: u64) -> Vec<f64> {
    let mut r = Lcg(tohum);
    (0..n * k).map(|_| r.sonraki() * 10.0).collect()
}

fn kur(
    veri: &[f64],
    k: usize,
    plan: &StrataPlan,
) -> Result<(Kriter, KriterOzeti, Vec<Uyari>), CoreError> {
    Kriter::kur(veri.to_vec(), k, plan, 0.05, &vec![false; k])
}

fn goreli_yakin(x: f64, y: f64, tol: f64) -> bool {
    (x - y).abs() <= tol * y.abs().max(1.0)
}

/// Tek tabaka, K = 2: M = d' [(1/nT + 1/nC) S]^-1 d, 2×2 matris elle ters alınarak.
fn klasik_m(veri: &[f64], g: &[Grup], n_t: f64, n_c: f64) -> f64 {
    let n = g.len();
    let nf = n as f64;
    let sut = |j: usize| -> Vec<f64> { (0..n).map(|i| veri[i * 2 + j]).collect() };
    let (x0, x1) = (sut(0), sut(1));
    let o0: f64 = x0.iter().sum::<f64>() / nf;
    let o1: f64 = x1.iter().sum::<f64>() / nf;
    let (mut s00, mut s01, mut s11) = (0.0, 0.0, 0.0);
    for i in 0..n {
        s00 += (x0[i] - o0) * (x0[i] - o0);
        s01 += (x0[i] - o0) * (x1[i] - o1);
        s11 += (x1[i] - o1) * (x1[i] - o1);
    }
    let c = (1.0 / n_t + 1.0 / n_c) / (nf - 1.0);
    let (v00, v01, v11) = (s00 * c, s01 * c, s11 * c);
    let ort = |x: &[f64], hedef: Grup, say: f64| -> f64 {
        let mut t = 0.0;
        for i in 0..n {
            if g[i] == hedef {
                t += x[i];
            }
        }
        t / say
    };
    let d0 = ort(&x0, Grup::Deney, n_t) - ort(&x0, Grup::Kontrol, n_c);
    let d1 = ort(&x1, Grup::Deney, n_t) - ort(&x1, Grup::Kontrol, n_c);
    let det = v00 * v11 - v01 * v01;
    (d0 * d0 * v11 - 2.0 * d0 * d1 * v01 + d1 * d1 * v00) / det
}

#[test]
fn tabakasiz_klasik_formule_iner() {
    let plan = plan_kur(&[(20, 6, 6)]);
    let veri = rastgele(20, 2, 11);
    let g = gruplar_kur(&plan);
    let (kr, oz, uy) = kur(&veri, 2, &plan).unwrap();
    assert_eq!(oz.r, 2);
    assert_eq!(oz.k, 2);
    assert_eq!(oz.k_etkin, 2);
    assert!(oz.sabit_sutunlar.is_empty());
    assert!(uy.is_empty());
    let beklenen = klasik_m(&veri, &g, 6.0, 6.0);
    assert!(goreli_yakin(kr.m(&g), beklenen, 1e-12));
}

#[test]
fn esit_olmayan_gruplar_klasik_formul() {
    let plan = plan_kur(&[(25, 3, 7)]);
    let veri = rastgele(25, 2, 23);
    let g = gruplar_kur(&plan);
    let (kr, oz, _) = kur(&veri, 2, &plan).unwrap();
    assert_eq!(oz.r, 2);
    let beklenen = klasik_m(&veri, &g, 3.0, 7.0);
    assert!(goreli_yakin(kr.m(&g), beklenen, 1e-12));
}

#[test]
fn olcek_degismezligi() {
    let plan = plan_kur(&[(20, 5, 5), (16, 4, 4)]);
    let veri = rastgele(36, 3, 5);
    let mut buyuk = veri.clone();
    for i in 0..36 {
        buyuk[i * 3] *= 1e6;
    }
    let g = gruplar_kur(&plan);
    let (k1, o1, _) = kur(&veri, 3, &plan).unwrap();
    let (k2, o2, _) = kur(&buyuk, 3, &plan).unwrap();
    assert_eq!(o1.r, 3);
    assert_eq!(o1.r, o2.r);
    assert!(goreli_yakin(k1.m(&g), k2.m(&g), 1e-10));
}

#[test]
fn olcek_farki_kuklayi_dusurmez() {
    let n = 40;
    let mut r = Lcg(77);
    let mut veri = Vec::with_capacity(n * 2);
    for i in 0..n {
        veri.push(r.sonraki() * 3.0e5); // varyans ≈ 7.5e9
        veri.push(if i % 2 == 0 { 1.0 } else { 0.0 });
    }
    let plan = plan_kur(&[(n, 10, 10)]);
    let (_, oz, uy) = kur(&veri, 2, &plan).unwrap();
    assert_eq!(oz.r, 2);
    assert_eq!(oz.k_etkin, 2);
    assert!(uy.is_empty());
}

#[test]
fn sabit_sutun_disarida_ve_raporlanir() {
    let n = 20;
    let mut veri = rastgele(n, 3, 3);
    for i in 0..n {
        veri[i * 3 + 2] = 5.0;
    }
    let plan = plan_kur(&[(n, 5, 5)]);
    let (kr, oz, uy) = kur(&veri, 3, &plan).unwrap();
    assert_eq!(oz.sabit_sutunlar, vec![2]);
    assert_eq!(oz.r, 2);
    assert_eq!(oz.k_etkin, 2);
    assert!(uy.iter().all(|u| u.kod() != "RANK_DUSUK"));
    // Sabit sütun W'de katkısızdır.
    let (w, r) = kr.beyazlatma();
    assert_eq!(r, 2);
    for i in 0..r {
        assert_eq!(w[i * 3 + 2], 0.0);
    }
}

#[test]
fn yinelenen_sutun_rank_dusuk() {
    let n = 24;
    let mut veri = rastgele(n, 3, 9);
    for i in 0..n {
        veri[i * 3 + 2] = veri[i * 3];
    }
    let plan = plan_kur(&[(n, 6, 6)]);
    let (_, oz, uy) = kur(&veri, 3, &plan).unwrap();
    assert_eq!(oz.k_etkin, 3);
    assert_eq!(oz.r, 2);
    assert_eq!((oz.k_etkin_denge, oz.r_denge), (3, 2));
    assert!(uy.contains(&Uyari::RankDusuk {
        k_etkin_denge: 3,
        r_denge: 2
    }));
}

#[test]
fn rank_dusuk_yalniz_denge_sutunlarinda() {
    let n = 24;
    let plan = plan_kur(&[(n, 6, 6)]);
    // Üçüncü sütun (tabaka sütunu) ilk ikisinin toplamı: genel rank düşer, denge ranku düşmez.
    let mut veri = rastgele(n, 3, 9);
    for i in 0..n {
        veri[i * 3 + 2] = veri[i * 3] + veri[i * 3 + 1];
    }
    let (_, oz, uy) = Kriter::kur(veri.clone(), 3, &plan, 0.05, &[false, false, true]).unwrap();
    assert_eq!((oz.k_etkin, oz.r), (3, 2));
    assert_eq!((oz.k_etkin_denge, oz.r_denge), (2, 2));
    assert!(uy.iter().all(|u| u.kod() != "RANK_DUSUK"));
    // Aynı veri, hepsi denge sütunu: uyarı gelir.
    let (_, _, uy2) = Kriter::kur(veri, 3, &plan, 0.05, &[false; 3]).unwrap();
    assert!(uy2.contains(&Uyari::RankDusuk {
        k_etkin_denge: 3,
        r_denge: 2
    }));
    // Yinelenen denge sütunu, yanında bağımsız bir tabaka sütunu: denge sayılarıyla uyarı.
    let mut v2 = rastgele(n, 3, 4);
    for i in 0..n {
        v2[i * 3 + 1] = v2[i * 3];
    }
    let (_, oz3, uy3) = Kriter::kur(v2, 3, &plan, 0.05, &[false, false, true]).unwrap();
    assert_eq!((oz3.k_etkin_denge, oz3.r_denge), (2, 1));
    assert!(uy3.contains(&Uyari::RankDusuk {
        k_etkin_denge: 2,
        r_denge: 1
    }));
}

#[test]
fn maske_boyutu_uyusmazsa_ic_hata() {
    let plan = plan_kur(&[(12, 3, 3)]);
    let e = Kriter::kur(rastgele(12, 2, 1), 2, &plan, 0.05, &[false])
        .err()
        .unwrap();
    assert_eq!(e.kod(), "IC_HATA");
}

#[test]
fn tabaka_kuklalari_uyari_uretmez() {
    // İki tabaka; sütun 2 ve 3 tabaka kuklaları (tabaka içinde sabit, havuzda değişken).
    let plan = plan_kur(&[(12, 3, 3), (12, 3, 3)]);
    let mut r = Lcg(31);
    let mut veri = Vec::new();
    for i in 0..24 {
        let ikinci = if i >= 12 { 1.0 } else { 0.0 };
        veri.extend_from_slice(&[r.sonraki(), r.sonraki(), ikinci, 1.0 - ikinci]);
    }
    let (_, oz, uy) = kur(&veri, 4, &plan).unwrap();
    assert!(oz.sabit_sutunlar.is_empty());
    assert_eq!(oz.k_etkin, 2);
    assert_eq!(oz.r, 2);
    assert!(uy.iter().all(|u| u.kod() != "RANK_DUSUK"));
}

#[test]
fn tabaka_icinde_sabit_ondalik_sahte_uyari_uretmez() {
    let plan = plan_kur(&[(12, 3, 3), (12, 3, 3)]);
    let mut r = Lcg(41);
    let mut veri = Vec::new();
    for i in 0..24 {
        let c = if i < 12 { 0.1 } else { 0.7 };
        veri.extend_from_slice(&[c, r.sonraki(), r.sonraki()]);
    }
    let (_, oz, uy) = kur(&veri, 3, &plan).unwrap();
    assert!(oz.sabit_sutunlar.is_empty());
    assert_eq!(oz.k_etkin, 2);
    assert_eq!(oz.r, oz.k_etkin);
    assert!(uy.iter().all(|u| u.kod() != "RANK_DUSUK"));
}

#[test]
fn degisken_sayisi_siniri() {
    let plan = plan_kur(&[(10, 3, 3)]);
    assert_eq!(AZAMI_DEGISKEN, 200);
    let e = Kriter::kur(vec![], 201, &plan, 0.05, &vec![false; 201])
        .err()
        .unwrap();
    assert_eq!(e.kod(), "DEGISKEN_SAYISI_COK_FAZLA");
    assert!(matches!(
        e,
        CoreError::DegiskenSayisiCokFazla { k: 201, sinir: 200 }
    ));
    let aydin = e.ayrinti();
    assert!(aydin.contains("birleştir"), "{aydin}");
    // K = 200: bu hata verilmez (veri boş olduğundan başka bir hata beklenir).
    let e2 = Kriter::kur(vec![], 200, &plan, 0.05, &[false; 200])
        .err()
        .unwrap();
    assert_ne!(e2.kod(), "DEGISKEN_SAYISI_COK_FAZLA");
}

#[test]
fn degisken_yoksa_r_sifir() {
    // K = 0
    let plan = plan_kur(&[(10, 3, 3)]);
    let g = gruplar_kur(&plan);
    let (kr, oz, uy) = kur(&[], 0, &plan).unwrap();
    assert_eq!(oz.r, 0);
    assert_eq!(oz.a, None);
    assert!(uy.contains(&Uyari::OlcutYok));
    assert_eq!(kr.m(&g), 0.0);

    // Hepsi tabaka içinde sabit.
    let plan2 = plan_kur(&[(8, 2, 2), (8, 2, 2)]);
    let g2 = gruplar_kur(&plan2);
    let mut veri = Vec::new();
    for i in 0..16 {
        veri.push(if i < 8 { 0.3 } else { 0.9 });
    }
    let (kr2, oz2, uy2) = kur(&veri, 1, &plan2).unwrap();
    assert_eq!(oz2.r, 0);
    assert_eq!(oz2.k_etkin, 0);
    assert_eq!(oz2.a, None);
    assert!(uy2.contains(&Uyari::OlcutYok));
    assert_eq!(kr2.m(&g2), 0.0);
}

#[test]
fn esik_p_a_yuzdeligi() {
    let plan = plan_kur(&[(20, 5, 5)]);
    let veri = rastgele(20, 3, 17);
    let (_, oz, _) = Kriter::kur(veri.clone(), 3, &plan, 0.01, &[false; 3]).unwrap();
    assert_eq!(oz.r, 3);
    assert_eq!(oz.p_a, 0.01);
    assert_eq!(
        oz.a.unwrap().to_bits(),
        ki_kare_yuzdelik(0.01, 3.0).to_bits()
    );
}

#[test]
fn matris_sinirini_asarsa_hata() {
    // N = 50.001, K = 200: N·K = 10.000.200 > 10.000.000; veri boş, MATRIS_COK_BUYUK IC_HATA'dan önce gelir.
    let plan = plan_kur(&[(50_001, 3, 3)]);
    let e = Kriter::kur(vec![], 200, &plan, 0.05, &[false; 200])
        .err()
        .unwrap();
    assert_eq!(e.kod(), "MATRIS_COK_BUYUK");
    assert!(matches!(e, CoreError::MatrisCokBuyuk { n: 50_001, k: 200 }));
    // Tam sınırda (N·K = 10.000.000) hata değil; veri boş olduğundan IC_HATA.
    let plan2 = plan_kur(&[(50_000, 3, 3)]);
    let e2 = Kriter::kur(vec![], 200, &plan2, 0.05, &[false; 200])
        .err()
        .unwrap();
    assert_eq!(e2.kod(), "IC_HATA");
}

#[test]
fn gecersiz_tabaka_plani_ic_hata() {
    let mut bos = plan_kur(&[(10, 3, 3), (10, 3, 3)]);
    bos.tabakalar[1].uyeler.clear();
    let e = Kriter::kur(vec![0.0; 10], 1, &bos, 0.05, &[false])
        .err()
        .unwrap();
    assert_eq!(e.kod(), "IC_HATA");

    let mut tasan = plan_kur(&[(10, 3, 3)]);
    tasan.tabakalar[0].n_c = 8; // 3 + 8 > 10
    let e = Kriter::kur(rastgele(10, 1, 3), 1, &tasan, 0.05, &[false])
        .err()
        .unwrap();
    assert_eq!(e.kod(), "IC_HATA");
}

#[test]
fn into_veri_ayni_veriyi_geri_verir() {
    let plan = plan_kur(&[(12, 3, 3)]);
    let veri = rastgele(12, 2, 5);
    let (kr, _, _) = Kriter::kur(veri.clone(), 2, &plan, 0.05, &[false; 2]).unwrap();
    assert_eq!(kr.into_veri(), veri);
}
