//! Analiz modu, Görev 4: tabaka ağırlıklı istatistik, boş tabaka kuralı, ayrılma farkı ve çekim
//! kaydı (spec Karar 2, §4.1 madde 2, §5.1 madde 1, §5.2, K4; sentetik veri).
//!
//! Tasarımlar test içinde kurulur: sentetik girdi atanır (dengelenen sütun yok; ilk çekim kabul
//! edilir), sonuç dosyası yazılır ve Görev 2'nin `tasarim_kur`'uyla yeniden üretilir. Sonuç
//! değerleri her tabakada gözlenen gruba göre, persons sırasıyla verilir; böylece el hesabındaki
//! her değerin kimin olduğu bellidir. Beklenen değerler testte el hesabıyla yazılıdır.
//!
//! Aritmetik: τ = Σ_s m_s · (ȳ_T,s − ȳ_C,s) / Σ_s m_s (kalan tabakalar üzerinden), yani
//! Σ_s w_s · (ȳ_T,s − ȳ_C,s), w_s = m_s / Σ m_s.

mod ortak;

use equiset_core::Role::{Id, Stratum, Unused};
use equiset_core::analiz::istatistik::{Kaynak, Ornek, ayrilma_farki, kaydet, tau};
use equiset_core::analiz::{SonucDegerleri, Tasarim, analiz_dosyasi_oku, tasarim_kur};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, Dil, MissingMethod, Role, sonuc_yaz,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::Workbook;
use sha2::{Digest, Sha256};

/// `etiketler[i]`: i. kişinin tabakası (`None`: tabakasız). Dengelenen sütun yoktur (X
/// kullanılmaz); ilk çekim kabul edilir.
fn tasarim(etiketler: &[Option<&str>], n_t: u32, n_c: u32) -> Tasarim {
    let tabakali = etiketler.iter().any(|e| e.is_some());
    let mut basliklar = vec!["Kimlik", "X"];
    let mut roller: Vec<Role> = vec![Id, Unused];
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
    for (i, e) in etiketler.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_number(r, 1, i as f64).unwrap();
        if let Some(e) = e {
            ws.write_string(r, 2, *e).unwrap();
        }
    }
    let girdi = wb.save_to_buffer().unwrap();
    let adlar: Vec<String> = basliklar.iter().map(|s| s.to_string()).collect();
    let config = AllocationConfig {
        input_name: "istatistik.xlsx".into(),
        sheet: "Veri".into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&adlar, &roller),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::ExcludeRows,
        seed: 20_261_220,
        created_at_unix_ms: 0,
        dil: Dil::Tr,
    };
    let mut a = Allocator::new(&girdi, config).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let xlsx = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let d = analiz_dosyasi_oku(&xlsx).unwrap_or_else(|e| panic!("{e}"));
    tasarim_kur(&d).unwrap_or_else(|e| panic!("{e}"))
}

/// Etiketi verilen tabakanın plan dizini.
fn tabaka(t: &Tasarim, etiket: &str) -> usize {
    t.sonuc
        .plan
        .tabakalar
        .iter()
        .position(|tb| tb.etiket.goster(Dil::Tr) == etiket)
        .unwrap_or_else(|| panic!("tabaka yok: {etiket}"))
}

/// Bir tabakanın atananları persons sırasıyla, `deney`'e göre (Deney, Kontrol).
fn gruplar(t: &Tasarim, s: usize, deney: &[bool]) -> (Vec<u32>, Vec<u32>) {
    let mut uyeler = t.atanan[s].clone();
    uyeler.sort_unstable();
    uyeler.into_iter().partition(|&p| deney[p as usize])
}

/// Bir tabakanın sonuçları: (plan dizini, Deney değerleri, Kontrol değerleri).
type TabakaSonucu<'a> = (usize, &'a [Option<f64>], &'a [Option<f64>]);

/// Tabaka başına sonuçlar: değerler, tabakanın o gruptaki kişilerine persons sırasıyla verilir.
/// Sonuç sayfa satırı sırasıyla döner.
fn sonuclar(t: &Tasarim, deney: &[bool], tabakalar: &[TabakaSonucu]) -> SonucDegerleri {
    let mut kisi_y: Vec<Option<f64>> = vec![None; deney.len()];
    for &(s, yt, yc) in tabakalar {
        let (d, k) = gruplar(t, s, deney);
        assert_eq!(d.len(), yt.len(), "tabaka {s}: Deney sayısı");
        assert_eq!(k.len(), yc.len(), "tabaka {s}: Kontrol sayısı");
        for (p, y) in d.iter().zip(yt).chain(k.iter().zip(yc)) {
            kisi_y[*p as usize] = *y;
        }
    }
    let y = t
        .satir_kisi
        .iter()
        .map(|k| k.and_then(|k| kisi_y[k as usize]))
        .collect();
    SonucDegerleri {
        y,
        atanmayan_degerli: 0,
    }
}

/// Tabaka başına (n_T,s, n_C,s), plan sırasıyla.
fn kontenjan(t: &Tasarim) -> Vec<(u32, u32)> {
    t.sonuc
        .plan
        .tabakalar
        .iter()
        .map(|tb| (tb.n_t, tb.n_c))
        .collect()
}

const fn s(v: f64) -> Option<f64> {
    Some(v)
}

/// Tek tabakada τ, sonucu olanların ham ortalamalar farkıdır.
///
/// 8 kişi, 4 Deney, 4 Kontrol; Deney'de bir kişinin sonucu yok.
/// ȳ_T = (3 + 5 + 4) / 3 = 12 / 3 = 4; ȳ_C = (1 + 2 + 2 + 3) / 4 = 8 / 4 = 2;
/// τ = 8 · (4 − 2) / 8 = 2.
#[test]
fn tabakasiz_ham_fark() {
    let t = tasarim(&[None; 8], 4, 4);
    assert_eq!(t.atanan.len(), 1);
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[(
            0,
            &[s(3.0), s(5.0), s(4.0), None],
            &[s(1.0), s(2.0), s(2.0), s(3.0)],
        )],
    );
    let o = Ornek::kur(&t, &y);
    let r = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
    assert_eq!(r.deger, 2.0);
    assert!(r.dusen.is_empty());
}

/// Ayrılma yokken τ, tabaka ağırlıklı farktır (w_s = m_s / m), ham fark değildir.
///
/// 10 kişi; A tabakası 6, B tabakası 4; n_T = 3, n_C = 7. En büyük kalan paylaştırması:
/// A: 2 Deney, 4 Kontrol; B: 1 Deney, 3 Kontrol (testte denetlenir).
/// A: ȳ_T = (4 + 8) / 2 = 6, ȳ_C = (1 + 2 + 3 + 2) / 4 = 2, fark 4.
/// B: ȳ_T = 13, ȳ_C = (5 + 6 + 7) / 3 = 6, fark 7.
/// τ = (6 · 4 + 4 · 7) / 10 = (24 + 28) / 10 = 5.2.
/// Karşılaştırma: ham fark (4 + 8 + 13) / 3 − (1 + 2 + 3 + 2 + 5 + 6 + 7) / 7 = 25/3 − 26/7 ≈ 4.619.
#[test]
fn ayrilma_yokken_agirlik() {
    let mut e = vec![Some("A"); 6];
    e.extend([Some("B"); 4]);
    let t = tasarim(&e, 3, 7);
    let (a, b) = (tabaka(&t, "A"), tabaka(&t, "B"));
    let k = kontenjan(&t);
    assert_eq!((k[a], k[b]), ((2, 4), (1, 3)));
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[
            (a, &[s(4.0), s(8.0)], &[s(1.0), s(2.0), s(3.0), s(2.0)]),
            (b, &[s(13.0)], &[s(5.0), s(6.0), s(7.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let r = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
    assert_eq!(r.deger, 5.2);
    assert!(r.dusen.is_empty());
}

/// 3 tabakalı örnek: B'nin Kontrol'ünde hiç sonuç yok, B düşer ve kalan ağırlıklar yeniden
/// ölçeklenir.
///
/// 12 kişi; A 6, B 4, C 2; n_T = n_C = 6: A 3 + 3, B 2 + 2, C 1 + 1 (testte denetlenir).
/// A: ȳ_T = (5 + 7 + 9) / 3 = 7, ȳ_C = (1 + 2 + 3) / 3 = 2, fark 5.
/// B: Kontrol'de sonuç yok → düşer.
/// C: ȳ_T = 10, ȳ_C = 4, fark 6.
/// Yeniden ölçeklenmiş: w_A = 6 / 8, w_C = 2 / 8; τ = (6 · 5 + 2 · 6) / 8 = 42 / 8 = 5.25.
/// (Yeniden ölçeklenmeseydi 42 / 12 = 3.5 olurdu.)
#[test]
fn bos_tabaka_duser() {
    let mut e = vec![Some("A"); 6];
    e.extend([Some("B"); 4]);
    e.extend([Some("C"); 2]);
    let t = tasarim(&e, 6, 6);
    let (a, b, c) = (tabaka(&t, "A"), tabaka(&t, "B"), tabaka(&t, "C"));
    let k = kontenjan(&t);
    assert_eq!((k[a], k[b], k[c]), ((3, 3), (2, 2), (1, 1)));
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[
            (a, &[s(5.0), s(7.0), s(9.0)], &[s(1.0), s(2.0), s(3.0)]),
            (b, &[s(9.0), s(11.0)], &[None, None]),
            (c, &[s(10.0)], &[s(4.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let r = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
    assert_eq!(r.dusen, vec![b as u32]);
    assert_eq!(r.deger, 5.25);
    // W'de de aynı tabaka düşer; gözlenen atamada (6 · 1 + 2 · 1) / 8 = 1.
    let w = tau(&o, &deney, Kaynak::W).expect("tanımlı");
    assert_eq!(w.dusen, vec![b as u32]);
    assert_eq!(w.deger.to_bits(), 1.0f64.to_bits());
}

/// Gözlenen atamada kalan bir tabaka başka bir atamada düşer: D_b ve c_b aynı tabakayı düşürür.
///
/// 12 kişi; A 6, B 4, C 2 (3 + 3, 2 + 2, 1 + 1). B'de sonucu olan iki kişi var: bir Deney (9) ve
/// bir Kontrol (3); gözlenen atamada B kalır. b atamasında B'nin sonuçlu Deney'i ile sonuçsuz
/// Kontrol'ü yer değiştirir: b'de B'nin Deney'inde sonuç kalmaz, B düşer. A ve C gözlenenle
/// aynıdır.
/// D_b: A: 7 − 2 = 5, C: 10 − 4 = 6; (6 · 5 + 2 · 6) / 8 = 42 / 8 = 5.25.
/// c_b: A ve C'de 1 − 0 = 1; (6 + 2) / 8 = 1 (tam). Bölünme gözlenenden farklıdır (9'un sahibi
/// Kontrol'e geçti), ama fark yalnızca b'de düşen B'dedir: genişletilmiş tanımla (spec §5.1
/// madde 1, Görev 5 düzeltme turu) kayıt her zaman uçtur.
#[test]
fn dusen_tabaka_yalniz_cekimde() {
    let mut e = vec![Some("A"); 6];
    e.extend([Some("B"); 4]);
    e.extend([Some("C"); 2]);
    let t = tasarim(&e, 6, 6);
    let (a, b, c) = (tabaka(&t, "A"), tabaka(&t, "B"), tabaka(&t, "C"));
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[
            (a, &[s(5.0), s(7.0), s(9.0)], &[s(1.0), s(2.0), s(3.0)]),
            (b, &[s(9.0), None], &[s(3.0), None]),
            (c, &[s(10.0)], &[s(4.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let gozlenen = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
    assert!(gozlenen.dusen.is_empty());
    assert!(
        tau(&o, &deney, Kaynak::W)
            .expect("tanımlı")
            .dusen
            .is_empty()
    );

    let (bd, bk) = gruplar(&t, b, &deney);
    let mut cekim = deney.clone();
    cekim[bd[0] as usize] = false;
    cekim[bk[1] as usize] = true;
    let ty = tau(&o, &cekim, Kaynak::Y).expect("tanımlı");
    let tw = tau(&o, &cekim, Kaynak::W).expect("tanımlı");
    assert_eq!(ty.dusen, vec![b as u32]);
    assert_eq!(tw.dusen, vec![b as u32]);
    assert_eq!(ty.deger, 5.25);
    assert_eq!(tw.deger.to_bits(), 1.0f64.to_bits());
    let k = kaydet(&o, &cekim);
    assert_eq!(k.d_y, Some(5.25));
    assert_eq!(k.c.map(f64::to_bits), Some(1.0f64.to_bits()));
    // Görev 5 düzeltme turu (seçenek b): b'de kalan tabakalarda (A, C) sonucu olan herkes
    // gözlenen grubunda; B'deki fark düşen tabakadadır. Kayıt her zaman uçtur.
    assert!(k.her_zaman_uc);
}

/// Hepsi düşerse `None`, ve kayıt "her zaman uç"tur.
///
/// 6 kişi, 3 + 3; yalnızca gözlenen Deney'dekilerin sonucu var. Gözlenen atamada Kontrol'de
/// sonuç yok → tek tabaka düşer → tanımsız. Grupları ters çeviren atamada da (sonucu olan
/// herkes Kontrol'de, bölünme gözlenenden farklı) tanımsızdır ve yine her zaman uçtur.
#[test]
fn hepsi_duserse_tanimsiz() {
    let t = tasarim(&[None; 6], 3, 3);
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[(0, &[s(1.0), s(2.0), s(3.0)], &[None, None, None])],
    );
    let o = Ornek::kur(&t, &y);
    assert!(tau(&o, &deney, Kaynak::Y).is_none());
    assert!(tau(&o, &deney, Kaynak::W).is_none());
    let k = kaydet(&o, &deney);
    assert_eq!(k.d_y, None);
    assert_eq!(k.c, None);
    assert!(k.her_zaman_uc);

    let ters: Vec<bool> = deney.iter().map(|d| !d).collect();
    assert!(tau(&o, &ters, Kaynak::Y).is_none());
    let k = kaydet(&o, &ters);
    assert_eq!((k.d_y, k.c), (None, None));
    assert!(k.her_zaman_uc);
}

/// Gözlenen atamada c == 1 (bit düzeyinde) ve kayıt "her zaman uç"tur. Sonucu olanları
/// gözlenenle aynı bölen başka bir atama da her zaman uçtur (tam sayı karşılaştırması);
/// sonucu olan bir kişiyi farklı gruba koyan atama değildir.
///
/// 12 kişi; A 6, B 4, C 2 (3 + 3, 2 + 2, 1 + 1). Her tabakada her grupta sonucu olmayan bir kişi
/// var (C hariç). Gözlenen atamada W: her tabakada ȳ_T = 1, ȳ_C = 0; c = (6 + 4 + 2) / 12 = 1.
/// τ (Y): A: (2 + 4)/2 − (1 + 1)/2 = 3 − 1 = 2; B: 6 − 2 = 4; C: 5 − 1 = 4;
/// τ = (6 · 2 + 4 · 4 + 2 · 4) / 12 = (12 + 16 + 8) / 12 = 36 / 12 = 3.
#[test]
fn c_gozlenende_bir() {
    let mut e = vec![Some("A"); 6];
    e.extend([Some("B"); 4]);
    e.extend([Some("C"); 2]);
    let t = tasarim(&e, 6, 6);
    let (a, b, c) = (tabaka(&t, "A"), tabaka(&t, "B"), tabaka(&t, "C"));
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[
            (a, &[s(2.0), s(4.0), None], &[s(1.0), None, s(1.0)]),
            (b, &[None, s(6.0)], &[s(2.0), None]),
            (c, &[s(5.0)], &[s(1.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let k = kaydet(&o, &deney);
    assert_eq!(k.c.map(f64::to_bits), Some(1.0f64.to_bits()));
    assert_eq!(k.d_y, Some(3.0));
    assert!(k.her_zaman_uc);

    // A'da sonucu olmayan Deney kişisiyle sonucu olmayan Kontrol kişisinin yeri değişir:
    // sonucu olanların bölünmesi aynı → her zaman uç; atama farklı → özet farklı.
    let (ad, ak) = gruplar(&t, a, &deney);
    let mut takas = deney.clone();
    takas[ad[2] as usize] = false;
    takas[ak[1] as usize] = true;
    let kt = kaydet(&o, &takas);
    assert!(kt.her_zaman_uc);
    assert_eq!(kt.c.map(f64::to_bits), Some(1.0f64.to_bits()));
    assert_ne!(kt.ozet, k.ozet);

    // A'da sonucu olan bir Deney kişisi ile sonucu olan bir Kontrol kişisi yer değiştirir.
    let mut farkli = deney.clone();
    farkli[ad[0] as usize] = false;
    farkli[ak[0] as usize] = true;
    let kf = kaydet(&o, &farkli);
    assert!(!kf.her_zaman_uc);
    assert!(kf.c.is_some_and(|c| c < 1.0));
}

/// c == 1 tam olarak, ağırlıkların kayan nokta toplamı 1 olmadığında da: 8 tabaka,
/// m_s = 55, 2, 54, 14, 46, 58, 41, 52 (m = 322), herkesin sonucu var. Testte önce Σ (m_s / m)'nin
/// plan sırasıyla 1'den farklı olduğu denetlenir; c = (Σ m_s · 1) / 322 = 322 / 322 = 1.
#[test]
fn c_gozlenende_bir_agirlik_toplami_bir_degilken() {
    let boylar = [55usize, 2, 54, 14, 46, 58, 41, 52];
    let adlar = ["T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8"];
    let e: Vec<Option<&str>> = boylar
        .iter()
        .zip(adlar)
        .flat_map(|(&n, a)| std::iter::repeat_n(Some(a), n))
        .collect();
    let t = tasarim(&e, 161, 161);
    assert_eq!(t.atanan.len(), 8);
    let m_s: Vec<u32> = t.sonuc.plan.tabakalar.iter().map(|tb| tb.m_s).collect();
    let m: u32 = m_s.iter().sum();
    assert_eq!(m, 322);
    let agirlik_toplami = m_s
        .iter()
        .fold(0.0f64, |acc, &x| acc + f64::from(x) / f64::from(m));
    assert_ne!(agirlik_toplami, 1.0, "örnek ayırt edici olmalı");

    let deney = t.gozlenen_deney.clone();
    let birler = vec![Some(1.0); m as usize];
    let sifirlar = vec![Some(0.0); m as usize];
    let girdi: Vec<TabakaSonucu> = kontenjan(&t)
        .iter()
        .enumerate()
        .map(|(s, &(nt, nc))| (s, &birler[..nt as usize], &sifirlar[..nc as usize]))
        .collect();
    let o = Ornek::kur(&t, &sonuclar(&t, &deney, &girdi));
    let k = kaydet(&o, &deney);
    assert_eq!(k.c.map(f64::to_bits), Some(1.0f64.to_bits()));
    assert!(k.her_zaman_uc);
}

/// Ayrılma farkı işaretlidir (deney − kontrol), ağırlıksızdır.
///
/// 20 kişi, 10 + 10; Deney'de 2, Kontrol'de 1 kişinin sonucu yok:
/// 2 / 10 − 1 / 10 = 0.2 − 0.1 = 0.1. Ters yönde −0.1.
#[test]
fn ayrilma_isaretli() {
    let t = tasarim(&[None; 20], 10, 10);
    let deney = t.gozlenen_deney.clone();
    let mut yt = vec![s(1.0); 10];
    yt[3] = None;
    yt[7] = None;
    let mut yc = vec![s(0.0); 10];
    yc[5] = None;
    let y = sonuclar(&t, &deney, &[(0, &yt, &yc)]);
    let o = Ornek::kur(&t, &y);
    assert_eq!(ayrilma_farki(&o, &deney), 0.1);
    assert_eq!(kaydet(&o, &deney).ayrilma, 0.1);
    let ters: Vec<bool> = deney.iter().map(|d| !d).collect();
    assert_eq!(ayrilma_farki(&o, &ters), -0.1);
}

/// Ayrılma farkı bütün tabakaları, ağırlıksız alır; düşen tabaka da dahildir.
///
/// `bos_tabaka_duser`'daki örnek: Deney'de sonucu olmayan yok (0 / 6); Kontrol'de B'nin 2 kişisi
/// (2 / 6). Fark 0 − 2/6 = −1/3.
#[test]
fn ayrilma_butun_tabakalar() {
    let mut e = vec![Some("A"); 6];
    e.extend([Some("B"); 4]);
    e.extend([Some("C"); 2]);
    let t = tasarim(&e, 6, 6);
    let (a, b, c) = (tabaka(&t, "A"), tabaka(&t, "B"), tabaka(&t, "C"));
    let deney = t.gozlenen_deney.clone();
    let y = sonuclar(
        &t,
        &deney,
        &[
            (a, &[s(5.0), s(7.0), s(9.0)], &[s(1.0), s(2.0), s(3.0)]),
            (b, &[s(9.0), s(11.0)], &[None, None]),
            (c, &[s(10.0)], &[s(4.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    assert_eq!(ayrilma_farki(&o, &deney), 0.0 / 6.0 - 2.0 / 6.0);
}

/// Özet: bütün atananların (persons sırasıyla) Deney göstergelerinin (1 bayt: 1 Deney, 0
/// Kontrol) SHA-256'sının ilk 8 baytı, küçük-endian. Atanmayanlar özete girmez.
///
/// 8 kişilik listede 3 + 3 atanır, 2 kişi atanmaz.
#[test]
fn ozet_atananlar() {
    let t = tasarim(&[None; 8], 3, 3);
    let deney = t.gozlenen_deney.clone();
    let mut atanan = t.atanan[0].clone();
    atanan.sort_unstable();
    assert_eq!(atanan.len(), 6);
    let (d, k) = gruplar(&t, 0, &deney);
    let y = sonuclar(
        &t,
        &deney,
        &[(0, &[s(1.0), s(2.0), s(3.0)], &[s(1.0), s(1.0), s(1.0)])],
    );
    let o = Ornek::kur(&t, &y);
    let baytlar: Vec<u8> = atanan
        .iter()
        .map(|&p| u8::from(deney[p as usize]))
        .collect();
    let h = Sha256::digest(&baytlar);
    let beklenen = u64::from_le_bytes(h[..8].try_into().unwrap());
    assert_eq!(kaydet(&o, &deney).ozet, beklenen);

    // Atanmayan bir kişinin göstergesi özeti değiştirmez.
    let atanmayan = (0..deney.len() as u32)
        .find(|p| !atanan.contains(p))
        .unwrap();
    let mut oynanmis = deney.clone();
    oynanmis[atanmayan as usize] = true;
    assert_eq!(kaydet(&o, &oynanmis).ozet, beklenen);

    // Atananlardan ikisinin yeri değişince özet değişir.
    let mut takas = deney.clone();
    takas[d[0] as usize] = false;
    takas[k[0] as usize] = true;
    assert_ne!(kaydet(&o, &takas).ozet, beklenen);
}
